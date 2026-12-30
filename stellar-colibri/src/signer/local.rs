use super::*;
use crate::{
    auth,
    strkey::{SecretSeed, account_id},
    wire,
};
use ed25519_dalek::{Signature as DalekSignature, Signer as DalekSigner, VerifyingKey};
use rand::{RngCore, rngs::OsRng};
use sha2::{Digest, Sha256};
use std::{
    fmt,
    sync::atomic::{AtomicBool, Ordering},
};

/// Ed25519 signer. Clones share one lifetime, target list and visibility setting.
/// Destroying a signer invalidates its clones. Public verification still works.
///
/// Use a fresh throwaway key for local tests. Calling [Self::destroy] affects
/// every handle sharing this signing key. A signed message can still be verified
/// after destruction. Message signatures and transaction signatures use different
/// inputs. Use [Self::sign_envelope] for a transaction.
///
/// ```rust
/// use stellar_colibri::{LocalSigner, Result};
///
/// fn main() -> Result<()> {
///     let signer = LocalSigner::generate_random();
///     let worker = signer.clone();
///     let signature = worker.sign_message(b"invoice 42")?;
///     signer.destroy();
///     assert!(worker.is_destroyed());
///     assert!(worker.sign_message(b"invoice 43").is_err());
///     assert!(worker.verify_message(b"invoice 42", signature));
///     Ok(())
/// }
/// ```
#[derive(Clone)]
pub struct LocalSigner {
    public: AccountId,
    state: Arc<KeyState>,
    targets: Targets,
}
struct KeyState {
    secret: RwLock<Option<Arc<SigningKey>>>,
    hidden: AtomicBool,
}
impl LocalSigner {
    /// Decode an S seed into a local Ed25519 signer.
    pub fn from_secret(secret: &str) -> Result<Self> {
        if secret.parse::<AccountId>().is_ok() {
            return Err(SIG_LOC_007.failure());
        }
        secret
            .parse::<SecretSeed>()
            .map(|s| Self::from_seed(s.0))
            .map_err(|_| SIG_LOC_008.error("Invalid Stellar Ed25519 seed"))
    }
    /// Construct a signer from a 32-byte Ed25519 seed.
    pub fn from_seed(seed: [u8; 32]) -> Self {
        Self::from_keypair(Arc::new(SigningKey::from_bytes(&seed)))
    }
    /// Share a signing key with an existing caller. The caller keeps its original handle.
    pub fn from_keypair(key: Arc<SigningKey>) -> Self {
        let public = account_id(key.verifying_key().to_bytes());
        let targets = Targets::default();
        targets.add(ScAddress::Account(public.clone()));
        Self {
            public,
            targets,
            state: Arc::new(KeyState {
                secret: RwLock::new(Some(key)),
                hidden: AtomicBool::new(false),
            }),
        }
    }
    /// Generate a fresh key pair from the operating system CSPRNG.
    pub fn generate_random() -> Self {
        let mut seed = zeroize::Zeroizing::new([0; 32]);
        OsRng.fill_bytes(seed.as_mut());
        Self::from_keypair(Arc::new(SigningKey::from_bytes(&seed)))
    }
    /// Disable seed export through this signer and all handles sharing it.
    #[must_use]
    pub fn hide_secret(self) -> Self {
        self.state.hidden.store(true, Ordering::Release);
        self
    }
    /// Public account ID. Remains available after key destruction.
    pub fn public_key(&self) -> AccountId {
        self.public.clone()
    }
    /// The signer’s own public key as a Soroban account address.
    pub fn address(&self) -> ScAddress {
        ScAddress::Account(self.public_key())
    }
    /// Account signer key for native account operations.
    pub fn signer_key(&self) -> SignerKey {
        SignerKey::Ed25519(Uint256(public_key(&self.public)))
    }
    fn key(&self) -> Result<Arc<SigningKey>> {
        self.state
            .secret
            .read()
            .expect("key lock")
            .clone()
            .ok_or_else(|| SIG_LOC_003.failure())
    }
    /// Returns a zeroizing seed whose Debug format is redacted.
    pub fn secret_key(&self) -> Result<SecretSeed> {
        if self.state.hidden.load(Ordering::Acquire) {
            return Err(SIG_LOC_002.failure());
        }
        self.key().map(|key| SecretSeed(key.to_bytes()))
    }
    /// Drop the shared private key and prevent new signing requests. In-flight requests
    /// can finish.
    pub fn destroy(&self) {
        self.state.secret.write().expect("key lock").take();
    }
    /// Whether this handle and its clones have released the key.
    pub fn is_destroyed(&self) -> bool {
        self.state.secret.read().expect("key lock").is_none()
    }
    /// Allow signer selection for an additional address.
    pub fn add_target(&self, target: ScAddress) {
        self.targets.add(target);
    }
    /// Snapshot of the addresses currently targeted by this signer.
    pub fn targets(&self) -> Vec<ScAddress> {
        self.targets.all()
    }
    /// Stop targeting another address. The signer’s own address is permanent.
    pub fn remove_target(&self, target: &ScAddress) -> Result<()> {
        if target == &self.address() {
            return Err(SIG_LOC_001.failure());
        }
        self.targets.remove(target);
        Ok(())
    }
    /// Whether the signer is configured to act for the given address.
    pub fn signs_for(&self, target: &ScAddress) -> bool {
        self.targets.contains(target)
    }

    /// Raw Ed25519 signature over the supplied bytes.
    pub fn sign(&self, data: impl AsRef<[u8]>) -> Result<[u8; 64]> {
        self.key().map(|key| key.sign(data.as_ref()).to_bytes())
    }
    /// Check a raw Ed25519 signature against this signer’s public key.
    pub fn verify_signature(&self, data: impl AsRef<[u8]>, signature: impl AsRef<[u8]>) -> bool {
        verify_signature(&self.public, data.as_ref(), signature.as_ref())
    }
    /// Sign the network-independent SEP-53 message digest.
    pub fn sign_message(&self, message: impl AsRef<[u8]>) -> Result<[u8; 64]> {
        self.sign(message_hash(message.as_ref()))
            .map_err(|_| SIG_LOC_004.failure())
    }
    /// Verify a SEP-53 message signature with the signer’s public key.
    pub fn verify_message(&self, message: impl AsRef<[u8]>, signature: impl AsRef<[u8]>) -> bool {
        verify_message(&self.public, message.as_ref(), signature.as_ref())
    }
    /// Sign the network-bound transaction hash and append a decorated signature to a
    /// copy.
    pub fn sign_envelope(
        &self,
        tx: &TransactionEnvelope,
        passphrase: &str,
    ) -> Result<TransactionEnvelope> {
        let digest = transaction_hash(tx, passphrase)?;
        let sig = self.sign(digest)?;
        append_signature(tx, decorated(hint(&self.public), sig))
    }
    /// Return the signed envelope in base64 XDR.
    pub fn sign_transaction_xdr(
        &self,
        tx: &TransactionEnvelope,
        passphrase: &str,
    ) -> Result<String> {
        self.sign_envelope(tx, passphrase)
            .and_then(|v| wire::base64(&v))
    }
    /// Add an Ed25519 authorization signature for the entry’s root or a specified
    /// delegate.
    pub fn authorize_entry(
        &self,
        entry: &SorobanAuthorizationEntry,
        until: u32,
        passphrase: &str,
        for_address: Option<&ScAddress>,
    ) -> Result<SorobanAuthorizationEntry> {
        let key = self.key()?;
        auth::authorize_entry(entry, until, passphrase, for_address, |digest| {
            let signature = key.sign(&digest).to_bytes();
            Ok(auth::ed25519_signature(&self.public, signature))
        })
    }
}
impl fmt::Debug for LocalSigner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocalSigner")
            .field("public_key", &self.public.to_string())
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for LocalSigner {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        serde_json::json!({"publicKey":self.public.to_string()}).serialize(s)
    }
}
impl Targeted for LocalSigner {
    fn signs_for(&self, target: &ScAddress) -> bool {
        self.signs_for(target)
    }
}
impl RawSigner for LocalSigner {
    fn signing_account(&self) -> Result<AccountId> {
        Ok(self.public_key())
    }
    fn sign_bytes(&self, data: &[u8]) -> Result<[u8; 64]> {
        self.sign(data)
    }
}
#[async_trait]
impl EnvelopeSigner for LocalSigner {
    fn signer_key(&self) -> SignerKey {
        self.signer_key()
    }
    async fn sign_transaction(
        &self,
        tx: &TransactionEnvelope,
        passphrase: &str,
    ) -> Result<TransactionEnvelope> {
        self.sign_envelope(tx, passphrase)
    }
}
#[async_trait]
impl AuthEntrySigner for LocalSigner {
    async fn sign_auth_entry(
        &self,
        entry: &SorobanAuthorizationEntry,
        valid_until: u32,
        passphrase: &str,
        for_address: Option<&ScAddress>,
    ) -> Result<SorobanAuthorizationEntry> {
        self.authorize_entry(entry, valid_until, passphrase, for_address)
    }
}
#[async_trait]
impl MessageSigner for LocalSigner {
    fn public_key(&self) -> AccountId {
        self.public_key()
    }
    async fn sign_message(&self, data: &[u8]) -> Result<[u8; 64]> {
        self.sign_message(data)
    }
}

/// Verify a raw Ed25519 signature with the public account alone.
pub fn verify_signature(account: &AccountId, data: &[u8], signature: &[u8]) -> bool {
    let Ok(key) = VerifyingKey::from_bytes(&public_key(account)) else {
        return false;
    };
    let Ok(signature) = DalekSignature::from_slice(signature) else {
        return false;
    };
    key.verify_strict(data, &signature).is_ok()
}
/// Compute the network-independent SEP-53 digest of the exact message bytes.
pub fn message_hash(message: &[u8]) -> [u8; 32] {
    Sha256::new()
        .chain_update(b"Stellar Signed Message:\n")
        .chain_update(message)
        .finalize()
        .into()
}
/// Verify a SEP-53 signature against a public account ID.
pub fn verify_message(account: &AccountId, message: &[u8], signature: &[u8]) -> bool {
    verify_signature(account, &message_hash(message), signature)
}
