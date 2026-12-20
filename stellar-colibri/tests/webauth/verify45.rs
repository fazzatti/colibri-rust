use super::*;
use base64::engine::general_purpose::STANDARD;
fn pairs(v: ScVal) -> Vec<ScMapEntry> {
    values::parse_entries(&v).unwrap().to_vec()
}
fn map(entries: Vec<ScMapEntry>) -> ScVal {
    ScVal::Map(Some(ScMap(entries.try_into().unwrap())))
}
fn unsigned_pair(item: ScVal) -> Vec<SorobanAuthorizationEntry> {
    vec![
        entry45(wallet_address(), item.clone()),
        entry45(server().address(), item),
    ]
}

#[test]
fn round_trips_variable_length_entries() {
    let body = encoded(pair());
    let decoded = decode_sep45_authorization_entries(&body).unwrap();
    assert_eq!(decoded.len(), 2);
    assert_eq!(decoded[1], pair()[1]);
    assert_eq!(encode_sep45_authorization_entries(&decoded).unwrap(), body);
}

#[test]
fn rejects_empty_array() {
    let raw = encoded(vec![]);
    assert!(
        decode_sep45_authorization_entries(&raw)
            .unwrap_err()
            .is(SEP45_CHAL_EMPTY_ENTRIES)
    );
}

#[test]
fn rejects_empty_string() {
    assert!(
        decode_sep45_authorization_entries("")
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_XDR)
    );
}

#[test]
fn rejects_non_alphabet() {
    assert!(
        decode_sep45_authorization_entries("not base64")
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_XDR)
    );
}

#[test]
fn rejects_trailing_data() {
    let body = encoded(pair()) + "AAAA";
    assert!(
        decode_sep45_authorization_entries(&body)
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_XDR)
    );
}

#[test]
fn rejects_truncated_base64() {
    let mut body = encoded(pair());
    body.pop();
    assert!(
        decode_sep45_authorization_entries(&body)
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_XDR)
    );
}

#[test]
fn rejects_truncated_count() {
    let raw = STANDARD.encode([0, 0, 0]);
    assert!(
        decode_sep45_authorization_entries(&raw)
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_XDR)
    );
}

#[test]
fn rejects_nonrepresentable_entry_depth() {
    let entries = vec![entry45(wallet_address(), nested())]
        .try_into()
        .unwrap();
    assert!(
        encode_sep45_authorization_entries(&entries)
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_XDR)
    );
}

#[test]
fn reordered_roles_and_arguments_preserve_original_bytes() {
    let mut m = fields();
    m.insert("application_hint", "preserved".into());
    let mut entries = pair45(arg(m.clone()));
    let mut reverse = pairs(arg(m.clone()));
    reverse.reverse();
    let first = map(reverse);
    entries[0] = entry45(wallet_address(), first.clone());
    entries.insert(1, entry45(user().address(), arg(m)));
    let raw = encoded(entries);
    let challenge = verify_sep45_challenge(&raw, &input45()).unwrap();
    let proof = challenge.verified();
    assert_eq!(challenge.to_xdr(), raw);
    assert_eq!(proof.client_entry_index, 0);
    assert_eq!(proof.server_entry_index, 2);
    assert_eq!(proof.invocation_argument, first);
    assert_eq!(
        proof.extension_arguments,
        BTreeMap::from([("application_hint".into(), "preserved".into())])
    );
    assert_eq!(proof.arguments["nonce"], "fixture-nonce");
    assert_eq!(challenge.entries().len(), 3);
    assert_eq!(challenge.client_domain_account(), None);
    assert!(!has_sep45_client_domain_arguments(&raw).unwrap());
}

#[test]
fn accepts_server_first() {
    let mut entries = pair();
    entries.reverse();
    let proof = verify_sep45_challenge(&encoded(entries), &input45()).unwrap();
    assert_eq!(proof.verified().client_entry_index, 1);
    assert_eq!(proof.verified().server_entry_index, 0);
}

#[test]
fn binds_domain_after_reordering() {
    let mut entries = triple();
    entries.reverse();
    entries.push(entry45(user().address(), arg(joined_fields())));
    let raw = encoded(entries);
    let challenge = verify_sep45_challenge(&raw, &joined45()).unwrap();
    assert_eq!(challenge.account(), &wallet());
    assert_eq!(challenge.client_domain(), Some(DOMAIN));
    assert_eq!(
        challenge.client_domain_account(),
        Some(&domain_signer().public_key())
    );
    assert_eq!(challenge.verified().client_domain_entry_index, Some(0));
    assert_eq!(challenge.server_expiration_ledger(), 200);
    assert!(has_sep45_client_domain_arguments(&raw).unwrap());
    assert!(challenge.verified().extension_arguments.is_empty());
}

#[test]
fn rejects_source_account() {
    let mut entries = pair();
    entries[0].credentials = SorobanCredentials::SourceAccount;
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ROLE)
    );
}

#[test]
fn rejects_v2_credentials() {
    let mut entries = pair();
    entries[0].credentials = SorobanCredentials::AddressV2(creds(&mut entries[0]).clone());
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_UNSUPPORTED_CREDENTIAL_TYPE)
    );
}

#[test]
fn rejects_delegated_credentials() {
    let mut entries = pair();
    entries[0].credentials = SorobanCredentials::AddressWithDelegates(Default::default());
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_UNSUPPORTED_CREDENTIAL_TYPE)
    );
}

#[test]
fn rejects_sub_invocations() {
    let mut entries = pair();
    entries[0].root_invocation.sub_invocations =
        vec![entries[1].root_invocation.clone()].try_into().unwrap();
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_INVOCATION)
    );
}

#[test]
fn rejects_create_contract() {
    let mut entries = pair();
    entries[0].root_invocation.function =
        SorobanAuthorizedFunction::CreateContractHostFn(Default::default());
    let body = encoded(entries);
    assert!(!has_sep45_client_domain_arguments(&body).unwrap());
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_INVOCATION)
    );
}

#[test]
fn rejects_wrong_contract() {
    let mut entries = pair();
    call(&mut entries[0]).contract_address = wallet_address();
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_INVOCATION)
    );
}

#[test]
fn rejects_wrong_function() {
    let mut entries = pair();
    call(&mut entries[0]).function_name = ScSymbol("transfer".try_into().unwrap());
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_INVOCATION)
    );
}

#[test]
fn rejects_empty_argument_list() {
    let mut entries = pair();
    call(&mut entries[0]).args = Default::default();
    let body = encoded(entries);
    assert!(!has_sep45_client_domain_arguments(&body).unwrap());
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_excess_arguments() {
    let mut entries = pair();
    call(&mut entries[0]).args = vec![arg(fields()), ScVal::Void].try_into().unwrap();
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_non_map() {
    let body = encoded(unsigned_pair(ScVal::U32(1)));
    assert!(!has_sep45_client_domain_arguments(&body).unwrap());
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_null_map() {
    let body = encoded(unsigned_pair(ScVal::Map(None)));
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_duplicate_symbol() {
    let mut list = pairs(arg(fields()));
    list.push(list[0].clone());
    let body = encoded(unsigned_pair(map(list)));
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_non_symbol_key() {
    let mut list = pairs(arg(fields()));
    list[0].key = values::string("client_domain").unwrap();
    let body = encoded(unsigned_pair(map(list)));
    assert!(!has_sep45_client_domain_arguments(&body).unwrap());
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_non_string_value() {
    let mut list = pairs(arg(fields()));
    list[0].val = ScVal::Void;
    let body = encoded(unsigned_pair(map(list)));
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_invalid_utf8_in_key() {
    let mut list = pairs(arg(fields()));
    list[0].key = ScVal::Symbol(ScSymbol(vec![255].try_into().unwrap()));
    let body = encoded(unsigned_pair(map(list)));
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_invalid_utf8_in_value() {
    let mut list = pairs(arg(fields()));
    list[0].val = ScVal::String(ScString(vec![255].try_into().unwrap()));
    let body = encoded(unsigned_pair(map(list)));
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_inconsistent_extensions() {
    let mut entries = pair();
    let mut m = fields();
    m.insert("purpose", "other".into());
    entries[0] = entry45(wallet_address(), arg(m));
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_ARGUMENTS_MISMATCH)
    );
}

#[test]
fn binds_contract_account() {
    let mut m = fields();
    m.insert("account", user().public_key().to_string());
    let body = encoded(pair45(arg(m)));
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_ACCOUNT_MISMATCH)
    );
}

#[test]
fn binds_home_domain() {
    let mut m = fields();
    m.insert("home_domain", "other.test".into());
    let body = encoded(pair45(arg(m)));
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn binds_web_auth_domain() {
    let mut m = fields();
    m.insert("web_auth_domain", "other.test".into());
    let body = encoded(pair45(arg(m)));
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn binds_server_account() {
    let mut m = fields();
    m.insert("web_auth_domain_account", user().public_key().to_string());
    let body = encoded(pair45(arg(m)));
    assert!(
        verify_sep45_challenge(&body, &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_missing_home_domain() {
    let mut m = fields();
    m.remove("home_domain");
    assert!(
        verify_sep45_challenge(&encoded(pair45(arg(m))), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_empty_nonce() {
    let mut m = fields();
    m.insert("nonce", String::new());
    assert!(
        verify_sep45_challenge(&encoded(pair45(arg(m))), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn requires_nonce() {
    let mut m = fields();
    m.remove("nonce");
    assert!(
        verify_sep45_challenge(&encoded(pair45(arg(m))), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_missing_client_role() {
    let mut entries = pair();
    entries.remove(0);
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ROLE)
    );
}

#[test]
fn rejects_missing_server_role() {
    let mut entries = pair();
    entries.pop();
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ROLE)
    );
}

#[test]
fn rejects_duplicate_client_role() {
    let mut entries = pair();
    entries.push(entries[0].clone());
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ROLE)
    );
}

#[test]
fn rejects_duplicate_server_role() {
    let mut entries = pair();
    entries.push(entries[1].clone());
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ROLE)
    );
}

#[test]
fn rejects_domain_without_key() {
    let mut m = joined_fields();
    m.remove("client_domain_account");
    assert!(
        verify_sep45_challenge(&encoded(pair45(arg(m))), &joined45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_key_without_domain() {
    let mut m = joined_fields();
    m.remove("client_domain");
    let raw = encoded(pair45(arg(m)));
    assert!(has_sep45_client_domain_arguments(&raw).unwrap());
    assert!(
        verify_sep45_challenge(&raw, &joined45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_domain_role_without_arguments() {
    let mut entries = pair();
    entries.push(entry45(domain_signer().address(), arg(fields())));
    assert!(
        verify_sep45_challenge(&encoded(entries), &joined45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ROLE)
    );
}

#[test]
fn ignores_unaccepted_domain_request() {
    let proof = verify_sep45_challenge(&encoded(pair()), &joined45()).unwrap();
    assert_eq!(proof.client_domain(), None);
    assert_eq!(proof.client_domain_account(), None);
}

#[test]
fn rejects_unsolicited_domain() {
    assert!(
        verify_sep45_challenge(&encoded(triple()), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_CLIENT_DOMAIN_UNEXPECTED)
    );
}

#[test]
fn rejects_wrong_domain() {
    let mut inp = joined45();
    inp.request.client_domain = Some("other.test".into());
    assert!(
        verify_sep45_challenge(&encoded(triple()), &inp)
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn rejects_missing_discovered_signing_key() {
    let mut inp = joined45();
    inp.client_domain_account = None;
    assert!(
        verify_sep45_challenge(&encoded(triple()), &inp)
            .unwrap_err()
            .is(SEP45_CHAL_CLIENT_DOMAIN_SIGNING_KEY)
    );
}

#[test]
fn rejects_wrong_discovered_signing_key() {
    let mut inp = joined45();
    inp.client_domain_account = Some(user().public_key());
    assert!(
        verify_sep45_challenge(&encoded(triple()), &inp)
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ARGUMENTS)
    );
}

#[test]
fn requires_domain_role() {
    let mut entries = triple();
    entries.pop();
    assert!(
        verify_sep45_challenge(&encoded(entries), &joined45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ROLE)
    );
}

#[test]
fn expires_at_exact_ledger() {
    let mut inp = input45();
    inp.latest_ledger = 200;
    assert!(
        verify_sep45_challenge(&encoded(pair()), &inp)
            .unwrap_err()
            .is(SEP45_CHAL_SERVER_ENTRY_EXPIRED)
    );
}

#[test]
fn no_signature_vector() {
    let entries = unsigned_pair(arg(fields()));
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_SERVER_SIGNATURE_NOT_VECTOR)
    );
}

#[test]
fn ignores_invalid_signature_before_valid_candidate() {
    let mut entries = pair();
    let c = creds(&mut entries[1]);
    let ScVal::Vec(Some(records)) = &c.signature else {
        unreachable!()
    };
    c.signature = values::vector(vec![ScVal::Void, records[0].clone()]).unwrap();
    assert!(verify_sep45_challenge(&encoded(entries), &input45()).is_ok());
}

#[test]
fn binds_server_signature_to_network() {
    let mut inp = input45();
    inp.server.network_passphrase = "Other network".into();
    assert!(
        verify_sep45_challenge(&encoded(pair()), &inp)
            .unwrap_err()
            .is(SEP45_CHAL_NO_MATCHING_SERVER_SIGNATURE)
    );
}

#[test]
fn rejects_wrong_signature_key() {
    let mut entries = pair();
    entries[1] = user()
        .authorize_entry(&entries[1], 200, TESTNET, None)
        .unwrap();
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_NO_MATCHING_SERVER_SIGNATURE)
    );
}

#[test]
fn rejects_mutated_server_nonce() {
    let mut entries = pair();
    creds(&mut entries[1]).nonce += 1;
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_NO_MATCHING_SERVER_SIGNATURE)
    );
}

#[test]
fn server_signature_digest_failure_is_distinct() {
    let mut entries = pair();
    call(&mut entries[1]).args = vec![nested()].try_into().unwrap();
    assert!(
        verify_sep45_server_signature(&entries[1], &server().public_key(), TESTNET)
            .unwrap_err()
            .is(SEP45_CHAL_FAILED_TO_VERIFY_SERVER_SIGNATURE)
    );
}

#[test]
fn server_signature_must_belong_to_expected_address() {
    assert!(
        verify_sep45_server_signature(&pair()[1], &user().public_key(), TESTNET)
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_SERVER_SIGNATURE)
    );
}

#[test]
fn server_signature_rejects_source_credentials() {
    let mut entry = pair().remove(1);
    entry.credentials = SorobanCredentials::SourceAccount;
    assert!(
        verify_sep45_server_signature(&entry, &server().public_key(), TESTNET)
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ROLE)
    );
}

#[test]
fn rejects_duplicate_client_domain_role() {
    let mut entries = triple();
    entries.push(entries[2].clone());
    assert!(
        verify_sep45_challenge(&encoded(entries), &joined45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ROLE)
    );
}
#[test]
fn rejects_invalid_submission_encoding() {
    assert!(
        verify_sep45_submission("!", &input45())
            .err()
            .unwrap()
            .is(SEP45_CHAL_INVALID_XDR)
    );
}

#[test]
fn rejects_unrecognized_wallet_role() {
    let mut entries = pair();
    creds(&mut entries[0]).address = ScAddress::Contract(contract());
    assert!(
        verify_sep45_challenge(&encoded(entries), &input45())
            .unwrap_err()
            .is(SEP45_CHAL_INVALID_ROLE)
    );
}

#[test]
fn rejects_expired_submission() {
    let body = encoded(pair());
    assert!(
        verify_sep45_submission(&body, &input45())
            .err()
            .unwrap()
            .is(SEP45_AUTH_EXPIRED)
    );
}

#[tokio::test]
async fn parses_submission_for_independent_enforcement() -> Result<()> {
    let signed = authorized45().await;
    let challenge = verify_sep45_submission(signed.to_xdr(), &input45())?;
    assert_eq!(challenge.valid_until_ledger_seq(), 106);
    assert_eq!(challenge.entries(), signed.entries());
    let checked =
        simulate_sep45_challenge(&challenge, &Rpc::new([latest(105), success()]).rpc()).await?;
    assert_eq!(checked.latest_ledger, 101);
    Ok(())
}

#[test]
fn enforces_earliest_domain_expiry_on_return() {
    let mut entries = triple();
    creds(&mut entries[0]).signature_expiration_ledger = 120;
    creds(&mut entries[2]).signature_expiration_ledger = 103;
    let challenge = verify_sep45_submission(&encoded(entries), &joined45()).unwrap();
    assert_eq!(challenge.valid_until_ledger_seq(), 103);
}
