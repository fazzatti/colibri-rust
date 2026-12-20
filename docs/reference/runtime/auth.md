# stellar_colibri::auth

[API reference](../README.md) · [Choose a signer and inspect authorization](../../guides/signing.md)

Authorization entries, signature inspection and classic threshold rules. Signature presence and readiness are structural checks. A contract account may interpret arbitrary ScVals and is the authority on its signing policy.

## On this page

**Struct** [`AuthEntryParams`](#struct-authentryparams) · [`AuthorizationInfo`](#struct-authorizationinfo) · [`Ed25519Signature`](#struct-ed25519signature) · [`InvocationParams`](#struct-invocationparams) · [`Readiness`](#struct-readiness) · [`SignatureRequirement`](#struct-signaturerequirement) · [`SignerInfo`](#struct-signerinfo)

**Enum** [`OperationThreshold`](#enum-operationthreshold)

**Function** [`address_credentials`](#function-address_credentials) · [`address_signer`](#function-address_signer) · [`address_signer_from_xdr`](#function-address_signer_from_xdr) · [`address_type`](#function-address_type) · [`address_type_from_xdr`](#function-address_type_from_xdr) · [`auth_entry_to_params`](#function-auth_entry_to_params) · [`authorization_hash`](#function-authorization_hash) · [`authorize_entry`](#function-authorize_entry) · [`check_readiness`](#function-check_readiness) · [`classic_threshold`](#function-classic_threshold) · [`ed25519_signature`](#function-ed25519_signature) · [`inspect`](#function-inspect) · [`is_delegated`](#function-is_delegated) · [`operation_has_delegated_authorization`](#function-operation_has_delegated_authorization) · [`params_to_auth_entries`](#function-params_to_auth_entries) · [`params_to_auth_entry`](#function-params_to_auth_entry) · [`parse_signatures`](#function-parse_signatures) · [`signature_present`](#function-signature_present) · [`signatures`](#function-signatures) · [`with_signature`](#function-with_signature)

## Function address_credentials

Borrow the root credentials for legacy, V2 or delegated entries. Source accounts return `None`.

`pub fn address_credentials(entry: &SorobanAuthorizationEntry) -> Option<&SorobanAddressCredentials>` · [Source](../../../stellar-colibri/src/auth/mod.rs#L23)

## Function address_signer

Require a top-level account or contract address suitable for signing.

`pub fn address_signer(entry: &SorobanAuthorizationEntry) -> Result<&ScAddress>` · [Source](../../../stellar-colibri/src/auth/mod.rs#L44)

## Function address_signer_from_xdr

Read the signer from a base64 authorization entry supplied by a wallet. Decoding failures retain the underlying XDR error in the source chain.

`pub fn address_signer_from_xdr(entry: &str) -> Result<ScAddress>` · [Source](../../../stellar-colibri/src/auth/mod.rs#L60)

## Function address_type

Extract the top-level address discriminant, rejecting source-account credentials.

`pub fn address_type(entry: &SorobanAuthorizationEntry) -> Result<ScAddressType>` · [Source](../../../stellar-colibri/src/auth/mod.rs#L36)

## Function address_type_from_xdr

Inspect an encoded authorization entry without interpreting a signature.

`pub fn address_type_from_xdr(entry: &str) -> Result<ScAddressType>` · [Source](../../../stellar-colibri/src/auth/mod.rs#L70)

## Function auth_entry_to_params

Project a legacy address entry into editable contract-call parameters.

`pub fn auth_entry_to_params(entry: &SorobanAuthorizationEntry) -> Result<AuthEntryParams>` · [Source](../../../stellar-colibri/src/auth/params.rs#L77)

## Struct AuthEntryParams

Legacy address credentials. V2 and delegated credentials must remain typed authorization entries to preserve their signature domain and topology.

`pub struct AuthEntryParams` · [Source](../../../stellar-colibri/src/auth/params.rs#L70)

| Public field | Behavior |
| --- | --- |
| [`credentials: SorobanAddressCredentials`](../../../stellar-colibri/src/auth/params.rs#L72) | Original address, nonce, expiration and signature. |
| [`root_invocation: InvocationParams`](../../../stellar-colibri/src/auth/params.rs#L74) | Call tree bound to the credentials. |

## Function authorization_hash

Exact digest for a custom signer. V2 and delegated signatures bind the top-level address to the nonce, expiry, invocation and network.

`pub fn authorization_hash(entry: &SorobanAuthorizationEntry, until: u32, passphrase: &str) -> Result<[u8; 32]>` · [Source](../../../stellar-colibri/src/auth/mod.rs#L93)

## Struct AuthorizationInfo

Borrowed invocation and the observable state of its authorization tree.

`pub struct AuthorizationInfo<'a>` · [Source](../../../stellar-colibri/src/auth/inspect.rs#L26)

| Public field | Behavior |
| --- | --- |
| [`credential_type: SorobanCredentialsType`](../../../stellar-colibri/src/auth/inspect.rs#L28) | Discriminant of the original credentials. |
| [`address: Option<&'a ScAddress>`](../../../stellar-colibri/src/auth/inspect.rs#L30) | Top-level signer, absent for source-account credentials. |
| [`nonce: Option<i64>`](../../../stellar-colibri/src/auth/inspect.rs#L32) | Replay protection value from the address credentials. |
| [`signature_expiration_ledger: Option<u32>`](../../../stellar-colibri/src/auth/inspect.rs#L34) | Last valid ledger specified in the address credentials. |
| [`signers: Vec<SignerInfo<'a>>`](../../../stellar-colibri/src/auth/inspect.rs#L36) | Root followed by delegates in depth-first order. |
| [`signed: bool`](../../../stellar-colibri/src/auth/inspect.rs#L38) | Whether there is at least one signer and every signer supplied a value. |
| [`invocation: &'a SorobanAuthorizedInvocation`](../../../stellar-colibri/src/auth/inspect.rs#L40) | Authorized invocation including all nested calls. |

## Function authorize_entry

Applies a custom signature to the root or every matching delegate, retaining signatures in unrelated nodes. The input is never modified.

`pub fn authorize_entry(entry: &SorobanAuthorizationEntry, until: u32, passphrase: &str, for_address: Option<&ScAddress>, sign: impl FnOnce([u8; 32]) -> Result<ScVal>) -> Result<SorobanAuthorizationEntry>` · [Source](../../../stellar-colibri/src/auth/mod.rs#L137)

## Function check_readiness

Check expirations and collect missing signatures without contacting a network.

`pub fn check_readiness(entry: &SorobanAuthorizationEntry, current_ledger: u32) -> Readiness` · [Source](../../../stellar-colibri/src/auth/inspect.rs#L131)

## Function classic_threshold

Classification follows the Colibri classic operation policy, including explicitly zeroed weights. Soroban operations have their own authorization.

`pub fn classic_threshold(operation: &Operation) -> Option<SignatureRequirement>` · [Source](../../../stellar-colibri/src/auth/requirements.rs#L40)

## Function ed25519_signature

Encode an Ed25519 signature using the canonical two-field Soroban record.

`pub fn ed25519_signature(account: &AccountId, signature: [u8; 64]) -> ScVal` · [Source](../../../stellar-colibri/src/auth/mod.rs#L126)

## Struct Ed25519Signature

Parsed fields of a standard Ed25519 contract signature record.

`pub struct Ed25519Signature` · [Source](../../../stellar-colibri/src/auth/inspect.rs#L5)

| Public field | Behavior |
| --- | --- |
| [`public_key: AccountId`](../../../stellar-colibri/src/auth/inspect.rs#L7) | Public key claimed by the record. |
| [`signature: [u8; 64]`](../../../stellar-colibri/src/auth/inspect.rs#L9) | Raw signature bytes. Parsing alone does not establish validity. |

## Function inspect

Inspect root and nested signers in depth-first order, without cloning the invocation.

`pub fn inspect(entry: &SorobanAuthorizationEntry) -> AuthorizationInfo<'_>` · [Source](../../../stellar-colibri/src/auth/inspect.rs#L109)

## Struct InvocationParams

Editable contract invocation tree. XDR arguments retain the distinction between symbols, strings, widths of integers, and custom records.

`pub struct InvocationParams` · [Source](../../../stellar-colibri/src/auth/params.rs#L6)

| Public field | Behavior |
| --- | --- |
| [`function: InvokeContractArgs`](../../../stellar-colibri/src/auth/params.rs#L8) | Invoked contract, original function symbol and ordered arguments. |
| [`sub_invocations: Vec<Self>`](../../../stellar-colibri/src/auth/params.rs#L10) | Nested calls authorized by the same entry, in their original order. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(contract: ScAddress, name: &str, args: Vec<ScVal>) -> Result<Self>`](../../../stellar-colibri/src/auth/params.rs#L14) | Construct a contract invocation with an initially empty list of subcalls. |
| [`pub fn with_child(self, child: Self) -> Self`](../../../stellar-colibri/src/auth/params.rs#L29) | Append a child without reordering earlier calls. |

**Conversions and other implementations**

- [`impl TryFrom<&SorobanAuthorizedInvocation> for InvocationParams`](../../../stellar-colibri/src/auth/params.rs#L34)
- [`impl TryFrom<InvocationParams> for SorobanAuthorizedInvocation`](../../../stellar-colibri/src/auth/params.rs#L51)

## Function is_delegated

Whether the entry explicitly carries a delegate tree.

`pub fn is_delegated(entry: &SorobanAuthorizationEntry) -> bool` · [Source](../../../stellar-colibri/src/auth/mod.rs#L84)

## Function operation_has_delegated_authorization

Whether any entry on this operation uses delegated credentials.

`pub fn operation_has_delegated_authorization(operation: &Operation) -> bool` · [Source](../../../stellar-colibri/src/auth/mod.rs#L80)

## Enum OperationThreshold

Account threshold category required by a classic operation.

`pub enum OperationThreshold` · [Source](../../../stellar-colibri/src/auth/requirements.rs#L5)

| Variant and payload | Behavior |
| --- | --- |
| [`Low = 1`](../../../stellar-colibri/src/auth/requirements.rs#L7) | Low threshold, also used for transaction-level authorization. |
| [`Medium = 2`](../../../stellar-colibri/src/auth/requirements.rs#L9) | Medium threshold, used by ordinary payments. |
| [`High = 3`](../../../stellar-colibri/src/auth/requirements.rs#L11) | High threshold, used by sensitive account changes. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &OperationThreshold) -> Ordering`](../../../stellar-colibri/src/auth/requirements.rs#L4) | Compare two values using their total ordering. |

## Function params_to_auth_entries

Convert a sequence of legacy authorization parameters in order, failing on the first invalid tree.

`pub fn params_to_auth_entries(entries: impl IntoIterator<Item = AuthEntryParams>) -> Result<Vec<SorobanAuthorizationEntry>>` · [Source](../../../stellar-colibri/src/auth/params.rs#L100)

## Function params_to_auth_entry

Construct an XDR address authorization from a legacy parameter tree.

`pub fn params_to_auth_entry(value: AuthEntryParams) -> Result<SorobanAuthorizationEntry>` · [Source](../../../stellar-colibri/src/auth/params.rs#L89)

## Function parse_signatures

Parse a vector of standard key and signature records. Custom layouts return `None`.

`pub fn parse_signatures(signature: &ScVal) -> Option<Vec<Ed25519Signature>>` · [Source](../../../stellar-colibri/src/auth/inspect.rs#L100)

## Struct Readiness

Structural check of signature presence and expiry, independent of signature verification.

`pub struct Readiness` · [Source](../../../stellar-colibri/src/auth/inspect.rs#L45)

| Public field | Behavior |
| --- | --- |
| [`ready: bool`](../../../stellar-colibri/src/auth/inspect.rs#L47) | Whether every required value is present and the credential has yet to expire. |
| [`expired: bool`](../../../stellar-colibri/src/auth/inspect.rs#L49) | Whether the supplied ledger is beyond the entry’s validity window. |
| [`unsigned_by: Vec<ScAddress>`](../../../stellar-colibri/src/auth/inspect.rs#L51) | Addresses of nodes with absent or empty signatures. |

## Function signature_present

Treat void and absent or empty vectors as unsigned.

`pub fn signature_present(value: &ScVal) -> bool` · [Source](../../../stellar-colibri/src/auth/inspect.rs#L74)

## Struct SignatureRequirement

Address and threshold a source must satisfy for an operation.

`pub struct SignatureRequirement` · [Source](../../../stellar-colibri/src/auth/requirements.rs#L16)

| Public field | Behavior |
| --- | --- |
| [`address: Option<AccountId>`](../../../stellar-colibri/src/auth/requirements.rs#L18) | None denotes the transaction source. |
| [`threshold: OperationThreshold`](../../../stellar-colibri/src/auth/requirements.rs#L21) | Required threshold category. The account’s ledger entry determines the actual weight. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_source(source: Option<&str>, threshold: OperationThreshold) -> Result<Self>`](../../../stellar-colibri/src/auth/requirements.rs#L25) | Resolve an optional G or M source and retain its threshold requirement. |

## Function signatures

Borrow raw signature values in depth-first order, including unsigned placeholders.

`pub fn signatures(entry: &SorobanAuthorizationEntry) -> Vec<&ScVal>` · [Source](../../../stellar-colibri/src/auth/inspect.rs#L70)

## Struct SignerInfo

View of one root or delegate in the credential tree.

`pub struct SignerInfo<'a>` · [Source](../../../stellar-colibri/src/auth/inspect.rs#L14)

| Public field | Behavior |
| --- | --- |
| [`address: &'a ScAddress`](../../../stellar-colibri/src/auth/inspect.rs#L16) | Address responsible for this node. |
| [`signed: bool`](../../../stellar-colibri/src/auth/inspect.rs#L18) | Whether a nonempty signature value is present. |
| [`signatures: Option<Vec<Ed25519Signature>>`](../../../stellar-colibri/src/auth/inspect.rs#L20) | Ed25519 records when the entire value has the standard layout. |
| [`raw_signature: &'a ScVal`](../../../stellar-colibri/src/auth/inspect.rs#L22) | Original signature value, including custom contract encodings. |

## Function with_signature

Attach the output of an offline signing round, including a custom account's payload.

`pub fn with_signature(entry: &SorobanAuthorizationEntry, until: u32, for_address: Option<&ScAddress>, signature: ScVal) -> Result<SorobanAuthorizationEntry>` · [Source](../../../stellar-colibri/src/auth/mod.rs#L153)
