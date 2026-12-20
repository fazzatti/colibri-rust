//! Independent signing capabilities for local keys and external providers.
//!
//! A message signer alone cannot authorize an envelope. Pre-authorizations
//! match an exact transaction and never append a decorated signature.
use crate::{Result, async_trait, error::codes::*, hash, strkey::public_key, xdr::*};
use std::sync::{Arc, RwLock};

mod alternative;
mod delegated;
mod local;
pub use alternative::*;
pub use delegated::*;
pub use ed25519_dalek::SigningKey;
pub use local::*;

/// Declare the addresses a signing capability is willing to serve.
pub trait Targeted: Send + Sync {
    /// Whether to select this capability for the target address.
    fn signs_for(&self, target: &ScAddress) -> bool;
    /// Override when discovering accounts can fail, for example on a hardware device.
    fn try_signs_for(&self, target: &ScAddress) -> Result<bool> {
        Ok(self.signs_for(target))
    }
}
/// A key provider may be remote and may request confirmation asynchronously.
#[async_trait]
pub trait EnvelopeSigner: Targeted {
    /// Public ledger key identifying the signer.
    fn signer_key(&self) -> SignerKey;
    /// Obtain the signer key when an external provider may fail to supply one.
    fn try_signer_key(&self) -> Result<SignerKey> {
        Ok(self.signer_key())
    }
    /// Return a copy of the transaction with the requested signature applied.
    async fn sign_transaction(
        &self,
        envelope: &TransactionEnvelope,
        passphrase: &str,
    ) -> Result<TransactionEnvelope>;
}
/// Capability for an account’s preauthorized transaction key.
#[async_trait]
pub trait PreAuthTransactionSigner: Targeted {
    /// Preauthorized signer key recorded on the account.
    fn signer_key(&self) -> SignerKey;
    /// Obtain the preauthorization key from a possibly fallible provider.
    fn try_signer_key(&self) -> Result<SignerKey> {
        Ok(self.signer_key())
    }
    /// Check whether the existing authorization covers this network and transaction.
    async fn authorizes_transaction(
        &self,
        envelope: &TransactionEnvelope,
        passphrase: &str,
    ) -> Result<bool>;
}
/// Capability for signing Soroban invocation credentials.
#[async_trait]
pub trait AuthEntrySigner: Targeted {
    /// Authorize an entry for a network and ledger expiry, optionally at a delegate
    /// address.
    async fn sign_auth_entry(
        &self,
        entry: &SorobanAuthorizationEntry,
        valid_until: u32,
        passphrase: &str,
        for_address: Option<&ScAddress>,
    ) -> Result<SorobanAuthorizationEntry>;
}
/// Capability for signing standalone SEP-53 messages.
#[async_trait]
pub trait MessageSigner: Send + Sync {
    /// Account used to verify the returned signature.
    fn public_key(&self) -> AccountId;
    /// Sign the SEP-53 digest of the supplied message.
    async fn sign_message(&self, message: &[u8]) -> Result<[u8; 64]>;
}
/// Sign unmodified bytes. Used by signed-payload and external-device adapters.
pub trait RawSigner: Send + Sync {
    /// Identify the account whose key signs the bytes.
    fn signing_account(&self) -> Result<AccountId>;
    /// Produce exactly 64 bytes of Ed25519 signature over the supplied input.
    fn sign_bytes(&self, bytes: &[u8]) -> Result<[u8; 64]>;
}
/// A raw signer also capable of signing envelopes and address authorizations.
pub trait KeypairSigner: RawSigner + EnvelopeSigner + AuthEntrySigner {}
impl<T: RawSigner + EnvelopeSigner + AuthEntrySigner> KeypairSigner for T {}

/// The set of signing roles requested for a workflow.
#[derive(Clone, Default)]
pub struct Signers {
    /// Signers that add decorated signatures to envelopes.
    pub envelopes: Vec<Arc<dyn EnvelopeSigner>>,
    /// Keys that authorize a specific transaction without adding a signature.
    pub preauthorized: Vec<Arc<dyn PreAuthTransactionSigner>>,
    /// Signers available to satisfy Soroban address credentials.
    pub auth: Vec<Arc<dyn AuthEntrySigner>>,
}
impl Signers {
    /// Register the same signer for both envelopes and authorization entries.
    #[must_use]
    pub fn with_keypair(mut self, signer: impl KeypairSigner + 'static) -> Self {
        let shared = Arc::new(signer);
        self.envelopes.push(shared.clone());
        self.auth.push(shared);
        self
    }
    /// Register a signer exclusively for envelope signatures.
    #[must_use]
    pub fn with_envelope(mut self, signer: impl EnvelopeSigner + 'static) -> Self {
        self.envelopes.push(Arc::new(signer));
        self
    }
    /// Register a signer exclusively for Soroban address authorizations.
    #[must_use]
    pub fn with_auth(mut self, signer: impl AuthEntrySigner + 'static) -> Self {
        self.auth.push(Arc::new(signer));
        self
    }
    /// Add a preauthorized transaction capability.
    #[must_use]
    pub fn with_preauthorization(
        mut self,
        signer: impl PreAuthTransactionSigner + 'static,
    ) -> Self {
        self.preauthorized.push(Arc::new(signer));
        self
    }
}
impl From<LocalSigner> for Signers {
    fn from(signer: LocalSigner) -> Self {
        Self::default().with_keypair(signer)
    }
}

#[derive(Clone, Default)]
struct Targets(Arc<RwLock<Vec<ScAddress>>>);
impl Targets {
    fn add(&self, target: ScAddress) {
        let mut values = self.0.write().expect("target lock");
        if !values.contains(&target) {
            values.push(target);
        }
    }
    fn remove(&self, target: &ScAddress) {
        self.0.write().expect("target lock").retain(|v| v != target);
    }
    fn all(&self) -> Vec<ScAddress> {
        self.0.read().expect("target lock").clone()
    }
    fn contains(&self, target: &ScAddress) -> bool {
        self.0.read().expect("target lock").contains(target)
    }
}
/// Derive the four-byte hint from the end of the account’s public key.
pub fn hint(key: &AccountId) -> SignatureHint {
    let bytes = public_key(key);
    SignatureHint(tail(&bytes))
}
fn tail(bytes: &[u8]) -> [u8; 4] {
    let mut hint = [0; 4];
    let final_bytes = &bytes[bytes.len().saturating_sub(4)..];
    hint[..final_bytes.len()].copy_from_slice(final_bytes);
    hint
}
/// A signature covers the envelope without its outer signatures. For a fee
/// bump it also binds the signed inner transaction.
pub fn transaction_hash(envelope: &TransactionEnvelope, passphrase: &str) -> Result<[u8; 32]> {
    transaction_hash_with_id(envelope, hash(passphrase))
}
/// Stream the signature base into the digest. This avoids copying the envelope,
/// serializing the complete payload into a second buffer, or hashing the
/// passphrase once per transaction when associating a whole ledger.
pub(crate) fn transaction_hash_with_id(
    envelope: &TransactionEnvelope,
    network_id: [u8; 32],
) -> Result<[u8; 32]> {
    use sha2::{Digest, Sha256};
    let mut state = Sha256::new();
    state.update(network_id);
    let kind = if matches!(envelope, TransactionEnvelope::TxFeeBump(_)) {
        EnvelopeType::TxFeeBump
    } else {
        EnvelopeType::Tx
    };
    state.update((kind as i32).to_be_bytes());
    // Account for the network hash and the tagged union in the XDR budget.
    let mut limits = crate::wire::limits();
    limits.len -= 36;
    limits.depth -= 2;
    let mut writer = Limited::new(state, limits);
    match envelope {
        TransactionEnvelope::TxV0(e) => Transaction::from(&e.tx).write_xdr(&mut writer),
        TransactionEnvelope::Tx(e) => e.tx.write_xdr(&mut writer),
        TransactionEnvelope::TxFeeBump(e) => e.tx.write_xdr(&mut writer),
    }?;
    Ok(writer.inner.finalize().into())
}
/// Borrow the outer signature list for any supported envelope version.
pub fn signatures(envelope: &TransactionEnvelope) -> &[DecoratedSignature] {
    match envelope {
        TransactionEnvelope::TxV0(e) => &e.signatures,
        TransactionEnvelope::Tx(e) => &e.signatures,
        TransactionEnvelope::TxFeeBump(e) => &e.signatures,
    }
}
/// Append atomically. The original envelope is left intact even on overflow.
pub fn append_signature(
    envelope: &TransactionEnvelope,
    signature: DecoratedSignature,
) -> Result<TransactionEnvelope> {
    let mut updated = envelope.clone();
    let signatures = match &mut updated {
        TransactionEnvelope::TxV0(e) => &mut e.signatures,
        TransactionEnvelope::Tx(e) => &mut e.signatures,
        TransactionEnvelope::TxFeeBump(e) => &mut e.signatures,
    };
    let mut next = std::mem::take(signatures).into_vec();
    next.push(signature);
    *signatures = next.try_into()?;
    Ok(updated)
}
fn decorated(hint: SignatureHint, bytes: [u8; 64]) -> DecoratedSignature {
    DecoratedSignature {
        hint,
        signature: Signature(
            bytes
                .try_into()
                .expect("a 64-byte signature fits the XDR bound"),
        ),
    }
}
/// Verify a single appended signature against the claimed key and payload.
/// Hash-X and signed-payload keys use their own signing rules.
pub fn verify_decorated(
    key: &SignerKey,
    digest: &[u8; 32],
    signature: &DecoratedSignature,
) -> bool {
    let bytes = signature.signature.0.as_slice();
    match key {
        SignerKey::Ed25519(raw) => verify_with_hint(raw, digest, signature, tail(&raw.0)),
        SignerKey::HashX(expected) => {
            tail(&expected.0) == signature.hint.0 && hash(bytes) == expected.0
        }
        SignerKey::Ed25519SignedPayload(record) => {
            let hint = payload_hint(&record.ed25519.0, &record.payload);
            verify_with_hint(&record.ed25519, &record.payload, signature, hint)
        }
        SignerKey::PreAuthTx(_) => false,
    }
}
fn verify_with_hint(
    raw: &Uint256,
    message: &[u8],
    signature: &DecoratedSignature,
    expected: [u8; 4],
) -> bool {
    signature.hint.0 == expected
        && verify_signature(
            &crate::strkey::account_id(raw.0),
            message,
            &signature.signature.0,
        )
}
fn payload_hint(account: &[u8; 32], payload: &[u8]) -> [u8; 4] {
    let mut bytes = tail(account);
    for (byte, mix) in bytes.iter_mut().zip(tail(payload)) {
        *byte ^= mix;
    }
    bytes
}
