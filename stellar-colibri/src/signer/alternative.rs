use super::*;
use crate::{strkey::PreAuthTx, wire};
use rand::{RngCore, rngs::OsRng};
use zeroize::Zeroizing;

/// Transaction adapters can control hashing and collection of signatures.
/// An implementation must bind the supplied network passphrase in its digest.
pub trait SignableTransaction: Sized {
    /// Compute the network-specific transaction digest.
    fn digest(&self, passphrase: &str) -> Result<[u8; 32]>;
    /// Return a copy with one more decorated signature.
    fn signed_with(&self, signature: DecoratedSignature) -> Result<Self>;
    /// Serialize this signed or unsigned envelope as base64 XDR.
    fn envelope_xdr(&self) -> Result<String>;
}
impl SignableTransaction for TransactionEnvelope {
    fn digest(&self, passphrase: &str) -> Result<[u8; 32]> {
        transaction_hash(self, passphrase)
    }
    fn signed_with(&self, signature: DecoratedSignature) -> Result<Self> {
        append_signature(self, signature)
    }
    fn envelope_xdr(&self) -> Result<String> {
        wire::base64(self)
    }
}

macro_rules! targets {
    ($ty:ty) => {
        impl $ty {
            /// Allow this signer to act for another account.
            pub fn add_target(&self, key: AccountId) {
                self.targets.add(ScAddress::Account(key));
            }
            /// Stop selecting this signer for the given account.
            pub fn remove_target(&self, key: &AccountId) {
                self.targets.remove(&ScAddress::Account(key.clone()));
            }
            /// Snapshot the addresses currently assigned to this signer.
            pub fn targets(&self) -> Vec<ScAddress> {
                self.targets.all()
            }
        }
        impl Targeted for $ty {
            fn signs_for(&self, target: &ScAddress) -> bool {
                self.targets.contains(target)
            }
        }
    };
}
/// Hash-X authorization reveals the preimage in the signed transaction.
#[derive(Clone)]
pub struct HashXSigner {
    hash: [u8; 32],
    targets: Targets,
    state: Arc<RwLock<Option<Zeroizing<Vec<u8>>>>>,
    hidden: bool,
}
targets!(HashXSigner);
impl HashXSigner {
    /// Retain an arbitrary preimage of up to 64 bytes for Hash-X signing.
    pub fn from_preimage(preimage: impl AsRef<[u8]>) -> Result<Self> {
        Self::build(preimage.as_ref())
    }
    fn build(data: &[u8]) -> Result<Self> {
        if data.len() > 64 {
            return Err(SIG_HSX_001.data(serde_json::json!({"length":data.len()})));
        }
        Ok(Self {
            hash: hash(data),
            targets: Targets::default(),
            hidden: false,
            state: Arc::new(RwLock::new(Some(Zeroizing::new(data.to_vec())))),
        })
    }
    /// Generate a random 32-byte preimage from the operating system.
    pub fn generate_random() -> Result<Self> {
        Self::with_rng(&mut OsRng)
    }
    /// Generate the preimage with a caller-supplied cryptographic random source.
    pub fn with_rng(rng: &mut (impl rand::CryptoRng + RngCore)) -> Result<Self> {
        let mut bytes = Zeroizing::new([0u8; 32]);
        rng.try_fill_bytes(bytes.as_mut())
            .map_err(|e| SIG_HSX_004.caused_by(e))
            .and_then(|_| Self::build(bytes.as_slice()))
    }
    /// Disable the getter on this handle. The preimage is still visible in signed
    /// envelopes.
    #[must_use]
    pub fn hide_preimage(mut self) -> Self {
        self.hidden = true;
        self
    }
    /// Return the 32-byte digest to install as an account signer.
    pub fn hash(&self) -> [u8; 32] {
        self.hash
    }
    /// Copy the preimage into a zeroizing buffer if access is still allowed.
    pub fn preimage(&self) -> Result<Zeroizing<Vec<u8>>> {
        if self.hidden {
            return Err(SIG_HSX_002.failure());
        }
        self.read()
    }
    fn read(&self) -> Result<Zeroizing<Vec<u8>>> {
        self.state
            .read()
            .expect("preimage lock")
            .clone()
            .ok_or_else(|| SIG_HSX_003.failure())
    }
    /// Drop the shared preimage, preventing future reads and signatures across clones.
    pub fn destroy(&self) {
        self.state.write().expect("preimage lock").take();
    }
    /// Append the preimage and the digest hint to a transaction copy.
    pub fn sign<T: SignableTransaction>(&self, tx: &T) -> Result<T> {
        let bytes = self.read()?;
        let signature = Signature(
            bytes
                .as_slice()
                .try_into()
                .expect("preimage length checked at construction"),
        );
        tx.signed_with(DecoratedSignature {
            hint: SignatureHint(tail(&self.hash)),
            signature,
        })
        .map_err(|e| SIG_HSX_007.caused_by(e))
    }
    /// Sign with Hash-X and return the resulting envelope in base64.
    pub fn sign_transaction_xdr(&self, tx: &impl SignableTransaction) -> Result<String> {
        self.sign(tx)?
            .envelope_xdr()
            .map_err(|e| SIG_HSX_008.caused_by(e))
    }
}
#[async_trait]
impl EnvelopeSigner for HashXSigner {
    fn signer_key(&self) -> SignerKey {
        SignerKey::HashX(Uint256(self.hash))
    }
    async fn sign_transaction(
        &self,
        tx: &TransactionEnvelope,
        _passphrase: &str,
    ) -> Result<TransactionEnvelope> {
        self.sign(tx)
    }
}

/// Pre-authorized transaction key. No signature bytes are emitted.
#[derive(Clone)]
pub struct PreAuthorizedTransactionSigner {
    hash: [u8; 32],
    targets: Targets,
}
targets!(PreAuthorizedTransactionSigner);
impl PreAuthorizedTransactionSigner {
    /// Create a preauthorized signer from an exact 32-byte transaction hash.
    pub fn from_hash(value: impl AsRef<[u8]>) -> Result<Self> {
        Self::parse(value.as_ref())
    }
    fn parse(bytes: &[u8]) -> Result<Self> {
        let hash = bytes
            .try_into()
            .map_err(|_| SIG_PAT_001.data(serde_json::json!({"length":bytes.len()})))?;
        Ok(Self {
            hash,
            targets: Targets::default(),
        })
    }
    /// Decode a T-address signer key.
    pub fn from_key(value: &str) -> Result<Self> {
        value
            .parse::<PreAuthTx>()
            .map(|key| Self {
                hash: key.0,
                targets: Targets::default(),
            })
            .map_err(|_| SIG_PAT_003.failure())
    }
    /// Bind the signer to a specific transaction and network.
    pub fn from_transaction(tx: &impl SignableTransaction, passphrase: &str) -> Result<Self> {
        tx.digest(passphrase)
            .map(|hash| Self {
                hash,
                targets: Targets::default(),
            })
            .map_err(|e| SIG_PAT_002.caused_by(e))
    }
    /// Return the authorized transaction hash.
    pub fn hash(&self) -> [u8; 32] {
        self.hash
    }
    /// Compare the network-specific transaction digest with this authorization.
    pub fn authorizes(&self, tx: &impl SignableTransaction, passphrase: &str) -> Result<bool> {
        tx.digest(passphrase)
            .map(|hash| hash == self.hash)
            .map_err(|e| SIG_PAT_005.caused_by(e))
    }
}
#[async_trait]
impl PreAuthTransactionSigner for PreAuthorizedTransactionSigner {
    fn signer_key(&self) -> SignerKey {
        SignerKey::PreAuthTx(Uint256(self.hash))
    }
    async fn authorizes_transaction(
        &self,
        tx: &TransactionEnvelope,
        passphrase: &str,
    ) -> Result<bool> {
        self.authorizes(tx, passphrase)
    }
}

/// CAP-40 signed-payload key. The signature is over the raw payload.
#[derive(Clone)]
pub struct Ed25519SignedPayloadSigner {
    signer: Arc<dyn RawSigner>,
    account: AccountId,
    payload: BytesM<64>,
    targets: Targets,
}
targets!(Ed25519SignedPayloadSigner);
impl Ed25519SignedPayloadSigner {
    /// Bind a signer to a payload between one and 64 bytes long.
    pub fn from_payload(
        signer: impl RawSigner + 'static,
        payload: impl AsRef<[u8]>,
    ) -> Result<Self> {
        Self::build(Arc::new(signer), payload.as_ref())
    }
    fn build(signer: Arc<dyn RawSigner>, payload: &[u8]) -> Result<Self> {
        if !(1..=64).contains(&payload.len()) {
            return Err(SIG_SPL_001.data(serde_json::json!({"length":payload.len()})));
        }
        let account = signer
            .signing_account()
            .map_err(|e| SIG_SPL_002.caused_by(e))?;
        Ok(Self {
            signer,
            account,
            payload: payload.try_into().expect("payload length checked"),
            targets: Targets::default(),
        })
    }
    /// Use the hash of another transaction on the given network as the signed payload.
    pub fn for_transaction(
        signer: impl RawSigner + 'static,
        tx: &impl SignableTransaction,
        passphrase: &str,
    ) -> Result<Self> {
        tx.digest(passphrase)
            .map_err(|e| SIG_SPL_004.caused_by(e))
            .and_then(|digest| Self::from_payload(signer, digest))
    }
    /// Borrow the payload covered by this signer.
    pub fn payload(&self) -> &[u8] {
        self.payload.as_slice()
    }
    /// Borrow the public key paired with the payload.
    pub fn public_key(&self) -> &AccountId {
        &self.account
    }
    /// Sign the payload and append its decorated signature to a transaction copy.
    pub fn sign<T: SignableTransaction>(&self, tx: &T) -> Result<T> {
        let sig = self.signer.sign_bytes(&self.payload).map_err(|e| {
            if e.is(SIG_SPL_012) || e.is(SIG_SPL_006) {
                e
            } else {
                SIG_SPL_005.caused_by(e)
            }
        })?;
        let key_hint = SignatureHint(payload_hint(&public_key(&self.account), &self.payload));
        tx.signed_with(decorated(key_hint, sig))
            .map_err(|e| SIG_SPL_007.caused_by(e))
    }
    /// Return the envelope containing the signed payload in base64 XDR.
    pub fn sign_transaction_xdr(&self, tx: &impl SignableTransaction) -> Result<String> {
        self.sign(tx)?
            .envelope_xdr()
            .map_err(|e| SIG_SPL_008.caused_by(e))
    }
}
#[async_trait]
impl EnvelopeSigner for Ed25519SignedPayloadSigner {
    fn signer_key(&self) -> SignerKey {
        SignerKey::Ed25519SignedPayload(SignerKeyEd25519SignedPayload {
            ed25519: Uint256(public_key(&self.account)),
            payload: self.payload.clone(),
        })
    }
    async fn sign_transaction(
        &self,
        tx: &TransactionEnvelope,
        _passphrase: &str,
    ) -> Result<TransactionEnvelope> {
        self.sign(tx)
    }
}
/// Bridge an external provider which returns a string key and variable-length
/// bytes to the fixed-size [`RawSigner`] contract. Return `Ok(None)` when the
/// provider did not supply a signature. A signer can also implement the trait
/// directly to keep all data strongly typed.
#[derive(Clone)]
pub struct ExternalRawSigner {
    account: AccountId,
    sign: Arc<SignCallback>,
}
type SignCallback = dyn Fn(&[u8]) -> Result<Option<Vec<u8>>> + Send + Sync;

impl ExternalRawSigner {
    /// Parse the public key and wrap a callback whose signatures are checked for exact
    /// length.
    pub fn new(
        public_key: &str,
        sign: impl Fn(&[u8]) -> Result<Option<Vec<u8>>> + Send + Sync + 'static,
    ) -> Result<Self> {
        public_key
            .parse()
            .map_err(|e| SIG_SPL_003.caused_by(e))
            .map(|account| Self {
                account,
                sign: Arc::new(sign),
            })
    }
}
impl RawSigner for ExternalRawSigner {
    fn signing_account(&self) -> Result<AccountId> {
        Ok(self.account.clone())
    }
    fn sign_bytes(&self, bytes: &[u8]) -> Result<[u8; 64]> {
        let signature = (self.sign)(bytes)?.ok_or_else(|| SIG_SPL_012.failure())?;
        signature
            .as_slice()
            .try_into()
            .map_err(|_| SIG_SPL_006.data(serde_json::json!({"length":signature.len()})))
    }
}
