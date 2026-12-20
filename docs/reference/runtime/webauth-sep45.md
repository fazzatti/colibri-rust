# stellar_colibri::webauth::sep45

[API reference](../README.md) · [Authenticate with SEP-10 or SEP-45](../../guides/webauth.md)

SEP-45 contract-account authentication. Verification is local. An authorized challenge must pass an enforcing simulation and a write-set check before it can be exchanged. No transaction is submitted on chain.

## On this page

**Type alias** [`AuthorizationEntries`](#type-alias-authorizationentries)

**Struct** [`ContractAuth`](#struct-contractauth) · [`ContractAuthContext`](#struct-contractauthcontext) · [`Sep45AuthorizedChallenge`](#struct-sep45authorizedchallenge) · [`Sep45Challenge`](#struct-sep45challenge) · [`Sep45Client`](#struct-sep45client) · [`Sep45Credentials`](#struct-sep45credentials) · [`Sep45PreparedChallenge`](#struct-sep45preparedchallenge) · [`Sep45Request`](#struct-sep45request) · [`Sep45SimulationReceipt`](#struct-sep45simulationreceipt) · [`Sep45Verification`](#struct-sep45verification) · [`VerifiedSep45Challenge`](#struct-verifiedsep45challenge)

**Trait** [`ContractAuthHandler`](#trait-contractauthhandler)

**Function** [`decode_sep45_authorization_entries`](#function-decode_sep45_authorization_entries) · [`encode_sep45_authorization_entries`](#function-encode_sep45_authorization_entries) · [`has_sep45_client_domain_arguments`](#function-has_sep45_client_domain_arguments) · [`sep45_simulation_transaction`](#function-sep45_simulation_transaction) · [`sign_sep45_client_domain_entry`](#function-sign_sep45_client_domain_entry) · [`simulate_sep45_challenge`](#function-simulate_sep45_challenge) · [`validate_sep45_footprint`](#function-validate_sep45_footprint) · [`verify_sep45_challenge`](#function-verify_sep45_challenge) · [`verify_sep45_server_signature`](#function-verify_sep45_server_signature) · [`verify_sep45_submission`](#function-verify_sep45_submission)

## Type alias AuthorizationEntries

Bounded XDR vector submitted as one encoded challenge.

`pub type AuthorizationEntries = VecM<SorobanAuthorizationEntry>;` · [Source](../../../stellar-colibri/src/webauth/sep45/mod.rs#L25)

## Struct ContractAuth

A wallet can replace the entire client entry. Enforcing simulation checks the result against the deployed account's policy before exchange.

`pub struct ContractAuth<'a>(/* private fields */);` · [Source](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L40)

| Method | Behavior |
| --- | --- |
| [`pub fn custom<F, Fut>(handler: F) -> Self where F: Fn(SorobanAuthorizationEntry, ContractAuthContext) -> Fut + Send + Sync + 'a, Fut: Future<Output = Result<SorobanAuthorizationEntry>> + Send + 'a`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L44) | Construct a contract wallet adapter from an async function consuming the entire entry. |
| [`pub fn from_handler(handler: impl ContractAuthHandler + 'a) -> Self`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L52) | Use an application implementation of the authorization callback. |
| [`pub fn from_signer(signer: &'a dyn AuthEntrySigner) -> Self`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L56) | Adapt an existing Soroban authorization signer. |
| [`pub fn ed25519(signer: &'a LocalSigner) -> Self`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L69) | Use a local Ed25519 signer for a contract that accepts its signature layout. |
| [`pub fn none() -> Self`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L73) | Only for contracts whose authorization policy accepts an empty signature. |
| [`pub async fn authorize(&self, entry: SorobanAuthorizationEntry, context: ContractAuthContext) -> Result<SorobanAuthorizationEntry>`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L77) | Invoke the wallet handler directly with an entry and signing context. |

## Struct ContractAuthContext

Auth entries can carry arbitrary contract-defined signature payloads.

`pub struct ContractAuthContext` · [Source](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L6)

| Public field | Behavior |
| --- | --- |
| [`valid_until_ledger_seq: u32`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L8) | Last authorization ledger requested from the contract wallet. |
| [`network_passphrase: String`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L10) | Network passphrase for this challenge. |

## Trait ContractAuthHandler

Application callback for contract-specific challenge authorization.

`pub trait ContractAuthHandler: Send + Sync` · [Source](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L14)

| Method | Behavior |
| --- | --- |
| [`async fn authorize(&self, entry: SorobanAuthorizationEntry, context: ContractAuthContext) -> Result<SorobanAuthorizationEntry>`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L17) | Return the authorized entry, preserving the challenge’s invocation and network binding. |

**Available implementations**

- [`impl<F, Fut> ContractAuthHandler for F where F: Fn(SorobanAuthorizationEntry, ContractAuthContext) -> Fut + Send + Sync, Fut: Future<Output = Result<SorobanAuthorizationEntry>> + Send,`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L24)

## Function decode_sep45_authorization_entries

Decode a single bounded vector of authorization entries from base64 XDR.

`pub fn decode_sep45_authorization_entries(raw: &str) -> Result<AuthorizationEntries>` · [Source](../../../stellar-colibri/src/webauth/sep45/verify.rs#L9)

## Function encode_sep45_authorization_entries

A single base64-encoded XDR variable-length array, including its count.

`pub fn encode_sep45_authorization_entries(entries: &AuthorizationEntries) -> Result<String>` · [Source](../../../stellar-colibri/src/webauth/sep45/verify.rs#L5)

## Function has_sep45_client_domain_arguments

Detect client-domain arguments before resolving the domain’s key.

`pub fn has_sep45_client_domain_arguments(raw: &str) -> Result<bool>` · [Source](../../../stellar-colibri/src/webauth/sep45/verify.rs#L34)

## Function sep45_simulation_transaction

Build the zero-sequence simulation envelope. It is never signed or broadcast.

`pub fn sep45_simulation_transaction(contract: ContractId, argument: ScVal, entries: AuthorizationEntries) -> TransactionEnvelope` · [Source](../../../stellar-colibri/src/webauth/sep45/simulation.rs#L74)

## Struct Sep45AuthorizedChallenge

Challenge returned by the wallet, before enforcing simulation.

`pub struct Sep45AuthorizedChallenge` · [Source](../../../stellar-colibri/src/webauth/sep45/mod.rs#L126)

| Method | Behavior |
| --- | --- |
| [`pub fn original(&self) -> &Sep45Challenge`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L134) | Original verified server challenge. |
| [`pub fn verified(&self) -> &VerifiedSep45Challenge`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L138) | Expected identity and invocation from the server challenge. |
| [`pub fn entries(&self) -> &AuthorizationEntries`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L142) | Borrow the collected server, wallet and optional client-domain authorizations. |
| [`pub fn to_xdr(&self) -> &str`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L146) | Borrow the authorized entries as base64 XDR. |
| [`pub fn valid_until_ledger_seq(&self) -> u32`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L150) | Last client ledger selected from the requested lifetime and server bound. |

## Struct Sep45Challenge

Original encoded challenge and immutable verified interpretation.

`pub struct Sep45Challenge` · [Source](../../../stellar-colibri/src/webauth/sep45/mod.rs#L89)

| Method | Behavior |
| --- | --- |
| [`pub fn verified(&self) -> &VerifiedSep45Challenge`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L96) | Borrow the verified arguments and role assignments. |
| [`pub fn entries(&self) -> &AuthorizationEntries`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L100) | Borrow the complete original set of server-provided entries. |
| [`pub fn to_xdr(&self) -> &str`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L104) | Borrow the original authorization entries as base64 XDR. |
| [`pub fn account(&self) -> &ContractId`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L108) | Borrow the contract account requesting authentication. |
| [`pub fn client_domain(&self) -> Option<&str>`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L112) | Borrow the client domain when present. |
| [`pub fn client_domain_account(&self) -> Option<&AccountId>`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L116) | Borrow the account expected to authorize the client domain. |
| [`pub fn server_expiration_ledger(&self) -> u32`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L120) | Read the server’s ledger expiration bound. |

## Struct Sep45Client

Contract WebAuth client with an RPC transport for enforcing simulation.

`pub struct Sep45Client` · [Source](../../../stellar-colibri/src/webauth/sep45/mod.rs#L181)

| Method | Behavior |
| --- | --- |
| [`pub async fn authorize_challenge(&self, challenge: &Sep45Challenge, credentials: &Sep45Credentials<'_>) -> Result<Sep45AuthorizedChallenge>`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L189) | Recheck the server and ledger, obtain the wallet’s authorized entry and sign any required domain entry. |
| [`pub fn new(config: &WebAuthConfig, options: impl Into<WebAuthOptions>) -> Result<Self>`](../../../stellar-colibri/src/webauth/sep45/client.rs#L15) | Bind the client to a WebAuth contract, server and RPC service. |
| [`pub fn endpoint(&self) -> &str`](../../../stellar-colibri/src/webauth/sep45/client.rs#L30) | Authentication endpoint used for the challenge and submission. |
| [`pub fn server(&self) -> &ServerIdentity`](../../../stellar-colibri/src/webauth/sep45/client.rs#L34) | Expected serving identity and signing passphrase. |
| [`pub fn web_auth_contract_id(&self) -> &ContractId`](../../../stellar-colibri/src/webauth/sep45/client.rs#L38) | Contract whose `web_auth_verify` invocation is permitted. |
| [`pub async fn get_challenge(&self, request: &Sep45Request) -> Result<Sep45Challenge>`](../../../stellar-colibri/src/webauth/sep45/client.rs#L50) | Request and validate authorization entries against the server and latest ledger. |
| [`pub async fn prepare_challenge(&self, challenge: &Sep45AuthorizedChallenge) -> Result<Sep45PreparedChallenge>`](../../../stellar-colibri/src/webauth/sep45/client.rs#L72) | Run enforcing simulation and check the ledger footprint before submission. |
| [`pub async fn submit_challenge(&self, challenge: &Sep45PreparedChallenge) -> Result<WebAuthToken>`](../../../stellar-colibri/src/webauth/sep45/client.rs#L85) | Submit the prepared authorization entries to the bound service for a token. |
| [`pub async fn authenticate(&self, request: &Sep45Request, credentials: &Sep45Credentials<'_>) -> Result<WebAuthToken>`](../../../stellar-colibri/src/webauth/sep45/client.rs#L102) | Request, authorize, simulate and submit a SEP-45 challenge. |

## Struct Sep45Credentials

Contract wallet, optional domain identity and authorization lifetime.

`pub struct Sep45Credentials<'a>` · [Source](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L87)

| Public field | Behavior |
| --- | --- |
| [`authorize: ContractAuth<'a>`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L89) | Capability that fills the client contract’s signature value. |
| [`client_domain_signer: Option<&'a dyn AuthEntrySigner>`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L91) | Signer for the optional client-domain entry. |
| [`authorization_validity_ledgers: u32`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L93) | Requested lifetime in ledgers, capped by the server’s expiration. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(authorize: ContractAuth<'a>) -> Self`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L97) | Configure a wallet with a default lifetime of six ledgers. |
| [`pub fn with_domain_signer<'b>(self, signer: &'b dyn AuthEntrySigner) -> Sep45Credentials<'b> where 'a: 'b`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L106) | Add the capability advertised by the client domain. |
| [`pub fn with_validity(self, ledgers: u32) -> Self`](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L116) | Request a positive ledger lifetime for the authorization entries. |

**Conversions and other implementations**

- [`impl<'a> From<Sep45Credentials<'a>> for WebAuthCredentials<'a>`](../../../stellar-colibri/src/webauth/client.rs#L26)

## Struct Sep45PreparedChallenge

Authorized challenge with a successful enforcing simulation and checked footprint.

`pub struct Sep45PreparedChallenge` · [Source](../../../stellar-colibri/src/webauth/sep45/mod.rs#L156)

| Method | Behavior |
| --- | --- |
| [`pub fn authorized(&self) -> &Sep45AuthorizedChallenge`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L162) | Borrow the challenge used for simulation. |
| [`pub fn entries(&self) -> &AuthorizationEntries`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L166) | Inspect the entries prepared for submission. |
| [`pub fn to_xdr(&self) -> &str`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L170) | Borrow the base64 XDR submitted to the server. |
| [`pub fn receipt(&self) -> &Sep45SimulationReceipt`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L174) | Borrow the simulation evidence, including observed read and write keys. |

## Struct Sep45Request

Contract account and optional domain identifying the authentication request.

`pub struct Sep45Request` · [Source](../../../stellar-colibri/src/webauth/sep45/mod.rs#L29)

| Public field | Behavior |
| --- | --- |
| [`account: ContractId`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L31) | Contract address to authenticate. |
| [`client_domain: Option<String>`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L33) | Client domain to include in the challenge. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(account: ContractId) -> Self`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L37) | Request a contract challenge with no client domain. |

## Struct Sep45SimulationReceipt

Evidence from simulating a signed challenge without submitting the simulated transaction.

`pub struct Sep45SimulationReceipt` · [Source](../../../stellar-colibri/src/webauth/sep45/simulation.rs#L11)

| Public field | Behavior |
| --- | --- |
| [`latest_ledger: u32`](../../../stellar-colibri/src/webauth/sep45/simulation.rs#L13) | Ledger reported by RPC for this simulation. |
| [`transaction_xdr: String`](../../../stellar-colibri/src/webauth/sep45/simulation.rs#L15) | Encoded simulation-only transaction. |
| [`read_only_footprint: Vec<String>`](../../../stellar-colibri/src/webauth/sep45/simulation.rs#L17) | Keys read by the verification call. |
| [`read_write_footprint: Vec<String>`](../../../stellar-colibri/src/webauth/sep45/simulation.rs#L20) | Keys writable by the verification call after checking the permitted nonce footprint. |

## Struct Sep45Verification

Expected identity, invocation target and freshness for challenge validation.

`pub struct Sep45Verification` · [Source](../../../stellar-colibri/src/webauth/sep45/mod.rs#L46)

| Public field | Behavior |
| --- | --- |
| [`server: ServerIdentity`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L48) | Known server public key, domains and network. |
| [`web_auth_contract_id: ContractId`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L50) | Expected contract implementing WebAuth verification. |
| [`request: Sep45Request`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L52) | Original request to compare against invocation arguments. |
| [`client_domain_account: Option<AccountId>`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L54) | Signing account obtained from the client domain. |
| [`latest_ledger: u32`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L56) | Ledger sequence for the expiration check. |

## Function sign_sep45_client_domain_entry

Check the selected signer against the discovered domain key and authorize its entry. The subsequent enforcing simulation validates the returned authorization.

`pub async fn sign_sep45_client_domain_entry(entry: &SorobanAuthorizationEntry, signer: &dyn AuthEntrySigner, expected: &AccountId, until: u32, passphrase: &str) -> Result<SorobanAuthorizationEntry>` · [Source](../../../stellar-colibri/src/webauth/sep45/authorize.rs#L137)

## Function simulate_sep45_challenge

Check validity, run in enforcement mode and reject unexpected writes or restoration footprints.

`pub async fn simulate_sep45_challenge(challenge: &Sep45AuthorizedChallenge, rpc: &RpcClient) -> Result<Sep45SimulationReceipt>` · [Source](../../../stellar-colibri/src/webauth/sep45/simulation.rs#L131)

## Function validate_sep45_footprint

Only role nonces and restoration of the web-auth instance can be written.

`pub fn validate_sep45_footprint(writes: &[LedgerKey], allowed_nonce_addresses: &[ScAddress], web_auth_contract_id: &ContractId) -> Result<()>` · [Source](../../../stellar-colibri/src/webauth/sep45/simulation.rs#L40)

## Struct VerifiedSep45Challenge

Verified invocation, arguments and role locations within a server challenge.

`pub struct VerifiedSep45Challenge` · [Source](../../../stellar-colibri/src/webauth/sep45/mod.rs#L60)

| Public field | Behavior |
| --- | --- |
| [`account: ContractId`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L62) | Client contract requesting authentication. |
| [`server: ServerIdentity`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L64) | Server identity bound by the verified challenge. |
| [`web_auth_contract_id: ContractId`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L66) | Address of the expected WebAuth verification contract. |
| [`invocation_argument: ScVal`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L68) | Original Soroban argument to preserve when simulating the challenge. |
| [`arguments: BTreeMap<String, String>`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L70) | Decoded invocation arguments. |
| [`extension_arguments: BTreeMap<String, String>`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L72) | Additional arguments outside the standard required fields. |
| [`client_entry_index: usize`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L74) | Position of the client’s authorization entry. |
| [`server_entry_index: usize`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L76) | Position of the signed server entry. |
| [`client_domain_entry_index: Option<usize>`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L78) | Position of the optional domain entry. |
| [`client_domain: Option<String>`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L80) | Verified client domain. |
| [`client_domain_account: Option<AccountId>`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L82) | Expected signer for the optional domain entry. |
| [`server_expiration_ledger: u32`](../../../stellar-colibri/src/webauth/sep45/mod.rs#L84) | Expiration ledger in the server’s credentials. |

## Function verify_sep45_challenge

Verify the encoded server challenge against independently supplied identity and request data.

`pub fn verify_sep45_challenge(raw: &str, input: &Sep45Verification) -> Result<Sep45Challenge>` · [Source](../../../stellar-colibri/src/webauth/sep45/verify.rs#L295)

## Function verify_sep45_server_signature

Verify only the server signature and return its signed expiration. Wallets should call [verify_sep45_challenge] to validate all roles and arguments.

`pub fn verify_sep45_server_signature(entry: &SorobanAuthorizationEntry, key: &AccountId, network_passphrase: &str) -> Result<u32>` · [Source](../../../stellar-colibri/src/webauth/sep45/verify.rs#L140)

## Function verify_sep45_submission

Parse a returned client authorization for an anchor. This verifies all arguments and the server signature. The anchor still has to enforce the account's policy with [simulate_sep45_challenge] and consume its nonce atomically before issuing a token.

`pub fn verify_sep45_submission(raw: &str, input: &Sep45Verification) -> Result<Sep45AuthorizedChallenge>` · [Source](../../../stellar-colibri/src/webauth/sep45/verify.rs#L303)
