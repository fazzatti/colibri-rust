# stellar_colibri::webauth

[API reference](../README.md) · [Authenticate with SEP-10 or SEP-45](../../guides/webauth.md)

SEP-10 and SEP-45 authentication for applications and wallet backends. Wallet secrets stay behind signer interfaces. Credentials returned by an anchor are bearer tokens. Do not log them or use decoded JWT claims for authorization without independent verification by the issuer.

## Modules

| Module | Purpose |
| --- | --- |
| [`sep10`](webauth-sep10.md) | SEP-10 challenge, verification, sequential wallet signing and exchange. The challenge and signed state expose shared, immutable transactions. |
| [`sep45`](webauth-sep45.md) | SEP-45 contract-account authentication. Verification is local. An authorized challenge must pass an enforcing simulation and a write-set check before it can be exchanged. No transaction is submitted on chain. |

## On this page

**Struct** [`JsonResponse`](#struct-jsonresponse) · [`ServerIdentity`](#struct-serveridentity) · [`TokenContext`](#struct-tokencontext) · [`WebAuthClient`](#struct-webauthclient) · [`WebAuthOptions`](#struct-webauthoptions) · [`WebAuthToken`](#struct-webauthtoken) · [`WebAuthTransport`](#struct-webauthtransport)

**Enum** [`Protocol`](#enum-protocol) · [`SubmissionFormat`](#enum-submissionformat) · [`WebAuthCredentials`](#enum-webauthcredentials)

**Function** [`protocol_for_account`](#function-protocol_for_account)

**Import** [`CancellationToken`](#import-cancellationtoken)

## Re-exports

| Also available here | Definition |
| --- | --- |
| `AuthorizationEntries` | [`stellar_colibri::webauth::sep45::AuthorizationEntries`](webauth-sep45.md#type-alias-authorizationentries) |
| `ContractAuth` | [`stellar_colibri::webauth::sep45::ContractAuth`](webauth-sep45.md#struct-contractauth) |
| `ContractAuthContext` | [`stellar_colibri::webauth::sep45::ContractAuthContext`](webauth-sep45.md#struct-contractauthcontext) |
| `ContractAuthHandler` | [`stellar_colibri::webauth::sep45::ContractAuthHandler`](webauth-sep45.md#trait-contractauthhandler) |
| `decode_sep45_authorization_entries` | [`stellar_colibri::webauth::sep45::decode_sep45_authorization_entries`](webauth-sep45.md#function-decode_sep45_authorization_entries) |
| `encode_sep45_authorization_entries` | [`stellar_colibri::webauth::sep45::encode_sep45_authorization_entries`](webauth-sep45.md#function-encode_sep45_authorization_entries) |
| `has_sep10_client_domain_operation` | [`stellar_colibri::webauth::sep10::has_sep10_client_domain_operation`](webauth-sep10.md#function-has_sep10_client_domain_operation) |
| `has_sep45_client_domain_arguments` | [`stellar_colibri::webauth::sep45::has_sep45_client_domain_arguments`](webauth-sep45.md#function-has_sep45_client_domain_arguments) |
| `sep10_signer_key` | [`stellar_colibri::webauth::sep10::sep10_signer_key`](webauth-sep10.md#function-sep10_signer_key) |
| `Sep10Challenge` | [`stellar_colibri::webauth::sep10::Sep10Challenge`](webauth-sep10.md#struct-sep10challenge) |
| `Sep10Client` | [`stellar_colibri::webauth::sep10::Sep10Client`](webauth-sep10.md#struct-sep10client) |
| `Sep10Credentials` | [`stellar_colibri::webauth::sep10::Sep10Credentials`](webauth-sep10.md#struct-sep10credentials) |
| `Sep10Endpoint` | [`stellar_colibri::sep1::Sep10Endpoint`](sep1.md#struct-sep10endpoint) |
| `Sep10Request` | [`stellar_colibri::webauth::sep10::Sep10Request`](webauth-sep10.md#struct-sep10request) |
| `Sep10SignedChallenge` | [`stellar_colibri::webauth::sep10::Sep10SignedChallenge`](webauth-sep10.md#struct-sep10signedchallenge) |
| `Sep10Verification` | [`stellar_colibri::webauth::sep10::Sep10Verification`](webauth-sep10.md#struct-sep10verification) |
| `sep45_simulation_transaction` | [`stellar_colibri::webauth::sep45::sep45_simulation_transaction`](webauth-sep45.md#function-sep45_simulation_transaction) |
| `Sep45AuthorizedChallenge` | [`stellar_colibri::webauth::sep45::Sep45AuthorizedChallenge`](webauth-sep45.md#struct-sep45authorizedchallenge) |
| `Sep45Challenge` | [`stellar_colibri::webauth::sep45::Sep45Challenge`](webauth-sep45.md#struct-sep45challenge) |
| `Sep45Client` | [`stellar_colibri::webauth::sep45::Sep45Client`](webauth-sep45.md#struct-sep45client) |
| `Sep45Credentials` | [`stellar_colibri::webauth::sep45::Sep45Credentials`](webauth-sep45.md#struct-sep45credentials) |
| `Sep45Endpoint` | [`stellar_colibri::sep1::Sep45Endpoint`](sep1.md#struct-sep45endpoint) |
| `Sep45PreparedChallenge` | [`stellar_colibri::webauth::sep45::Sep45PreparedChallenge`](webauth-sep45.md#struct-sep45preparedchallenge) |
| `Sep45Request` | [`stellar_colibri::webauth::sep45::Sep45Request`](webauth-sep45.md#struct-sep45request) |
| `Sep45SimulationReceipt` | [`stellar_colibri::webauth::sep45::Sep45SimulationReceipt`](webauth-sep45.md#struct-sep45simulationreceipt) |
| `Sep45Verification` | [`stellar_colibri::webauth::sep45::Sep45Verification`](webauth-sep45.md#struct-sep45verification) |
| `sign_sep10_transaction` | [`stellar_colibri::webauth::sep10::sign_sep10_transaction`](webauth-sep10.md#function-sign_sep10_transaction) |
| `sign_sep45_client_domain_entry` | [`stellar_colibri::webauth::sep45::sign_sep45_client_domain_entry`](webauth-sep45.md#function-sign_sep45_client_domain_entry) |
| `simulate_sep45_challenge` | [`stellar_colibri::webauth::sep45::simulate_sep45_challenge`](webauth-sep45.md#function-simulate_sep45_challenge) |
| `validate_sep45_footprint` | [`stellar_colibri::webauth::sep45::validate_sep45_footprint`](webauth-sep45.md#function-validate_sep45_footprint) |
| `VerifiedSep10Challenge` | [`stellar_colibri::webauth::sep10::VerifiedSep10Challenge`](webauth-sep10.md#struct-verifiedsep10challenge) |
| `VerifiedSep45Challenge` | [`stellar_colibri::webauth::sep45::VerifiedSep45Challenge`](webauth-sep45.md#struct-verifiedsep45challenge) |
| `verify_sep10_challenge` | [`stellar_colibri::webauth::sep10::verify_sep10_challenge`](webauth-sep10.md#function-verify_sep10_challenge) |
| `verify_sep45_challenge` | [`stellar_colibri::webauth::sep45::verify_sep45_challenge`](webauth-sep45.md#function-verify_sep45_challenge) |
| `verify_sep45_server_signature` | [`stellar_colibri::webauth::sep45::verify_sep45_server_signature`](webauth-sep45.md#function-verify_sep45_server_signature) |
| `verify_sep45_submission` | [`stellar_colibri::webauth::sep45::verify_sep45_submission`](webauth-sep45.md#function-verify_sep45_submission) |
| `WebAuthConfig` | [`stellar_colibri::sep1::WebAuthDiscoveryConfig`](sep1.md#struct-webauthdiscoveryconfig) |

## Import CancellationToken

Clones share a cancellation signal. Cancel to tell an in-flight operation to stop. Imported from `tokio_util::sync::CancellationToken`. [Import](../../../stellar-colibri/src/webauth/options.rs#L5)

## Struct JsonResponse

Carries authentication data. Intentionally does not implement Debug.

`pub struct JsonResponse` · [Source](../../../stellar-colibri/src/webauth/transport.rs#L16)

| Public field | Behavior |
| --- | --- |
| [`status: u16`](../../../stellar-colibri/src/webauth/transport.rs#L18) | Original HTTP status code. |
| [`body: Value`](../../../stellar-colibri/src/webauth/transport.rs#L20) | Parsed service response. |

## Enum Protocol

Authentication protocol selected from the caller’s address.

`pub enum Protocol` · [Source](../../../stellar-colibri/src/webauth/mod.rs#L23)

| Variant and payload | Behavior |
| --- | --- |
| [`Sep10`](../../../stellar-colibri/src/webauth/mod.rs#L25) | Transaction challenge for a native or muxed account. |
| [`Sep45`](../../../stellar-colibri/src/webauth/mod.rs#L27) | Authorization-entry challenge for a contract account. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/webauth/mod.rs#L21) | Write the value through a Serde serializer. |

## Function protocol_for_account

Route a valid G or M address to SEP-10 and a valid C address to SEP-45.

`pub fn protocol_for_account(account: &str) -> Result<Protocol>` · [Source](../../../stellar-colibri/src/webauth/mod.rs#L52)

## Struct ServerIdentity

Immutable identity bound to a verified challenge, shared between protocols.

`pub struct ServerIdentity` · [Source](../../../stellar-colibri/src/webauth/options.rs#L63)

| Public field | Behavior |
| --- | --- |
| [`home_domain: String`](../../../stellar-colibri/src/webauth/options.rs#L65) | Domain whose authentication service is being accessed. |
| [`web_auth_domain: String`](../../../stellar-colibri/src/webauth/options.rs#L67) | Domain expected in the challenge’s WebAuth binding. |
| [`server_account: AccountId`](../../../stellar-colibri/src/webauth/options.rs#L69) | Signing account advertised by the home domain. |
| [`network_passphrase: String`](../../../stellar-colibri/src/webauth/options.rs#L71) | Exact network passphrase used to verify the server’s signature. |

## Enum SubmissionFormat

Wire encoding accepted by the authentication server for signed submissions.

`pub enum SubmissionFormat` · [Source](../../../stellar-colibri/src/webauth/transport.rs#L7)

[Default implementation](../../../stellar-colibri/src/webauth/transport.rs#L6) selects `SubmissionFormat::Json`.

| Variant and payload | Behavior |
| --- | --- |
| [`Json`](../../../stellar-colibri/src/webauth/transport.rs#L10) | Single-field JSON object. |
| [`Form`](../../../stellar-colibri/src/webauth/transport.rs#L12) | URL-encoded form body. |

## Struct TokenContext

Expected exchange identity used when checking a token from a trusted service.

`pub struct TokenContext` · [Source](../../../stellar-colibri/src/webauth/token.rs#L11)

| Public field | Behavior |
| --- | --- |
| [`protocol: Protocol`](../../../stellar-colibri/src/webauth/token.rs#L13) | Protocol used to obtain the token. |
| [`account: String`](../../../stellar-colibri/src/webauth/token.rs#L15) | Account address used in the challenge. |
| [`memo: Option<u64>`](../../../stellar-colibri/src/webauth/token.rs#L17) | Optional SEP-10 ID memo contributing to the expected subject. |
| [`home_domain: String`](../../../stellar-colibri/src/webauth/token.rs#L19) | Home domain authenticated against. |
| [`web_auth_domain: String`](../../../stellar-colibri/src/webauth/token.rs#L21) | Domain serving the challenge. |
| [`client_domain: Option<String>`](../../../stellar-colibri/src/webauth/token.rs#L23) | Optional client domain that must match the corresponding claim. |

## Struct WebAuthClient

WebAuth protocol router bound to one home domain and network.

`pub struct WebAuthClient` · [Source](../../../stellar-colibri/src/webauth/client.rs#L42)

| Method | Behavior |
| --- | --- |
| [`pub fn new(config: &WebAuthConfig, options: impl Into<WebAuthOptions>) -> Result<Self>`](../../../stellar-colibri/src/webauth/client.rs#L50) | Validate the configuration and construct only the advertised protocol clients. |
| [`pub fn from_toml(toml: &StellarToml, options: impl Into<WebAuthOptions>) -> Result<Self>`](../../../stellar-colibri/src/webauth/client.rs#L71) | Discover protocols and signing identity in an existing SEP-1 document. |
| [`pub async fn from_domain(domain: &str, options: impl Into<WebAuthOptions>) -> Result<Self>`](../../../stellar-colibri/src/webauth/client.rs#L78) | Fetch the home domain’s configuration, validate it and construct the client. |
| [`pub fn home_domain(&self) -> &str`](../../../stellar-colibri/src/webauth/client.rs#L84) | Home domain used for this authentication exchange. |
| [`pub fn network(&self) -> &NetworkConfig`](../../../stellar-colibri/src/webauth/client.rs#L88) | Selected network, including its signing passphrase. |
| [`pub fn supports(&self, protocol: Protocol) -> bool`](../../../stellar-colibri/src/webauth/client.rs#L92) | Whether the service has advertised and configured the selected protocol. |
| [`pub fn protocol_for(&self, account: &str) -> Result<Protocol>`](../../../stellar-colibri/src/webauth/client.rs#L100) | Classify a validated account address. Check `supports` separately for server availability. |
| [`pub fn sep10(&self) -> Result<&Sep10Client>`](../../../stellar-colibri/src/webauth/client.rs#L104) | Require the advertised account authentication client. |
| [`pub fn sep45(&self) -> Result<&Sep45Client>`](../../../stellar-colibri/src/webauth/client.rs#L110) | Require the advertised contract authentication client. |
| [`pub async fn authenticate<'a>(&self, account: &str, credentials: impl Into<WebAuthCredentials<'a>>, client_domain: Option<&str>) -> Result<WebAuthToken>`](../../../stellar-colibri/src/webauth/client.rs#L116) | Route by the account's validated address. Never fall back after failure. |

## Enum WebAuthCredentials

Credentials for automatic protocol selection by Stellar address. A memo and contract authorization handler cannot be supplied together.

`pub enum WebAuthCredentials<'a>` · [Source](../../../stellar-colibri/src/webauth/client.rs#L7)

| Variant and payload | Behavior |
| --- | --- |
| [`Account { credentials: Sep10Credentials<'a>, memo: Option<u64> }`](../../../stellar-colibri/src/webauth/client.rs#L9) | Native account credentials for a G or M address. `credentials` Envelope signer capabilities and optional client-domain signer. `memo` Optional ID memo for an unmuxed address. |
| [`Contract(Sep45Credentials<'a>)`](../../../stellar-colibri/src/webauth/client.rs#L16) | Contract authorization credentials for a C address. |

| Method | Behavior |
| --- | --- |
| [`pub fn with_memo(credentials: Sep10Credentials<'a>, memo: u64) -> Self`](../../../stellar-colibri/src/webauth/client.rs#L33) | Include a numeric ID memo on an account request. |

**Conversions and other implementations**

- [`impl<'a> From<Sep10Credentials<'a>> for WebAuthCredentials<'a>`](../../../stellar-colibri/src/webauth/client.rs#L18)
- [`impl<'a> From<Sep45Credentials<'a>> for WebAuthCredentials<'a>`](../../../stellar-colibri/src/webauth/client.rs#L26)

## Struct WebAuthOptions

Network, transport and exchange policies shared by the two WebAuth clients.

`pub struct WebAuthOptions` · [Source](../../../stellar-colibri/src/webauth/options.rs#L9)

| Public field | Behavior |
| --- | --- |
| [`network: NetworkConfig`](../../../stellar-colibri/src/webauth/options.rs#L11) | Signing identity and network endpoints. |
| [`http: HttpClient`](../../../stellar-colibri/src/webauth/options.rs#L13) | HTTP client for discovery, challenges and token requests. |
| [`rpc: Option<RpcClient>`](../../../stellar-colibri/src/webauth/options.rs#L15) | Optional injected service for SEP-45 ledger reads and simulation. |
| [`allow_http: Option<bool>`](../../../stellar-colibri/src/webauth/options.rs#L17) | Override the network’s plain HTTP policy for authentication services. |
| [`timeout: Duration`](../../../stellar-colibri/src/webauth/options.rs#L19) | Maximum duration for a service request, 30 seconds by default. |
| [`submission_format: SubmissionFormat`](../../../stellar-colibri/src/webauth/options.rs#L21) | Format of the signed challenge POST, JSON by default. |
| [`clock: Arc<dyn Fn() -> u64 + Send + Sync>`](../../../stellar-colibri/src/webauth/options.rs#L23) | Unix seconds. Supply a controlled clock when replaying a challenge. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(network: NetworkConfig) -> Result<Self>`](../../../stellar-colibri/src/webauth/options.rs#L27) | Configure a client with the default pooled HTTP transport. |
| [`pub fn with_http(network: NetworkConfig, http: HttpClient) -> Self`](../../../stellar-colibri/src/webauth/options.rs#L31) | Reuse an existing HTTP transport with explicit network configuration. |

**Conversions and other implementations**

- [`impl From<&Client> for WebAuthOptions`](../../../stellar-colibri/src/webauth/options.rs#L53)

## Struct WebAuthToken

A bearer token with read-only claims. Neither decoding nor checking the challenge context verifies the issuer's JWT signature. Servers must verify tokens separately. Debug never formats the token or its claims.

`pub struct WebAuthToken` · [Source](../../../stellar-colibri/src/webauth/token.rs#L29)

| Method | Behavior |
| --- | --- |
| [`pub fn decode(token: &str) -> Result<Self>`](../../../stellar-colibri/src/webauth/token.rs#L105) | Decode a bearer token for inspection only. This does not verify the JWT signature or bind an exchange. |
| [`pub fn authenticated(token: &str, binding: TokenContext) -> Result<Self>`](../../../stellar-colibri/src/webauth/token.rs#L113) | Validate token claims against a completed exchange from a trusted endpoint. |
| [`pub fn authenticated_at(token: &str, binding: TokenContext, now: u64) -> Result<Self>`](../../../stellar-colibri/src/webauth/token.rs#L118) | Check required claims and exchange context at a supplied Unix time. JWT signature verification remains separate. |
| [`pub fn token(&self) -> &str`](../../../stellar-colibri/src/webauth/token.rs#L125) | Borrow the raw bearer credential. Keep it out of logs and error messages. |
| [`pub fn claims(&self) -> &Value`](../../../stellar-colibri/src/webauth/token.rs#L129) | Inspect decoded claims without treating them as proof of issuer identity. |
| [`pub fn protocol(&self) -> Option<Protocol>`](../../../stellar-colibri/src/webauth/token.rs#L133) | Protocol bound during context validation, absent for decode-only tokens. |
| [`pub fn account(&self) -> Option<&str>`](../../../stellar-colibri/src/webauth/token.rs#L137) | Bound account address, separate from the subject claim. |
| [`pub fn home_domain(&self) -> Option<&str>`](../../../stellar-colibri/src/webauth/token.rs#L141) | Home domain from the validated exchange. |
| [`pub fn web_auth_domain(&self) -> Option<&str>`](../../../stellar-colibri/src/webauth/token.rs#L145) | WebAuth service domain from the validated exchange. |
| [`pub fn subject(&self) -> Option<&str>`](../../../stellar-colibri/src/webauth/token.rs#L149) | Read the token’s `sub` claim. |
| [`pub fn issuer(&self) -> Option<&str>`](../../../stellar-colibri/src/webauth/token.rs#L153) | Read the token’s `iss` claim. |
| [`pub fn jti(&self) -> Option<&str>`](../../../stellar-colibri/src/webauth/token.rs#L157) | Read the token’s `jti` identifier. |
| [`pub fn client_domain(&self) -> Option<&str>`](../../../stellar-colibri/src/webauth/token.rs#L161) | Read the token’s optional `client_domain` claim. |
| [`pub fn issued_at(&self) -> Option<OffsetDateTime>`](../../../stellar-colibri/src/webauth/token.rs#L165) | Parse the issuance time as a UTC instant. |
| [`pub fn expires_at(&self) -> Option<OffsetDateTime>`](../../../stellar-colibri/src/webauth/token.rs#L169) | Parse the expiration time as a UTC instant. |

## Struct WebAuthTransport

Bounded HTTP adapter for WebAuth challenge and token exchanges.

`pub struct WebAuthTransport` · [Source](../../../stellar-colibri/src/webauth/transport.rs#L25)

| Public field | Behavior |
| --- | --- |
| [`http: HttpClient`](../../../stellar-colibri/src/webauth/transport.rs#L27) | Shared service transport. |
| [`timeout: Duration`](../../../stellar-colibri/src/webauth/transport.rs#L29) | Time limit for each request. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(http: HttpClient) -> Self`](../../../stellar-colibri/src/webauth/transport.rs#L33) | Create a transport with a 30-second deadline. |
| [`pub async fn get(&self, endpoint: &Url, params: &[(&str, &str)], protocol: Protocol) -> Result<JsonResponse>`](../../../stellar-colibri/src/webauth/transport.rs#L41) | Request a challenge, replacing matching query fields and retaining unrelated parameters. |
| [`pub async fn post(&self, endpoint: &Url, field: &str, value: &str, format: SubmissionFormat, protocol: Protocol) -> Result<JsonResponse>`](../../../stellar-colibri/src/webauth/transport.rs#L62) | Submit an encoded challenge in the selected format. |
