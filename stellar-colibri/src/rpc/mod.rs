//! Stellar JSON-RPC transport. Callers can replace the HTTP layer or
//! implement [`RpcTransport`] to handle named operations directly.
use crate::{
    ErrorCode, NetworkConfig, Result, async_trait,
    http::{HeaderMap, HttpClient, Request, Url},
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

/// Malformed JSON-RPC envelope or unexpected typed response.
pub const PROTOCOL: ErrorCode = ErrorCode::new(
    "RPC_CLIENT_001",
    "INVALID_RESPONSE",
    "rpc",
    "stellar-colibri/rpc",
);
/// The server returned a JSON-RPC error object.
pub const SERVER: ErrorCode = ErrorCode::new(
    "RPC_CLIENT_002",
    "SERVER_ERROR",
    "rpc",
    "stellar-colibri/rpc",
);

/// Replaceable boundary for method calls, independent of HTTP and request IDs.
#[async_trait]
pub trait RpcTransport: Send + Sync {
    /// Unix seconds used when building envelopes and calculating confirmation deadlines.
    /// Defaults to the system clock. Override this for a controlled test ledger.
    fn unix_seconds(&self) -> u64 {
        crate::transaction::unix_seconds()
    }

    /// Return the method's result after handling the JSON-RPC envelope.
    async fn request(&self, method: &str, params: Value) -> Result<Value>;
}

/// Shared transport for typed Stellar RPC methods and arbitrary requests.
///
/// Prefer a typed method such as [Self::latest_ledger] for a standard request.
/// [Self::call] decodes a result with a caller-chosen type. An injected
/// [RpcTransport] returns only the method result. The JSON-RPC envelope
/// has already been handled at that boundary.
///
/// ```rust
/// use serde_json::{Value, json};
/// use stellar_colibri::{Result, async_trait, rpc::{RpcClient, RpcTransport}};
///
/// struct LocalTip;
///
/// #[async_trait]
/// impl RpcTransport for LocalTip {
///     async fn request(&self, method: &str, _: Value) -> Result<Value> {
///         assert_eq!(method, "getLatestLedger");
///         Ok(json!({"sequence": 37}))
///     }
/// }
///
/// #[tokio::main]
/// async fn main() -> Result<()> {
///     let client = RpcClient::with_transport(LocalTip);
///     assert_eq!(client.latest_ledger().await?.sequence, 37);
///     Ok(())
/// }
/// ```
#[derive(Clone)]
pub struct RpcClient(
    Arc<dyn RpcTransport>,
    pub(crate) Arc<tokio::sync::OnceCell<String>>,
);
impl RpcClient {
    /// Read this transport's transaction clock in whole Unix seconds.
    pub fn unix_seconds(&self) -> u64 {
        self.0.unix_seconds()
    }

    /// Validate the network RPC endpoint and construct the default HTTP transport.
    pub fn new(network: &NetworkConfig) -> Result<Self> {
        let url = network.require_rpc_url()?;
        HttpClient::new().map(|client| Self::with_transport(HttpRpc::new(url, client)))
    }
    /// Install an application transport with a fresh network cache.
    pub fn with_transport(transport: impl RpcTransport + 'static) -> Self {
        Self(Arc::new(transport), Arc::default())
    }
    /// Send a method not covered by the typed API.
    pub async fn request(&self, method: &str, params: Value) -> Result<Value> {
        self.0.request(method, params).await
    }
    /// Deserialize the method result into a caller-selected response type.
    pub async fn call<T: DeserializeOwned>(&self, method: &str, params: Value) -> Result<T> {
        self.request(method, params).await.and_then(decode)
    }
    /// Fetch the latest closed ledger known to this server.
    pub async fn latest_ledger(&self) -> Result<LatestLedger> {
        self.call("getLatestLedger", json!({})).await
    }
    /// Read the network identity and protocol version advertised by this server.
    pub async fn network(&self) -> Result<NetworkInfo> {
        self.call("getNetwork", json!({})).await
    }
    /// Ask the server about its health and ledger retention.
    pub async fn health(&self) -> Result<Health> {
        self.call("getHealth", json!({})).await
    }
}

/// Decode a method result while retaining the native deserialization error.
pub fn decode<T: DeserializeOwned>(data: Value) -> Result<T> {
    serde_json::from_value(data).map_err(|e| PROTOCOL.caused_by(e))
}

/// Node’s most recent ledger observation.
#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LatestLedger {
    /// Sequence of the observed ledger.
    pub sequence: u32,
    /// Ledger hash if supplied.
    pub id: Option<String>,
    /// Protocol active at this ledger if reported.
    pub protocol_version: Option<u32>,
    /// Ledger close time in the server’s string representation.
    pub close_time: Option<String>,
}
/// Network details reported by `getNetwork`.
#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkInfo {
    /// Passphrase used for signing on this network.
    pub passphrase: String,
    /// Protocol version reported by the RPC service.
    pub protocol_version: u32,
    /// Test funding service, when advertised.
    pub friendbot_url: Option<String>,
}
/// Health and history bounds reported by `getHealth`.
#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    /// Health status string supplied by the server.
    pub status: String,
    /// Highest ledger sequence available to this RPC.
    pub latest_ledger: Option<u32>,
    /// Lowest ledger sequence available to this RPC.
    pub oldest_ledger: Option<u32>,
    /// Number of ledgers retained by the service.
    pub ledger_retention_window: Option<u32>,
}

/// JSON-RPC over a bounded HTTP client, with correlated request IDs.
pub struct HttpRpc {
    url: Url,
    client: HttpClient,
    next_id: AtomicU64,
    /// Extra request headers such as a provider’s authentication header.
    pub headers: HeaderMap,
    /// End-to-end timeout on each method call.
    pub timeout: Duration,
    /// Maximum response body in bytes per method call.
    pub max_bytes: usize,
}
impl HttpRpc {
    /// Use a pre-validated endpoint, e.g. [`NetworkConfig::require_rpc_url`].
    pub fn new(url: Url, client: HttpClient) -> Self {
        Self {
            url,
            client,
            next_id: AtomicU64::new(1),
            headers: HeaderMap::new(),
            timeout: Duration::from_secs(30),
            max_bytes: crate::wire::MAX_XDR_BYTES,
        }
    }
}
#[async_trait]
impl RpcTransport for HttpRpc {
    async fn request(&self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut data = json!({"jsonrpc":"2.0","id":id,"method":method});
        if !params.is_null() {
            data["params"] = params;
        }
        let mut request = Request::post_json(self.url.clone(), &data);
        request.headers.extend(self.headers.clone());
        request.timeout = self.timeout;
        request.max_bytes = self.max_bytes;
        let response = self.client.send(request).await?.require_success()?.json()?;
        unpack(response, id)
    }
}

fn unpack(mut response: Value, id: u64) -> Result<Value> {
    if response["jsonrpc"] != "2.0" || response["id"] != id {
        return Err(PROTOCOL.error("Mismatched JSON-RPC version or id"));
    }
    match (response.get("error"), response.get("result")) {
        (Some(error), None) => Err(SERVER.data(error.clone())),
        (None, Some(_)) => Ok(response["result"].take()),
        _ => Err(PROTOCOL.error("Expected exactly one JSON-RPC result or error")),
    }
}
/// RPC servers encode some timestamp counters as quoted decimal strings.
/// Never round a timestamp through binary floating point.
pub(crate) fn timestamp<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<u64, D::Error> {
    use serde::Deserialize;
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Seconds {
        Raw(u64),
        Decimal(String),
    }
    match Seconds::deserialize(d)? {
        Seconds::Raw(n) => Ok(n),
        Seconds::Decimal(text) => text.parse().map_err(serde::de::Error::custom),
    }
}
mod archive;
pub use archive::with_archive_read_retries;
pub(crate) fn nullable_vec<'de, T: serde::Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Vec<T>, D::Error> {
    use serde::Deserialize;
    Option::<Vec<T>>::deserialize(d).map(Option::unwrap_or_default)
}
