use super::*;
use std::collections::BTreeSet;

/// Account and threshold needed to sign one transaction envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvelopeRequirement {
    /// Base account ID after resolving any muxed source.
    pub address: AccountId,
    /// Highest required authorization category for this account.
    pub threshold: OperationThreshold,
}
/// First occurrence determines order. Repeated accounts use the highest threshold.
/// Fee bumps require only a low-threshold authorization from the outer payer.
pub fn envelope_signing_requirements(tx: &TransactionEnvelope) -> Vec<EnvelopeRequirement> {
    let source = tx::source(tx).account_id();
    if tx::is_fee_bump(tx) {
        return vec![EnvelopeRequirement {
            address: source,
            threshold: OperationThreshold::Low,
        }];
    }
    let mut requirements = vec![EnvelopeRequirement {
        address: source.clone(),
        threshold: OperationThreshold::Medium,
    }];
    for operation in tx::operations(tx) {
        let threshold = match &operation.body {
            OperationBody::InvokeHostFunction(_) => OperationThreshold::Medium,
            _ => match auth::classic_threshold(operation) {
                None => continue,
                Some(r) => r.threshold,
            },
        };
        let address = operation
            .source_account
            .clone()
            .map_or_else(|| source.clone(), MuxedAccount::account_id);
        if let Some(r) = requirements.iter_mut().find(|r| r.address == address) {
            r.threshold = r.threshold.max(threshold);
        } else {
            requirements.push(EnvelopeRequirement { address, threshold });
        }
    }
    requirements
}

#[derive(Clone, Copy)]
enum Provider<'a> {
    Sign(&'a dyn EnvelopeSigner),
    PreAuth(&'a dyn PreAuthTransactionSigner),
}
struct Identity<'a> {
    provider: Provider<'a>,
    key: SignerKey,
}
fn identify(signers: &Signers) -> Result<Vec<Identity<'_>>> {
    let ordinary = signers.envelopes.iter().map(|v| Provider::Sign(v.as_ref()));
    let preauth = signers
        .preauthorized
        .iter()
        .map(|v| Provider::PreAuth(v.as_ref()));
    ordinary
        .chain(preauth)
        .enumerate()
        .map(|(index, provider)| {
            let key = match provider {
                Provider::Sign(s) => s.try_signer_key(),
                Provider::PreAuth(s) => s.try_signer_key(),
            };
            key.map(|key| Identity { key, provider })
                .map_err(|e| SEN_005.data(json!({"index":index})).with_cause(e))
        })
        .collect()
}
fn for_account<'a>(
    identities: &'a [Identity<'a>],
    account: &AccountId,
) -> Result<&'a Identity<'a>> {
    let target = ScAddress::Account(account.clone());
    let mut keys = BTreeSet::new();
    let mut first = None;
    for id in identities {
        let matched = match id.provider {
            Provider::Sign(s) => s.try_signs_for(&target),
            Provider::PreAuth(s) => s.try_signs_for(&target),
        }
        .map_err(|e| SEN_010.caused_by(e))?;
        if matched {
            if !keys.insert(&id.key) {
                return Err(duplicate(&id.key));
            }
            first.get_or_insert(id);
        }
    }
    if keys.len() > 1 {
        return Err(SEN_009.data(json!({"address":account.to_string(),"keys":keys.iter().map(ToString::to_string).collect::<Vec<_>>()})));
    }
    first.ok_or_else(|| SEN_003.data(json!({"requiredSigner":account.to_string()})))
}
fn duplicate(key: &SignerKey) -> ColibriError {
    SEN_006.data(json!({"signerKey":key.to_string()}))
}
fn extras(tx: &TransactionEnvelope) -> &[SignerKey] {
    if let TransactionEnvelope::Tx(e) = tx
        && let Preconditions::V2(cond) = &e.tx.cond
    {
        return &cond.extra_signers;
    }
    &[]
}
fn exact<'a>(identities: &'a [Identity<'a>], extra: &SignerKey) -> Result<&'a Identity<'a>> {
    if matches!(extra, SignerKey::PreAuthTx(_)) {
        return Err(SEN_008.failure());
    }
    let mut matching = identities.iter().filter(|id| id.key == *extra);
    let first = matching
        .next()
        .ok_or_else(|| SEN_007.data(json!({"extraSigner":extra.to_string()})))?;
    if matching.next().is_some() {
        return Err(duplicate(extra));
    }
    Ok(first)
}
fn choose<'a>(
    tx: &TransactionEnvelope,
    requirements: &[EnvelopeRequirement],
    identities: &'a [Identity<'a>],
) -> Result<Vec<&'a Identity<'a>>> {
    let mut selected = vec![];
    let mut keys = BTreeSet::new();
    for requirement in requirements {
        let id = for_account(identities, &requirement.address)?;
        if keys.insert(&id.key) {
            selected.push(id);
        }
    }
    for key in extras(tx) {
        let id = exact(identities, key)?;
        if keys.insert(&id.key) {
            selected.push(id);
        }
    }
    Ok(selected)
}
fn validate(
    before: &TransactionEnvelope,
    after: &TransactionEnvelope,
    passphrase: &str,
    key: &SignerKey,
) -> Result<()> {
    let sig = signer::signatures(after)
        .last()
        .ok_or_else(|| SEN_014.error("No appended signature"))?;
    let expected =
        signer::append_signature(before, sig.clone()).map_err(|e| SEN_014.caused_by(e))?;
    if expected != *after {
        return Err(SEN_014.error("Signer changed the transaction or existing signatures"));
    }
    let digest = signer::transaction_hash(before, passphrase).map_err(|e| SEN_014.caused_by(e))?;
    if !signer::verify_decorated(key, &digest, sig) {
        return Err(SEN_014.error("Signature did not verify for the selected signer"));
    }
    Ok(())
}
async fn authorize(
    id: &Identity<'_>,
    tx: TransactionEnvelope,
    passphrase: &str,
) -> Result<TransactionEnvelope> {
    match id.provider {
        Provider::PreAuth(s) => {
            let approved = s
                .authorizes_transaction(&tx, passphrase)
                .await
                .map_err(|e| SEN_011.caused_by(e))?;
            if !approved {
                return Err(SEN_012.failure());
            }
            Ok(tx)
        }
        Provider::Sign(s) => {
            let signed = s
                .sign_transaction(&tx, passphrase)
                .await
                .map_err(|e| SEN_004.caused_by(e))?;
            validate(&tx, &signed, passphrase, &id.key)?;
            Ok(signed)
        }
    }
}
/// Preflight every required target and extra signer before contacting a signer.
/// Sign once per key, preserving the exact pre-existing envelope.
pub async fn sign_envelope(
    tx: &TransactionEnvelope,
    requirements: &[EnvelopeRequirement],
    signers: &Signers,
    passphrase: &str,
) -> Result<TransactionEnvelope> {
    if requirements.is_empty() {
        return Err(SEN_001.failure());
    }
    if signers.envelopes.is_empty() && signers.preauthorized.is_empty() && signers.auth.is_empty() {
        return Err(SEN_002.failure());
    }
    let identities = identify(signers)?;
    let selected = choose(tx, requirements, &identities)?;
    let mut result = tx.clone();
    for id in selected {
        result = authorize(id, result, passphrase).await?;
    }
    Ok(result)
}
