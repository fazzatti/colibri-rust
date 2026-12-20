# stellar_colibri::webauth::sep10

[API reference](../README.md) · [Authenticate with SEP-10 or SEP-45](../../guides/webauth.md)

SEP-10 challenge, verification, sequential wallet signing and exchange. The challenge and signed state expose shared, immutable transactions.

## On this page

**Struct** [`Sep10Challenge`](#struct-sep10challenge) · [`Sep10Client`](#struct-sep10client) · [`Sep10Credentials`](#struct-sep10credentials) · [`Sep10Request`](#struct-sep10request) · [`Sep10SignedChallenge`](#struct-sep10signedchallenge) · [`Sep10Verification`](#struct-sep10verification) · [`VerifiedSep10Challenge`](#struct-verifiedsep10challenge)

**Function** [`has_sep10_client_domain_operation`](#function-has_sep10_client_domain_operation) · [`sep10_signer_key`](#function-sep10_signer_key) · [`sign_sep10_transaction`](#function-sign_sep10_transaction) · [`verify_sep10_challenge`](#function-verify_sep10_challenge)

## Function has_sep10_client_domain_operation

Check whether a decoded challenge includes an operation for the client domain.

`pub fn has_sep10_client_domain_operation(raw: &str) -> Result<bool>` · [Source](../../../stellar-colibri/src/webauth/sep10/verify.rs#L18)

## Function sep10_signer_key

Require an Ed25519 account key from the selected wallet.

`pub fn sep10_signer_key(signer: &dyn EnvelopeSigner) -> Result<AccountId>` · [Source](../../../stellar-colibri/src/webauth/sep10/signing.rs#L11)

## Struct Sep10Challenge

Verified server transaction retained unchanged for one or more wallet prompts.

`pub struct Sep10Challenge` · [Source](../../../stellar-colibri/src/webauth/sep10/mod.rs#L76)

| Method | Behavior |
| --- | --- |
| [`pub fn verified(&self) -> &VerifiedSep10Challenge`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L83) | Borrow the verified challenge context. |
| [`pub fn transaction(&self) -> &TransactionEnvelope`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L87) | Borrow the original transaction with the server signature. |
| [`pub fn to_xdr(&self) -> &str`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L91) | Borrow the server-provided base64 challenge. |
| [`pub fn account(&self) -> &MuxedAccount`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L95) | Borrow the authenticated account including any muxed ID. |
| [`pub fn memo(&self) -> Option<u64>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L99) | Return the verified request memo. |
| [`pub fn client_domain(&self) -> Option<&str>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L103) | Borrow the verified client domain if present. |
| [`pub fn client_domain_account(&self) -> Option<&AccountId>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L107) | Borrow the expected client-domain signer. |
| [`pub fn time_bounds(&self) -> &TimeBounds`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L111) | Inspect the validity window before a wallet interaction. |
| [`pub fn network_passphrase(&self) -> &str`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L115) | Network passphrase under which the challenge signature was verified. |

## Struct Sep10Client

Account WebAuth client bound to a service, network and home domain.

`pub struct Sep10Client` · [Source](../../../stellar-colibri/src/webauth/sep10/mod.rs#L191)

| Method | Behavior |
| --- | --- |
| [`pub fn new(config: &WebAuthConfig, options: impl Into<WebAuthOptions>) -> Result<Self>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L196) | Validate the advertised account service and construct the client. |
| [`pub fn endpoint(&self) -> &str`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L205) | URL used for both challenge and token requests. |
| [`pub fn server(&self) -> &ServerIdentity`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L209) | Expected signing identity and network for this client. |
| [`pub async fn get_challenge(&self, request: &Sep10Request) -> Result<Sep10Challenge>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L214) | Request a challenge, discover any client-domain key and validate the server transaction. |
| [`pub async fn submit_challenge(&self, challenge: &Sep10SignedChallenge) -> Result<WebAuthToken>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L250) | Recheck identity and time bounds, then send the signed challenge to the authentication service. |
| [`pub async fn authenticate(&self, request: &Sep10Request, credentials: &Sep10Credentials<'_>) -> Result<WebAuthToken>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L265) | Request, verify, sign and submit a SEP-10 challenge without sending a transaction to Stellar. |
| [`pub async fn sign_challenge(&self, challenge: &Sep10Challenge, credentials: &Sep10Credentials<'_>) -> Result<Sep10SignedChallenge>`](../../../stellar-colibri/src/webauth/sep10/signing.rs#L106) | Prompt account signers and the optional client-domain signer in order, rechecking validity between prompts. |

## Struct Sep10Credentials

Wallets and cancellation policy for a SEP-10 exchange.

`pub struct Sep10Credentials<'a>` · [Source](../../../stellar-colibri/src/webauth/sep10/mod.rs#L147)

| Public field | Behavior |
| --- | --- |
| [`signers: Vec<&'a dyn EnvelopeSigner>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L149) | Account signers in prompt order. |
| [`client_domain_signer: Option<&'a dyn EnvelopeSigner>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L151) | Independent signer for the optional client-domain operation. |
| [`signal: CancellationToken`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L153) | Cancellation signal checked around prompts and submission. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(signer: &'a dyn EnvelopeSigner) -> Self`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L157) | Start with one account signer and a fresh cancellation token. |
| [`pub fn with_signer(self, signer: &'a dyn EnvelopeSigner) -> Self`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L166) | Append another account signing capability for multisignature authentication. |
| [`pub fn with_domain_signer<'b>(self, signer: &'b dyn EnvelopeSigner) -> Sep10Credentials<'b> where 'a: 'b`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L172) | Configure the signer for the requested client domain. |

**Conversions and other implementations**

- [`impl<'a> From<Sep10Credentials<'a>> for WebAuthCredentials<'a>`](../../../stellar-colibri/src/webauth/client.rs#L18)

## Struct Sep10Request

Parameters bound to an account authentication challenge.

`pub struct Sep10Request` · [Source](../../../stellar-colibri/src/webauth/sep10/mod.rs#L19)

| Public field | Behavior |
| --- | --- |
| [`account: MuxedAccount`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L21) | G or M account to authenticate. |
| [`memo: Option<u64>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L23) | Optional ID memo, permitted only for G addresses. |
| [`client_domain: Option<String>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L25) | Client domain requesting a separate signature. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(account: impl Into<MuxedAccount>) -> Self`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L29) | Request a challenge without a memo or client domain. |

## Struct Sep10SignedChallenge

Verified challenge with the account and any client-domain signatures appended.

`pub struct Sep10SignedChallenge` · [Source](../../../stellar-colibri/src/webauth/sep10/mod.rs#L121)

| Method | Behavior |
| --- | --- |
| [`pub fn verified(&self) -> &VerifiedSep10Challenge`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L128) | Borrow the context bound to the original challenge. |
| [`pub fn original(&self) -> &Sep10Challenge`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L132) | Borrow the original server-signed challenge. |
| [`pub fn transaction(&self) -> &TransactionEnvelope`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L136) | Borrow the complete signed transaction for inspection. |
| [`pub fn to_xdr(&self) -> &str`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L140) | Borrow the signed base64 challenge to submit to the authentication endpoint. |

## Struct Sep10Verification

Independent facts required to validate an encoded SEP-10 challenge.

`pub struct Sep10Verification` · [Source](../../../stellar-colibri/src/webauth/sep10/mod.rs#L48)

| Public field | Behavior |
| --- | --- |
| [`server: ServerIdentity`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L50) | Expected server, domains and signing network. |
| [`request: Sep10Request`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L52) | Original request including any memo and client domain. |
| [`client_domain_account: Option<AccountId>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L54) | Public key discovered for the requested client domain. |
| [`now: u64`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L56) | Verification time expressed in Unix seconds. |

## Function sign_sep10_transaction

Ask a signer to append its signature and check the returned transaction and signatures.

`pub async fn sign_sep10_transaction(tx: &TransactionEnvelope, passphrase: &str, signer: &dyn EnvelopeSigner) -> Result<TransactionEnvelope>` · [Source](../../../stellar-colibri/src/webauth/sep10/signing.rs#L68)

## Struct VerifiedSep10Challenge

Successful verification binds these fields to a server-signed transaction.

`pub struct VerifiedSep10Challenge` · [Source](../../../stellar-colibri/src/webauth/sep10/mod.rs#L60)

| Public field | Behavior |
| --- | --- |
| [`server: ServerIdentity`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L62) | Server identity that signed this challenge. |
| [`account: MuxedAccount`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L64) | Account confirmed by the challenge operations. |
| [`memo: Option<u64>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L66) | Verified ID memo, if present. |
| [`client_domain: Option<String>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L68) | Verified client domain, if requested. |
| [`client_domain_account: Option<AccountId>`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L70) | Account responsible for the client-domain signature. |
| [`time_bounds: TimeBounds`](../../../stellar-colibri/src/webauth/sep10/mod.rs#L72) | Validity interval carried by the challenge. |

## Function verify_sep10_challenge

Verify a challenge without making any network calls.

`pub fn verify_sep10_challenge(raw: &str, input: &Sep10Verification) -> Result<Sep10Challenge>` · [Source](../../../stellar-colibri/src/webauth/sep10/verify.rs#L185)
