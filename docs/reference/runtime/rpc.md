# stellar_colibri::rpc

[API reference](../README.md) · [Use RPC directly or inject a transport](../../guides/transport.md)

Stellar JSON-RPC transport. Callers can replace the HTTP layer or implement `RpcTransport` to handle named operations directly.

## On this page

**Struct** [`Health`](#struct-health) · [`HttpRpc`](#struct-httprpc) · [`LatestLedger`](#struct-latestledger) · [`NetworkInfo`](#struct-networkinfo) · [`RpcClient`](#struct-rpcclient)

**Trait** [`RpcTransport`](#trait-rpctransport)

**Function** [`decode`](#function-decode) · [`with_archive_read_retries`](#function-with_archive_read_retries)

**Constant** [`PROTOCOL`](#constant-protocol) · [`SERVER`](#constant-server)

## Function decode

Decode a method result while retaining the native deserialization error.

`pub fn decode<T: DeserializeOwned>(data: Value) -> Result<T>` · [Source](../../../stellar-colibri/src/rpc/mod.rs#L116)

## Struct Health

Health and history bounds reported by `getHealth`.

`pub struct Health` · [Source](../../../stellar-colibri/src/rpc/mod.rs#L147)

| Public field | Behavior |
| --- | --- |
| [`status: String`](../../../stellar-colibri/src/rpc/mod.rs#L149) | Health status string supplied by the server. |
| [`latest_ledger: Option<u32>`](../../../stellar-colibri/src/rpc/mod.rs#L151) | Highest ledger sequence available to this RPC. |
| [`oldest_ledger: Option<u32>`](../../../stellar-colibri/src/rpc/mod.rs#L153) | Lowest ledger sequence available to this RPC. |
| [`ledger_retention_window: Option<u32>`](../../../stellar-colibri/src/rpc/mod.rs#L155) | Number of ledgers retained by the service. |

## Struct HttpRpc

JSON-RPC over a bounded HTTP client, with correlated request IDs.

`pub struct HttpRpc` · [Source](../../../stellar-colibri/src/rpc/mod.rs#L159)

| Public field | Behavior |
| --- | --- |
| [`headers: HeaderMap`](../../../stellar-colibri/src/rpc/mod.rs#L164) | Extra request headers such as a provider’s authentication header. |
| [`timeout: Duration`](../../../stellar-colibri/src/rpc/mod.rs#L166) | End-to-end timeout on each method call. |
| [`max_bytes: usize`](../../../stellar-colibri/src/rpc/mod.rs#L168) | Maximum response body in bytes per method call. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(url: Url, client: HttpClient) -> Self`](../../../stellar-colibri/src/rpc/mod.rs#L172) | Use a pre-validated endpoint, e.g. `NetworkConfig::require_rpc_url`. |

**Conversions and other implementations**

- [`impl RpcTransport for HttpRpc`](../../../stellar-colibri/src/rpc/mod.rs#L184)

## Struct LatestLedger

Node’s most recent ledger observation.

`pub struct LatestLedger` · [Source](../../../stellar-colibri/src/rpc/mod.rs#L123)

| Public field | Behavior |
| --- | --- |
| [`sequence: u32`](../../../stellar-colibri/src/rpc/mod.rs#L125) | Sequence of the observed ledger. |
| [`id: Option<String>`](../../../stellar-colibri/src/rpc/mod.rs#L127) | Ledger hash if supplied. |
| [`protocol_version: Option<u32>`](../../../stellar-colibri/src/rpc/mod.rs#L129) | Protocol active at this ledger if reported. |
| [`close_time: Option<String>`](../../../stellar-colibri/src/rpc/mod.rs#L131) | Ledger close time in the server’s string representation. |

## Struct NetworkInfo

Network details reported by `getNetwork`.

`pub struct NetworkInfo` · [Source](../../../stellar-colibri/src/rpc/mod.rs#L136)

| Public field | Behavior |
| --- | --- |
| [`passphrase: String`](../../../stellar-colibri/src/rpc/mod.rs#L138) | Passphrase used for signing on this network. |
| [`protocol_version: u32`](../../../stellar-colibri/src/rpc/mod.rs#L140) | Protocol version reported by the RPC service. |
| [`friendbot_url: Option<String>`](../../../stellar-colibri/src/rpc/mod.rs#L142) | Test funding service, when advertised. |

## Constant PROTOCOL

Malformed JSON-RPC envelope or unexpected typed response.

`pub const PROTOCOL: ErrorCode;` · [Source](../../../stellar-colibri/src/rpc/mod.rs#L18)

## Struct RpcClient

Shared transport for typed Stellar RPC methods and arbitrary requests. Prefer a typed method such as `Self::latest_ledger` for a standard request. `Self::call` decodes a result with a caller-chosen type. An injected [RpcTransport] returns only the method result. The JSON-RPC envelope has already been handled at that boundary.

`pub struct RpcClient(/* private fields */);` · [Source](../../../stellar-colibri/src/rpc/mod.rs#L74)

| Method | Behavior |
| --- | --- |
| [`pub async fn get_transaction(&self, hash: &str) -> Result<TransactionStatus>`](../../../stellar-colibri/src/processes/send.rs#L125) | Look up a hash exactly once. This never resubmits a transaction. |
| [`pub async fn simulate(&self, tx: &TransactionEnvelope, options: SimulationOptions) -> Result<Simulation>`](../../../stellar-colibri/src/processes/simulate.rs#L211) | Simulate a single candidate with explicit authorization and resource settings. |
| [`pub fn unix_seconds(&self) -> u64`](../../../stellar-colibri/src/rpc/mod.rs#L80) | Read this transport's transaction clock in whole Unix seconds. |
| [`pub fn new(network: &NetworkConfig) -> Result<Self>`](../../../stellar-colibri/src/rpc/mod.rs#L85) | Validate the network RPC endpoint and construct the default HTTP transport. |
| [`pub fn with_transport(transport: impl RpcTransport + 'static) -> Self`](../../../stellar-colibri/src/rpc/mod.rs#L90) | Install an application transport with a fresh network cache. |
| [`pub async fn request(&self, method: &str, params: Value) -> Result<Value>`](../../../stellar-colibri/src/rpc/mod.rs#L94) | Send a method not covered by the typed API. |
| [`pub async fn call<T: DeserializeOwned>(&self, method: &str, params: Value) -> Result<T>`](../../../stellar-colibri/src/rpc/mod.rs#L98) | Deserialize the method result into a caller-selected response type. |
| [`pub async fn latest_ledger(&self) -> Result<LatestLedger>`](../../../stellar-colibri/src/rpc/mod.rs#L102) | Fetch the latest closed ledger known to this server. |
| [`pub async fn network(&self) -> Result<NetworkInfo>`](../../../stellar-colibri/src/rpc/mod.rs#L106) | Read the network identity and protocol version advertised by this server. |
| [`pub async fn health(&self) -> Result<Health>`](../../../stellar-colibri/src/rpc/mod.rs#L110) | Ask the server about its health and ledger retention. |

**Conversions and other implementations**

- [`impl From<RpcClient> for StreamConfig`](../../../stellar-colibri/src/streamer/config.rs#L67)

## Trait RpcTransport

Replaceable boundary for method calls, independent of HTTP and request IDs.

`pub trait RpcTransport: Send + Sync` · [Source](../../../stellar-colibri/src/rpc/mod.rs#L34)

| Method | Behavior |
| --- | --- |
| [`fn unix_seconds(&self) -> u64`](../../../stellar-colibri/src/rpc/mod.rs#L37) | Unix seconds used when building envelopes and calculating confirmation deadlines. Defaults to the system clock. Override this for a controlled test ledger. |
| [`async fn request(&self, method: &str, params: Value) -> Result<Value>`](../../../stellar-colibri/src/rpc/mod.rs#L42) | Return the method's result after handling the JSON-RPC envelope. |

**Available implementations**

- [`impl RpcTransport for HttpRpc`](../../../stellar-colibri/src/rpc/mod.rs#L184)

## Constant SERVER

The server returned a JSON-RPC error object.

`pub const SERVER: ErrorCode;` · [Source](../../../stellar-colibri/src/rpc/mod.rs#L25)

## Function with_archive_read_retries

Return a client that retries only `getLedgers` and `getEvents` on HTTP 429, 502, 503 and 504 after one and two seconds. It never retries application callbacks, decoding failures, or transaction submission.

`pub fn with_archive_read_retries(client: RpcClient) -> RpcClient` · [Source](../../../stellar-colibri/src/rpc/archive.rs#L8)
