# stellar_colibri::signer

[API reference](../README.md) · [Choose a signer and inspect authorization](../../guides/signing.md)

Independent signing capabilities for local keys and external providers. A message signer alone cannot authorize an envelope. Pre-authorizations match an exact transaction and never append a decorated signature.

## On this page

**Struct** [`DelegatedSigner`](#struct-delegatedsigner) · [`Ed25519SignedPayloadSigner`](#struct-ed25519signedpayloadsigner) · [`ExternalRawSigner`](#struct-externalrawsigner) · [`HashXSigner`](#struct-hashxsigner) · [`LocalSigner`](#struct-localsigner) · [`PreAuthorizedTransactionSigner`](#struct-preauthorizedtransactionsigner) · [`Signers`](#struct-signers)

**Trait** [`AuthEntrySigner`](#trait-authentrysigner) · [`EnvelopeSigner`](#trait-envelopesigner) · [`KeypairSigner`](#trait-keypairsigner) · [`MessageSigner`](#trait-messagesigner) · [`PreAuthTransactionSigner`](#trait-preauthtransactionsigner) · [`RawSigner`](#trait-rawsigner) · [`SignableTransaction`](#trait-signabletransaction) · [`Targeted`](#trait-targeted)

**Function** [`append_signature`](#function-append_signature) · [`hint`](#function-hint) · [`message_hash`](#function-message_hash) · [`signatures`](#function-signatures) · [`transaction_hash`](#function-transaction_hash) · [`verify_decorated`](#function-verify_decorated) · [`verify_message`](#function-verify_message) · [`verify_signature`](#function-verify_signature)

**Import** [`SigningKey`](#import-signingkey)

## Function append_signature

Append atomically. The original envelope is left intact even on overflow.

`pub fn append_signature(envelope: &TransactionEnvelope, signature: DecoratedSignature) -> Result<TransactionEnvelope>` · [Source](../../../stellar-colibri/src/signer/mod.rs#L208)

## Trait AuthEntrySigner

Capability for signing Soroban invocation credentials.

`pub trait AuthEntrySigner: Targeted` · [Source](../../../stellar-colibri/src/signer/mod.rs#L59)

| Method | Behavior |
| --- | --- |
| [`async fn sign_auth_entry(&self, entry: &SorobanAuthorizationEntry, valid_until: u32, passphrase: &str, for_address: Option<&ScAddress>) -> Result<SorobanAuthorizationEntry>`](../../../stellar-colibri/src/signer/mod.rs#L62) | Authorize an entry for a network and ledger expiry, optionally at a delegate address. |

**Available implementations**

- [`impl AuthEntrySigner for ChannelProxySigner`](../../../stellar-colibri/src/plugins/channel/tools.rs#L52)
- [`impl AuthEntrySigner for DelegatedSigner`](../../../stellar-colibri/src/signer/delegated.rs#L93)
- [`impl AuthEntrySigner for LocalSigner`](../../../stellar-colibri/src/signer/local.rs#L237)

## Struct DelegatedSigner

A node in a CAP-71 signing tree. Nodes may be represented entirely by delegates. Sibling order is canonical, independent of construction order.

`pub struct DelegatedSigner` · [Source](../../../stellar-colibri/src/signer/delegated.rs#L8)

| Method | Behavior |
| --- | --- |
| [`pub fn new(address: ScAddress) -> Self`](../../../stellar-colibri/src/signer/delegated.rs#L15) | Create a delegate node without a signer or children. |
| [`pub fn with_signer(self, signer: impl AuthEntrySigner + 'static) -> Self`](../../../stellar-colibri/src/signer/delegated.rs#L24) | Provide the capability responsible for signing at this address. |
| [`pub fn with_delegates(self, delegates: Vec<Self>) -> Result<Self>`](../../../stellar-colibri/src/signer/delegated.rs#L29) | Replace the children, sorting by address and rejecting duplicate siblings. |
| [`pub fn address(&self) -> &ScAddress`](../../../stellar-colibri/src/signer/delegated.rs#L41) | Address represented by this node. |
| [`pub fn nested_delegates(&self) -> &[Self]`](../../../stellar-colibri/src/signer/delegated.rs#L45) | Direct children in canonical address order. |
| [`pub fn prepare(&self, entry: &SorobanAuthorizationEntry, until: u32) -> Result<SorobanAuthorizationEntry>`](../../../stellar-colibri/src/signer/delegated.rs#L63) | Preserve an existing delegate tree or create a fresh unsigned tree with the requested expiry. |

**Conversions and other implementations**

- [`impl AuthEntrySigner for DelegatedSigner`](../../../stellar-colibri/src/signer/delegated.rs#L93)
- [`impl Targeted for DelegatedSigner`](../../../stellar-colibri/src/signer/delegated.rs#L87)

## Struct Ed25519SignedPayloadSigner

CAP-40 signed-payload key. The signature is over the raw payload.

`pub struct Ed25519SignedPayloadSigner` · [Source](../../../stellar-colibri/src/signer/alternative.rs#L219)

| Method | Behavior |
| --- | --- |
| [`pub fn add_target(&self, key: AccountId)`](../../../stellar-colibri/src/signer/alternative.rs#L225) | Allow this signer to act for another account. |
| [`pub fn remove_target(&self, key: &AccountId)`](../../../stellar-colibri/src/signer/alternative.rs#L225) | Stop selecting this signer for the given account. |
| [`pub fn targets(&self) -> Vec<ScAddress>`](../../../stellar-colibri/src/signer/alternative.rs#L225) | Snapshot the addresses currently assigned to this signer. |
| [`pub fn from_payload(signer: impl RawSigner + 'static, payload: impl AsRef<[u8]>) -> Result<Self>`](../../../stellar-colibri/src/signer/alternative.rs#L228) | Bind a signer to a payload between one and 64 bytes long. |
| [`pub fn for_transaction(signer: impl RawSigner + 'static, tx: &impl SignableTransaction, passphrase: &str) -> Result<Self>`](../../../stellar-colibri/src/signer/alternative.rs#L249) | Use the hash of another transaction on the given network as the signed payload. |
| [`pub fn payload(&self) -> &[u8] ⓘ`](../../../stellar-colibri/src/signer/alternative.rs#L259) | Borrow the payload covered by this signer. |
| [`pub fn public_key(&self) -> &AccountId`](../../../stellar-colibri/src/signer/alternative.rs#L263) | Borrow the public key paired with the payload. |
| [`pub fn sign<T: SignableTransaction>(&self, tx: &T) -> Result<T>`](../../../stellar-colibri/src/signer/alternative.rs#L267) | Sign the payload and append its decorated signature to a transaction copy. |
| [`pub fn sign_transaction_xdr(&self, tx: &impl SignableTransaction) -> Result<String>`](../../../stellar-colibri/src/signer/alternative.rs#L280) | Return the envelope containing the signed payload in base64 XDR. |

**Conversions and other implementations**

- [`impl EnvelopeSigner for Ed25519SignedPayloadSigner`](../../../stellar-colibri/src/signer/alternative.rs#L287)
- [`impl Targeted for Ed25519SignedPayloadSigner`](../../../stellar-colibri/src/signer/alternative.rs#L225)

## Trait EnvelopeSigner

A key provider may be remote and may request confirmation asynchronously.

`pub trait EnvelopeSigner: Targeted` · [Source](../../../stellar-colibri/src/signer/mod.rs#L27)

| Method | Behavior |
| --- | --- |
| [`fn signer_key(&self) -> SignerKey`](../../../stellar-colibri/src/signer/mod.rs#L29) | Public ledger key identifying the signer. |
| [`fn try_signer_key(&self) -> Result<SignerKey>`](../../../stellar-colibri/src/signer/mod.rs#L31) | Obtain the signer key when an external provider may fail to supply one. |
| [`async fn sign_transaction(&self, envelope: &TransactionEnvelope, passphrase: &str) -> Result<TransactionEnvelope>`](../../../stellar-colibri/src/signer/mod.rs#L35) | Return a copy of the transaction with the requested signature applied. |

**Available implementations**

- [`impl EnvelopeSigner for ChannelProxySigner`](../../../stellar-colibri/src/plugins/channel/tools.rs#L32)
- [`impl EnvelopeSigner for Ed25519SignedPayloadSigner`](../../../stellar-colibri/src/signer/alternative.rs#L287)
- [`impl EnvelopeSigner for HashXSigner`](../../../stellar-colibri/src/signer/alternative.rs#L139)
- [`impl EnvelopeSigner for LocalSigner`](../../../stellar-colibri/src/signer/local.rs#L224)

## Struct ExternalRawSigner

Bridge an external provider which returns a string key and variable-length bytes to the fixed-size `RawSigner` contract. Return `Ok(None)` when the provider did not supply a signature. A signer can also implement the trait directly to keep all data strongly typed.

`pub struct ExternalRawSigner` · [Source](../../../stellar-colibri/src/signer/alternative.rs#L307)

| Method | Behavior |
| --- | --- |
| [`pub fn new(public_key: &str, sign: impl Fn(&[u8]) -> Result<Option<Vec<u8>>> + Send + Sync + 'static) -> Result<Self>`](../../../stellar-colibri/src/signer/alternative.rs#L316) | Parse the public key and wrap a callback whose signatures are checked for exact length. |

**Conversions and other implementations**

- [`impl RawSigner for ExternalRawSigner`](../../../stellar-colibri/src/signer/alternative.rs#L329)

## Struct HashXSigner

Hash-X authorization reveals the preimage in the signed transaction.

`pub struct HashXSigner` · [Source](../../../stellar-colibri/src/signer/alternative.rs#L53)

| Method | Behavior |
| --- | --- |
| [`pub fn add_target(&self, key: AccountId)`](../../../stellar-colibri/src/signer/alternative.rs#L59) | Allow this signer to act for another account. |
| [`pub fn remove_target(&self, key: &AccountId)`](../../../stellar-colibri/src/signer/alternative.rs#L59) | Stop selecting this signer for the given account. |
| [`pub fn targets(&self) -> Vec<ScAddress>`](../../../stellar-colibri/src/signer/alternative.rs#L59) | Snapshot the addresses currently assigned to this signer. |
| [`pub fn from_preimage(preimage: impl AsRef<[u8]>) -> Result<Self>`](../../../stellar-colibri/src/signer/alternative.rs#L62) | Retain an arbitrary preimage of up to 64 bytes for Hash-X signing. |
| [`pub fn generate_random() -> Result<Self>`](../../../stellar-colibri/src/signer/alternative.rs#L77) | Generate a random 32-byte preimage from the operating system. |
| [`pub fn with_rng(rng: &mut (impl CryptoRng + RngCore)) -> Result<Self>`](../../../stellar-colibri/src/signer/alternative.rs#L81) | Generate the preimage with a caller-supplied cryptographic random source. |
| [`pub fn hide_preimage(self) -> Self`](../../../stellar-colibri/src/signer/alternative.rs#L90) | Disable the getter on this handle. The preimage is still visible in signed envelopes. |
| [`pub fn hash(&self) -> [u8; 32]`](../../../stellar-colibri/src/signer/alternative.rs#L95) | Return the 32-byte digest to install as an account signer. |
| [`pub fn preimage(&self) -> Result<Zeroizing<Vec<u8>>>`](../../../stellar-colibri/src/signer/alternative.rs#L99) | Copy the preimage into a zeroizing buffer if access is still allowed. |
| [`pub fn destroy(&self)`](../../../stellar-colibri/src/signer/alternative.rs#L113) | Drop the shared preimage, preventing future reads and signatures across clones. |
| [`pub fn sign<T: SignableTransaction>(&self, tx: &T) -> Result<T>`](../../../stellar-colibri/src/signer/alternative.rs#L117) | Append the preimage and the digest hint to a transaction copy. |
| [`pub fn sign_transaction_xdr(&self, tx: &impl SignableTransaction) -> Result<String>`](../../../stellar-colibri/src/signer/alternative.rs#L132) | Sign with Hash-X and return the resulting envelope in base64. |

**Conversions and other implementations**

- [`impl EnvelopeSigner for HashXSigner`](../../../stellar-colibri/src/signer/alternative.rs#L139)
- [`impl Targeted for HashXSigner`](../../../stellar-colibri/src/signer/alternative.rs#L59)

## Function hint

Derive the four-byte hint from the end of the account’s public key.

`pub fn hint(key: &AccountId) -> SignatureHint` · [Source](../../../stellar-colibri/src/signer/mod.rs#L156)

## Trait KeypairSigner

A raw signer also capable of signing envelopes and address authorizations.

`pub trait KeypairSigner: RawSigner + EnvelopeSigner + AuthEntrySigner` · [Source](../../../stellar-colibri/src/signer/mod.rs#L86)

**Available implementations**

- [`impl<T: RawSigner + EnvelopeSigner + AuthEntrySigner> KeypairSigner for T`](../../../stellar-colibri/src/signer/mod.rs#L87)

## Struct LocalSigner

Ed25519 signer. Clones share one lifetime, target list and visibility setting. Destroying a signer invalidates its clones. Public verification still works. Use a fresh throwaway key for local tests. Calling `Self::destroy` affects every handle sharing this signing key. A signed message can still be verified after destruction. Message signatures and transaction signatures use different inputs. Use `Self::sign_envelope` for a transaction.

`pub struct LocalSigner` · [Source](../../../stellar-colibri/src/signer/local.rs#L38)

| Method | Behavior |
| --- | --- |
| [`pub fn from_secret(secret: &str) -> Result<Self>`](../../../stellar-colibri/src/signer/local.rs#L49) | Decode an S seed into a local Ed25519 signer. |
| [`pub fn from_seed(seed: [u8; 32]) -> Self`](../../../stellar-colibri/src/signer/local.rs#L59) | Construct a signer from a 32-byte Ed25519 seed. |
| [`pub fn from_keypair(key: Arc<SigningKey>) -> Self`](../../../stellar-colibri/src/signer/local.rs#L63) | Share a signing key with an existing caller. The caller keeps its original handle. |
| [`pub fn generate_random() -> Self`](../../../stellar-colibri/src/signer/local.rs#L77) | Generate a fresh key pair from the operating system CSPRNG. |
| [`pub fn hide_secret(self) -> Self`](../../../stellar-colibri/src/signer/local.rs#L84) | Disable seed export through this signer and all handles sharing it. |
| [`pub fn public_key(&self) -> AccountId`](../../../stellar-colibri/src/signer/local.rs#L89) | Public account ID. Remains available after key destruction. |
| [`pub fn address(&self) -> ScAddress`](../../../stellar-colibri/src/signer/local.rs#L93) | The signer’s own public key as a Soroban account address. |
| [`pub fn signer_key(&self) -> SignerKey`](../../../stellar-colibri/src/signer/local.rs#L97) | Account signer key for native account operations. |
| [`pub fn secret_key(&self) -> Result<SecretSeed>`](../../../stellar-colibri/src/signer/local.rs#L109) | Returns a zeroizing seed whose Debug format is redacted. |
| [`pub fn destroy(&self)`](../../../stellar-colibri/src/signer/local.rs#L117) | Drop the shared private key and prevent new signing requests. In-flight requests can finish. |
| [`pub fn is_destroyed(&self) -> bool`](../../../stellar-colibri/src/signer/local.rs#L121) | Whether this handle and its clones have released the key. |
| [`pub fn add_target(&self, target: ScAddress)`](../../../stellar-colibri/src/signer/local.rs#L125) | Allow signer selection for an additional address. |
| [`pub fn targets(&self) -> Vec<ScAddress>`](../../../stellar-colibri/src/signer/local.rs#L129) | Snapshot of the addresses currently targeted by this signer. |
| [`pub fn remove_target(&self, target: &ScAddress) -> Result<()>`](../../../stellar-colibri/src/signer/local.rs#L133) | Stop targeting another address. The signer’s own address is permanent. |
| [`pub fn signs_for(&self, target: &ScAddress) -> bool`](../../../stellar-colibri/src/signer/local.rs#L141) | Whether the signer is configured to act for the given address. |
| [`pub fn sign(&self, data: impl AsRef<[u8]>) -> Result<[u8; 64]>`](../../../stellar-colibri/src/signer/local.rs#L146) | Raw Ed25519 signature over the supplied bytes. |
| [`pub fn verify_signature(&self, data: impl AsRef<[u8]>, signature: impl AsRef<[u8]>) -> bool`](../../../stellar-colibri/src/signer/local.rs#L150) | Check a raw Ed25519 signature against this signer’s public key. |
| [`pub fn sign_message(&self, message: impl AsRef<[u8]>) -> Result<[u8; 64]>`](../../../stellar-colibri/src/signer/local.rs#L154) | Sign the network-independent SEP-53 message digest. |
| [`pub fn verify_message(&self, message: impl AsRef<[u8]>, signature: impl AsRef<[u8]>) -> bool`](../../../stellar-colibri/src/signer/local.rs#L159) | Verify a SEP-53 message signature with the signer’s public key. |
| [`pub fn sign_envelope(&self, tx: &TransactionEnvelope, passphrase: &str) -> Result<TransactionEnvelope>`](../../../stellar-colibri/src/signer/local.rs#L164) | Sign the network-bound transaction hash and append a decorated signature to a copy. |
| [`pub fn sign_transaction_xdr(&self, tx: &TransactionEnvelope, passphrase: &str) -> Result<String>`](../../../stellar-colibri/src/signer/local.rs#L174) | Return the signed envelope in base64 XDR. |
| [`pub fn authorize_entry(&self, entry: &SorobanAuthorizationEntry, until: u32, passphrase: &str, for_address: Option<&ScAddress>) -> Result<SorobanAuthorizationEntry>`](../../../stellar-colibri/src/signer/local.rs#L184) | Add an Ed25519 authorization signature for the entry’s root or a specified delegate. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error>`](../../../stellar-colibri/src/signer/local.rs#L206) | Write the value through a Serde serializer. |

**Conversions and other implementations**

- [`impl AuthEntrySigner for LocalSigner`](../../../stellar-colibri/src/signer/local.rs#L237)
- [`impl EnvelopeSigner for LocalSigner`](../../../stellar-colibri/src/signer/local.rs#L224)
- [`impl From<LocalSigner> for NativeAccount`](../../../stellar-colibri/src/account.rs#L101)
- [`impl From<LocalSigner> for Signers`](../../../stellar-colibri/src/signer/mod.rs#L130)
- [`impl MessageSigner for LocalSigner`](../../../stellar-colibri/src/signer/local.rs#L249)
- [`impl RawSigner for LocalSigner`](../../../stellar-colibri/src/signer/local.rs#L215)
- [`impl Targeted for LocalSigner`](../../../stellar-colibri/src/signer/local.rs#L210)
- [`impl<T> KeypairSigner for T where T: RawSigner + EnvelopeSigner + AuthEntrySigner,`](../../../stellar-colibri/src/signer/mod.rs#L87)

## Function message_hash

Compute the network-independent SEP-53 digest of the exact message bytes.

`pub fn message_hash(message: &[u8]) -> [u8; 32]` · [Source](../../../stellar-colibri/src/signer/local.rs#L269)

## Trait MessageSigner

Capability for signing standalone SEP-53 messages.

`pub trait MessageSigner: Send + Sync` · [Source](../../../stellar-colibri/src/signer/mod.rs#L72)

| Method | Behavior |
| --- | --- |
| [`fn public_key(&self) -> AccountId`](../../../stellar-colibri/src/signer/mod.rs#L74) | Account used to verify the returned signature. |
| [`async fn sign_message(&self, message: &[u8]) -> Result<[u8; 64]>`](../../../stellar-colibri/src/signer/mod.rs#L76) | Sign the SEP-53 digest of the supplied message. |

**Available implementations**

- [`impl MessageSigner for LocalSigner`](../../../stellar-colibri/src/signer/local.rs#L249)

## Struct PreAuthorizedTransactionSigner

Pre-authorized transaction key. No signature bytes are emitted.

`pub struct PreAuthorizedTransactionSigner` · [Source](../../../stellar-colibri/src/signer/alternative.rs#L154)

| Method | Behavior |
| --- | --- |
| [`pub fn add_target(&self, key: AccountId)`](../../../stellar-colibri/src/signer/alternative.rs#L158) | Allow this signer to act for another account. |
| [`pub fn remove_target(&self, key: &AccountId)`](../../../stellar-colibri/src/signer/alternative.rs#L158) | Stop selecting this signer for the given account. |
| [`pub fn targets(&self) -> Vec<ScAddress>`](../../../stellar-colibri/src/signer/alternative.rs#L158) | Snapshot the addresses currently assigned to this signer. |
| [`pub fn from_hash(value: impl AsRef<[u8]>) -> Result<Self>`](../../../stellar-colibri/src/signer/alternative.rs#L161) | Create a preauthorized signer from an exact 32-byte transaction hash. |
| [`pub fn from_key(value: &str) -> Result<Self>`](../../../stellar-colibri/src/signer/alternative.rs#L174) | Decode a T-address signer key. |
| [`pub fn from_transaction(tx: &impl SignableTransaction, passphrase: &str) -> Result<Self>`](../../../stellar-colibri/src/signer/alternative.rs#L184) | Bind the signer to a specific transaction and network. |
| [`pub fn hash(&self) -> [u8; 32]`](../../../stellar-colibri/src/signer/alternative.rs#L193) | Return the authorized transaction hash. |
| [`pub fn authorizes(&self, tx: &impl SignableTransaction, passphrase: &str) -> Result<bool>`](../../../stellar-colibri/src/signer/alternative.rs#L197) | Compare the network-specific transaction digest with this authorization. |

**Conversions and other implementations**

- [`impl PreAuthTransactionSigner for PreAuthorizedTransactionSigner`](../../../stellar-colibri/src/signer/alternative.rs#L204)
- [`impl Targeted for PreAuthorizedTransactionSigner`](../../../stellar-colibri/src/signer/alternative.rs#L158)

## Trait PreAuthTransactionSigner

Capability for an account’s preauthorized transaction key.

`pub trait PreAuthTransactionSigner: Targeted` · [Source](../../../stellar-colibri/src/signer/mod.rs#L43)

| Method | Behavior |
| --- | --- |
| [`fn signer_key(&self) -> SignerKey`](../../../stellar-colibri/src/signer/mod.rs#L45) | Preauthorized signer key recorded on the account. |
| [`fn try_signer_key(&self) -> Result<SignerKey>`](../../../stellar-colibri/src/signer/mod.rs#L47) | Obtain the preauthorization key from a possibly fallible provider. |
| [`async fn authorizes_transaction(&self, envelope: &TransactionEnvelope, passphrase: &str) -> Result<bool>`](../../../stellar-colibri/src/signer/mod.rs#L51) | Check whether the existing authorization covers this network and transaction. |

**Available implementations**

- [`impl PreAuthTransactionSigner for PreAuthorizedTransactionSigner`](../../../stellar-colibri/src/signer/alternative.rs#L204)

## Trait RawSigner

Sign unmodified bytes. Used by signed-payload and external-device adapters.

`pub trait RawSigner: Send + Sync` · [Source](../../../stellar-colibri/src/signer/mod.rs#L79)

| Method | Behavior |
| --- | --- |
| [`fn signing_account(&self) -> Result<AccountId>`](../../../stellar-colibri/src/signer/mod.rs#L81) | Identify the account whose key signs the bytes. |
| [`fn sign_bytes(&self, bytes: &[u8]) -> Result<[u8; 64]>`](../../../stellar-colibri/src/signer/mod.rs#L83) | Produce exactly 64 bytes of Ed25519 signature over the supplied input. |

**Available implementations**

- [`impl RawSigner for ChannelProxySigner`](../../../stellar-colibri/src/plugins/channel/tools.rs#L23)
- [`impl RawSigner for ExternalRawSigner`](../../../stellar-colibri/src/signer/alternative.rs#L329)
- [`impl RawSigner for LocalSigner`](../../../stellar-colibri/src/signer/local.rs#L215)

## Trait SignableTransaction

Transaction adapters can control hashing and collection of signatures. An implementation must bind the supplied network passphrase in its digest.

`pub trait SignableTransaction: Sized` · [Source](../../../stellar-colibri/src/signer/alternative.rs#L8)

| Method | Behavior |
| --- | --- |
| [`fn digest(&self, passphrase: &str) -> Result<[u8; 32]>`](../../../stellar-colibri/src/signer/alternative.rs#L10) | Compute the network-specific transaction digest. |
| [`fn signed_with(&self, signature: DecoratedSignature) -> Result<Self>`](../../../stellar-colibri/src/signer/alternative.rs#L12) | Return a copy with one more decorated signature. |
| [`fn envelope_xdr(&self) -> Result<String>`](../../../stellar-colibri/src/signer/alternative.rs#L14) | Serialize this signed or unsigned envelope as base64 XDR. |

**Available implementations**

- [`impl SignableTransaction for TransactionEnvelope`](../../../stellar-colibri/src/signer/alternative.rs#L16)

## Function signatures

Borrow the outer signature list for any supported envelope version.

`pub fn signatures(envelope: &TransactionEnvelope) -> &[DecoratedSignature]` · [Source](../../../stellar-colibri/src/signer/mod.rs#L200)

## Struct Signers

The set of signing roles requested for a workflow.

`pub struct Signers` · [Source](../../../stellar-colibri/src/signer/mod.rs#L91)

[Default implementation](../../../stellar-colibri/src/signer/mod.rs#L90).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`envelopes: Vec<Arc<dyn EnvelopeSigner>>`](../../../stellar-colibri/src/signer/mod.rs#L93) | `Vec::new()` | Signers that add decorated signatures to envelopes. |
| [`preauthorized: Vec<Arc<dyn PreAuthTransactionSigner>>`](../../../stellar-colibri/src/signer/mod.rs#L95) | `Vec::new()` | Keys that authorize a specific transaction without adding a signature. |
| [`auth: Vec<Arc<dyn AuthEntrySigner>>`](../../../stellar-colibri/src/signer/mod.rs#L97) | `Vec::new()` | Signers available to satisfy Soroban address credentials. |

| Method | Behavior |
| --- | --- |
| [`pub fn with_keypair(self, signer: impl KeypairSigner + 'static) -> Self`](../../../stellar-colibri/src/signer/mod.rs#L102) | Register the same signer for both envelopes and authorization entries. |
| [`pub fn with_envelope(self, signer: impl EnvelopeSigner + 'static) -> Self`](../../../stellar-colibri/src/signer/mod.rs#L110) | Register a signer exclusively for envelope signatures. |
| [`pub fn with_auth(self, signer: impl AuthEntrySigner + 'static) -> Self`](../../../stellar-colibri/src/signer/mod.rs#L116) | Register a signer exclusively for Soroban address authorizations. |
| [`pub fn with_preauthorization(self, signer: impl PreAuthTransactionSigner + 'static) -> Self`](../../../stellar-colibri/src/signer/mod.rs#L122) | Add a preauthorized transaction capability. |

**Conversions and other implementations**

- [`impl From<LocalSigner> for Signers`](../../../stellar-colibri/src/signer/mod.rs#L130)

## Import SigningKey

Local Ed25519 signing material. Treat copies and exports as secrets. Imported from `ed25519_dalek::SigningKey`. [Import](../../../stellar-colibri/src/signer/mod.rs#L13)

## Trait Targeted

Declare the addresses a signing capability is willing to serve.

`pub trait Targeted: Send + Sync` · [Source](../../../stellar-colibri/src/signer/mod.rs#L17)

| Method | Behavior |
| --- | --- |
| [`fn signs_for(&self, target: &ScAddress) -> bool`](../../../stellar-colibri/src/signer/mod.rs#L19) | Whether to select this capability for the target address. |
| [`fn try_signs_for(&self, target: &ScAddress) -> Result<bool>`](../../../stellar-colibri/src/signer/mod.rs#L21) | Override when discovering accounts can fail, for example on a hardware device. |

**Available implementations**

- [`impl Targeted for ChannelProxySigner`](../../../stellar-colibri/src/plugins/channel/tools.rs#L18)
- [`impl Targeted for DelegatedSigner`](../../../stellar-colibri/src/signer/delegated.rs#L87)
- [`impl Targeted for Ed25519SignedPayloadSigner`](../../../stellar-colibri/src/signer/alternative.rs#L225)
- [`impl Targeted for HashXSigner`](../../../stellar-colibri/src/signer/alternative.rs#L59)
- [`impl Targeted for LocalSigner`](../../../stellar-colibri/src/signer/local.rs#L210)
- [`impl Targeted for PreAuthorizedTransactionSigner`](../../../stellar-colibri/src/signer/alternative.rs#L158)

## Function transaction_hash

A signature covers the envelope without its outer signatures. For a fee bump it also binds the signed inner transaction.

`pub fn transaction_hash(envelope: &TransactionEnvelope, passphrase: &str) -> Result<[u8; 32]>` · [Source](../../../stellar-colibri/src/signer/mod.rs#L168)

## Function verify_decorated

Verify a single appended signature against the claimed key and payload. Hash-X and signed-payload keys use their own signing rules.

`pub fn verify_decorated(key: &SignerKey, digest: &[u8; 32], signature: &DecoratedSignature) -> bool` · [Source](../../../stellar-colibri/src/signer/mod.rs#L235)

## Function verify_message

Verify a SEP-53 signature against a public account ID.

`pub fn verify_message(account: &AccountId, message: &[u8], signature: &[u8]) -> bool` · [Source](../../../stellar-colibri/src/signer/local.rs#L277)

## Function verify_signature

Verify a raw Ed25519 signature with the public account alone.

`pub fn verify_signature(account: &AccountId, data: &[u8], signature: &[u8]) -> bool` · [Source](../../../stellar-colibri/src/signer/local.rs#L259)
