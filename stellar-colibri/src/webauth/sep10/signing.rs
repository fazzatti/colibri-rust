use super::*;

fn failed(error: ColibriError) -> ColibriError {
    if error.code.starts_with("SEP10_") {
        error
    } else {
        SEP10_SIGNING_FAILED.caused_by(error)
    }
}
/// Require an Ed25519 account key from the selected wallet.
pub fn sep10_signer_key(signer: &dyn EnvelopeSigner) -> Result<AccountId> {
    match signer.try_signer_key().map_err(failed)? {
        SignerKey::Ed25519(raw) => Ok(AccountId(PublicKey::PublicKeyTypeEd25519(raw))),
        _ => Err(SEP10_SIGNING_FAILED.error("SEP-10 requires an Ed25519 signer")),
    }
}
fn unchanged(before: &TransactionEnvelope, after: &TransactionEnvelope) -> bool {
    match (before, after) {
        (TransactionEnvelope::Tx(a), TransactionEnvelope::Tx(b)) => a.tx == b.tx,
        (TransactionEnvelope::TxV0(a), TransactionEnvelope::TxV0(b)) => a.tx == b.tx,
        _ => false,
    }
}
fn inspect_signatures(
    before: &TransactionEnvelope,
    after: &TransactionEnvelope,
    digest: &[u8; 32],
    account: &AccountId,
) -> Result<()> {
    let mut added = signer::signatures(after).iter().collect::<Vec<_>>();
    for existing in signer::signatures(before) {
        let i = added.iter().position(|s| *s == existing).ok_or_else(|| {
            SEP10_SIGNING_FAILED.error("Signer removed or changed an existing signature")
        })?;
        added.swap_remove(i);
    }
    let PublicKey::PublicKeyTypeEd25519(key) = &account.0;
    let key = SignerKey::Ed25519(key.clone());
    if added.is_empty()
        || !added
            .iter()
            .all(|s| signer::verify_decorated(&key, digest, s))
    {
        return Err(SEP10_SIGNING_FAILED.error("Expected a valid signature from the declared key"));
    }
    Ok(())
}
async fn sign(
    tx: &TransactionEnvelope,
    passphrase: &str,
    signer: &dyn EnvelopeSigner,
    key: &AccountId,
) -> Result<TransactionEnvelope> {
    let signed = signer
        .sign_transaction(tx, passphrase)
        .await
        .map_err(failed)?;
    if !unchanged(tx, &signed) {
        return Err(SEP10_SIGNING_FAILED.error("Signer changed the challenge"));
    }
    signer::transaction_hash(tx, passphrase)
        .map_err(failed)
        .and_then(|digest| inspect_signatures(tx, &signed, &digest, key))?;
    Ok(signed)
}
/// Ask a signer to append its signature and check the returned transaction and
/// signatures.
pub async fn sign_sep10_transaction(
    tx: &TransactionEnvelope,
    passphrase: &str,
    signer: &dyn EnvelopeSigner,
) -> Result<TransactionEnvelope> {
    let key = sep10_signer_key(signer)?;
    sign(tx, passphrase, signer, &key).await
}
type Prompt<'a> = (&'a dyn EnvelopeSigner, AccountId);
fn prompts<'a>(
    challenge: &Sep10Challenge,
    credentials: &Sep10Credentials<'a>,
) -> Result<Vec<Prompt<'a>>> {
    if credentials.signers.is_empty() {
        return Err(SEP10_SIGNING_FAILED.error("At least one account signer is required"));
    }
    let domain = if let Some(expected) = challenge.client_domain_account() {
        let signer = credentials
            .client_domain_signer
            .ok_or_else(|| SEP10_CLIENT_DOMAIN_SIGNER_MISSING.failure())?;
        let key = sep10_signer_key(signer)?;
        if &key != expected {
            return Err(SEP10_CHAL_CLIENT_DOMAIN_SIGNING_KEY.failure());
        }
        Some((signer, key))
    } else {
        None
    };
    let mut prompts = Vec::with_capacity(credentials.signers.len() + 1);
    for &signer in &credentials.signers {
        prompts.push((signer, sep10_signer_key(signer)?))
    }
    prompts.extend(domain);
    Ok(prompts)
}
impl Sep10Client {
    /// Prompt account signers and the optional client-domain signer in order, rechecking
    /// validity between prompts.
    pub async fn sign_challenge(
        &self,
        challenge: &Sep10Challenge,
        credentials: &Sep10Credentials<'_>,
    ) -> Result<Sep10SignedChallenge> {
        credentials.check_signal()?;
        self.check(challenge)?;
        let mut transaction = challenge.transaction().clone();
        for (signer, key) in prompts(challenge, credentials)? {
            let output = sign(&transaction, challenge.network_passphrase(), signer, &key).await;
            credentials.check_signal()?;
            transaction = output?;
            self.check(challenge)?;
        }
        wire::base64(&transaction)
            .map_err(failed)
            .map(|xdr| Sep10SignedChallenge {
                original: challenge.clone(),
                transaction: Arc::new(transaction),
                xdr: xdr.into(),
            })
    }
}
