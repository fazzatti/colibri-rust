use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};

/// A single base64-encoded XDR variable-length array, including its count.
pub fn encode_sep45_authorization_entries(entries: &AuthorizationEntries) -> Result<String> {
    wire::base64(entries).map_err(|e| SEP45_CHAL_INVALID_XDR.caused_by(e))
}
/// Decode a single bounded vector of authorization entries from base64 XDR.
pub fn decode_sep45_authorization_entries(raw: &str) -> Result<AuthorizationEntries> {
    let bytes = STANDARD
        .decode(raw)
        .map_err(|e| SEP45_CHAL_INVALID_XDR.caused_by(e))?;
    let entries = wire::decode::<AuthorizationEntries>(bytes)
        .map_err(|e| SEP45_CHAL_INVALID_XDR.caused_by(e))?;
    if entries.is_empty() {
        return Err(SEP45_CHAL_EMPTY_ENTRIES.failure());
    }
    Ok(entries)
}

fn domain_arguments(entry: &SorobanAuthorizationEntry) -> bool {
    let SorobanAuthorizedFunction::ContractFn(call) = &entry.root_invocation.function else {
        return false;
    };
    let Some(ScVal::Map(Some(map))) = call.args.first() else {
        return false;
    };
    map.iter().any(|item| matches!(&item.key,ScVal::Symbol(s) if matches!(s.0.as_slice(),b"client_domain"|b"client_domain_account")))
}
pub(super) fn has_domain(entries: &AuthorizationEntries) -> bool {
    entries.iter().any(domain_arguments)
}
/// Detect client-domain arguments before resolving the domain’s key.
pub fn has_sep45_client_domain_arguments(raw: &str) -> Result<bool> {
    decode_sep45_authorization_entries(raw).map(|entries| has_domain(&entries))
}

type Arguments = BTreeMap<String, String>;
fn invalid_argument() -> ColibriError {
    SEP45_CHAL_INVALID_ARGUMENTS.failure()
}
fn parse_pair(item: &ScMapEntry) -> Result<(String, String)> {
    let (ScVal::Symbol(key), ScVal::String(value)) = (&item.key, &item.val) else {
        return Err(invalid_argument());
    };
    let parse = |s: &[u8]| {
        std::str::from_utf8(s)
            .map(str::to_owned)
            .map_err(|e| SEP45_CHAL_INVALID_ARGUMENTS.caused_by(e))
    };
    Ok((parse(key.0.as_slice())?, parse(value.0.as_slice())?))
}
fn arguments(value: &ScVal) -> Result<Arguments> {
    let ScVal::Map(Some(map)) = value else {
        return Err(invalid_argument());
    };
    let mut result = Arguments::new();
    for item in map.iter() {
        let (k, v) = parse_pair(item)?;
        if result.insert(k, v).is_some() {
            return Err(SEP45_CHAL_INVALID_ARGUMENTS.error("Duplicate argument"));
        }
    }
    Ok(result)
}
fn argument<'a>(entry: &'a SorobanAuthorizationEntry, id: &ContractId) -> Result<&'a ScVal> {
    let invocation = &entry.root_invocation;
    let SorobanAuthorizedFunction::ContractFn(call) = &invocation.function else {
        return Err(SEP45_CHAL_INVALID_INVOCATION.failure());
    };
    if !invocation.sub_invocations.is_empty()
        || call.contract_address != ScAddress::Contract(id.clone())
        || call.function_name.0.as_slice() != METHOD.as_bytes()
    {
        return Err(SEP45_CHAL_INVALID_INVOCATION.failure());
    }
    let [item] = call.args.as_slice() else {
        return Err(invalid_argument());
    };
    Ok(item)
}
fn require(map: &Arguments, key: &str, expected: &str) -> Result<()> {
    if map.get(key).is_none_or(|v| v != expected) {
        return Err(SEP45_CHAL_INVALID_ARGUMENTS
            .data(json!({"key":key,"expected":expected,"actual":map.get(key)})));
    }
    Ok(())
}
fn validate_arguments(map: &Arguments, input: &Sep45Verification) -> Result<()> {
    if map.get("account") != Some(&input.request.account.to_string()) {
        return Err(SEP45_CHAL_ACCOUNT_MISMATCH.failure());
    }
    require(map, "home_domain", &input.server.home_domain)?;
    require(map, "web_auth_domain", &input.server.web_auth_domain)?;
    require(
        map,
        "web_auth_domain_account",
        &input.server.server_account.to_string(),
    )?;
    if map.get("nonce").is_none_or(String::is_empty) {
        return Err(SEP45_CHAL_INVALID_ARGUMENTS.error("Expected a non-empty nonce"));
    }
    Ok(())
}
fn validate_domain(map: &Arguments, index: Option<usize>, input: &Sep45Verification) -> Result<()> {
    let accepted = map.contains_key("client_domain");
    if accepted != map.contains_key("client_domain_account") {
        return Err(invalid_argument());
    }
    if accepted {
        let domain = input
            .request
            .client_domain
            .as_deref()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| SEP45_CHAL_CLIENT_DOMAIN_UNEXPECTED.failure())?;
        require(map, "client_domain", domain)?;
        let signer = input
            .client_domain_account
            .as_ref()
            .ok_or_else(|| SEP45_CHAL_CLIENT_DOMAIN_SIGNING_KEY.failure())?;
        require(map, "client_domain_account", &signer.to_string())?;
    }
    if accepted != index.is_some() {
        return Err(SEP45_CHAL_INVALID_ROLE.failure());
    }
    Ok(())
}
pub(super) fn legacy(entry: &SorobanAuthorizationEntry) -> Result<&SorobanAddressCredentials> {
    match &entry.credentials {
        SorobanCredentials::Address(c) => Ok(c),
        SorobanCredentials::SourceAccount => Err(SEP45_CHAL_INVALID_ROLE.failure()),
        other => {
            Err(SEP45_CHAL_UNSUPPORTED_CREDENTIAL_TYPE.data(json!({"credentialType":other.name()})))
        }
    }
}
/// Verify only the server signature and return its signed expiration.
/// Wallets should call [verify_sep45_challenge] to validate all roles and arguments.
pub fn verify_sep45_server_signature(
    entry: &SorobanAuthorizationEntry,
    key: &AccountId,
    network_passphrase: &str,
) -> Result<u32> {
    let c = legacy(entry)?;
    if c.address != ScAddress::Account(key.clone()) {
        return Err(SEP45_CHAL_INVALID_SERVER_SIGNATURE.failure());
    }
    let ScVal::Vec(Some(records)) = &c.signature else {
        return Err(SEP45_CHAL_SERVER_SIGNATURE_NOT_VECTOR.failure());
    };
    let expiration = c.signature_expiration_ledger;
    let digest = auth::authorization_hash(entry, expiration, network_passphrase)
        .map_err(|e| SEP45_CHAL_FAILED_TO_VERIFY_SERVER_SIGNATURE.caused_by(e))?;
    let valid = records
        .iter()
        .filter_map(auth::parse_signature)
        .any(|record| {
            record.public_key == *key && signer::verify_signature(key, &digest, &record.signature)
        });
    if !valid {
        return Err(SEP45_CHAL_NO_MATCHING_SERVER_SIGNATURE.failure());
    }
    Ok(expiration)
}
pub(super) fn check_expiration(latest: u32, expiration: u32) -> Result<()> {
    if crate::kernel::expired(latest, expiration) {
        return Err(SEP45_CHAL_SERVER_ENTRY_EXPIRED
            .data(json!({"latestLedger":latest,"serverExpirationLedger":expiration})));
    }
    Ok(())
}
#[derive(Default)]
struct Roles {
    client: Option<usize>,
    server: Option<usize>,
    domain: Option<usize>,
}
impl Roles {
    fn assign(
        &mut self,
        index: usize,
        address: &ScAddress,
        input: &Sep45Verification,
    ) -> Result<()> {
        let slot = match address {
            ScAddress::Contract(c) if *c == input.request.account => &mut self.client,
            ScAddress::Account(a) if *a == input.server.server_account => &mut self.server,
            ScAddress::Account(a) if Some(a) == input.client_domain_account.as_ref() => {
                &mut self.domain
            }
            _ => return Ok(()),
        };
        if slot.replace(index).is_some() {
            return Err(SEP45_CHAL_INVALID_ROLE.error("Duplicate authorization role"));
        }
        Ok(())
    }
}
struct VerifiedEntries {
    roles: Roles,
    argument: ScVal,
    values: Arguments,
}
fn index(entries: &AuthorizationEntries, input: &Sep45Verification) -> Result<VerifiedEntries> {
    let mut roles = Roles::default();
    let mut first = None;
    for (i, entry) in entries.iter().enumerate() {
        let creds = legacy(entry)?;
        let item = argument(entry, &input.web_auth_contract_id)?;
        let map = arguments(item)?;
        if let Some((_, previous)) = &first {
            if previous != &map {
                return Err(SEP45_CHAL_ARGUMENTS_MISMATCH.data(json!({"index":i})));
            }
        } else {
            first = Some((item.clone(), map));
        }
        roles.assign(i, &creds.address, input)?;
    }
    let (argument, values) = first.expect("the decoder rejects an empty array");
    Ok(VerifiedEntries {
        roles,
        argument,
        values,
    })
}
fn extensions(values: &Arguments) -> Arguments {
    values
        .iter()
        .filter(|(k, _)| {
            !matches!(
                k.as_str(),
                "account"
                    | "nonce"
                    | "home_domain"
                    | "web_auth_domain"
                    | "web_auth_domain_account"
                    | "client_domain"
                    | "client_domain_account"
            )
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}
fn verify_entries(
    entries: &AuthorizationEntries,
    input: &Sep45Verification,
) -> Result<VerifiedSep45Challenge> {
    let VerifiedEntries {
        roles,
        argument,
        values,
    } = index(entries, input)?;
    let (Some(client), Some(server)) = (roles.client, roles.server) else {
        return Err(SEP45_CHAL_INVALID_ROLE.failure());
    };
    validate_arguments(&values, input)?;
    validate_domain(&values, roles.domain, input)?;
    let entry = &entries[server];
    let expiration = verify_sep45_server_signature(
        entry,
        &input.server.server_account,
        &input.server.network_passphrase,
    )?;
    check_expiration(input.latest_ledger, expiration)?;
    Ok(VerifiedSep45Challenge {
        account: input.request.account.clone(),
        web_auth_contract_id: input.web_auth_contract_id.clone(),
        server: input.server.clone(),
        invocation_argument: argument,
        extension_arguments: extensions(&values),
        arguments: values,
        client_entry_index: client,
        server_entry_index: server,
        client_domain_entry_index: roles.domain,
        client_domain: roles.domain.and(input.request.client_domain.clone()),
        client_domain_account: roles.domain.and(input.client_domain_account.clone()),
        server_expiration_ledger: expiration,
    })
}
pub(super) fn validate(
    raw: &str,
    entries: AuthorizationEntries,
    input: &Sep45Verification,
) -> Result<Sep45Challenge> {
    verify_entries(&entries, input).map(|verified| Sep45Challenge {
        verified: Arc::new(verified),
        entries: Arc::new(entries),
        xdr: raw.into(),
    })
}
/// Verify the encoded server challenge against independently supplied identity and
/// request data.
pub fn verify_sep45_challenge(raw: &str, input: &Sep45Verification) -> Result<Sep45Challenge> {
    let entries = decode_sep45_authorization_entries(raw)?;
    validate(raw, entries, input)
}
/// Parse a returned client authorization for an anchor. This verifies all
/// arguments and the server signature. The anchor still has to enforce the
/// account's policy with [simulate_sep45_challenge] and consume its nonce
/// atomically before issuing a token.
pub fn verify_sep45_submission(
    raw: &str,
    input: &Sep45Verification,
) -> Result<Sep45AuthorizedChallenge> {
    let proof = verify_sep45_challenge(raw, input)?;
    let expiry = |index: usize| {
        legacy(&proof.entries()[index])
            .expect("indexed legacy credentials")
            .signature_expiration_ledger
    };
    let mut until = expiry(proof.verified.client_entry_index).min(proof.server_expiration_ledger());
    if let Some(index) = proof.verified.client_domain_entry_index {
        until = until.min(expiry(index));
    }
    if input.latest_ledger >= until {
        return Err(SEP45_AUTH_EXPIRED.failure());
    }
    Ok(Sep45AuthorizedChallenge {
        entries: proof.entries.clone(),
        xdr: proof.xdr.clone(),
        original: proof,
        until,
    })
}
