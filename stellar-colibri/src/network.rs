//! Network identity and endpoints. The passphrase determines the signature domain.
use crate::{ColibriError, Result, error::codes::*, hash};
use serde::{Deserialize, Serialize};
use serde_json::json;
use url::Url;

/// Network passphrase for the public Stellar Testnet.
pub const TESTNET: &str = "Test SDF Network ; September 2015";
/// Network passphrase for the public Stellar Futurenet.
pub const FUTURENET: &str = "Test SDF Future Network ; October 2022";
/// Network passphrase for the production Stellar network.
pub const MAINNET: &str = "Public Global Stellar Network ; September 2015";

/// Network preset. The exact passphrase determines the signing domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkType {
    /// Shared network for testing with disposable balances.
    Testnet,
    /// Preview network for upcoming protocol changes.
    Futurenet,
    /// Production network with real assets.
    Mainnet,
    /// Explicit network identity, including standalone Quickstart.
    Custom,
}

/// Endpoint overrides for named networks or a fresh custom configuration.
#[derive(Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Endpoints {
    /// RPC service for recent ledger reads, simulation and submission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rpc_url: Option<String>,
    /// Optional archive RPC service for historical reads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive_rpc_url: Option<String>,
    /// Optional Horizon REST endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horizon_url: Option<String>,
    /// Optional test-account funding service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub friendbot_url: Option<String>,
    /// Explicit permission for plaintext HTTP endpoints. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_http: Option<bool>,
}

/// A write-once identity with independently optional service endpoints.
///
/// The passphrase identifies the signature domain. An RPC URL chooses a provider.
/// Changing only the provider keeps the same network ID. Check that a custom endpoint
/// actually serves that network before signing. An HTTP URL requires an explicit
/// opt-in and is useful for a trusted local test server.
///
/// ```rust
/// use stellar_colibri::{NetworkConfig, network::Endpoints};
///
/// let original = NetworkConfig::testnet();
/// let alternate = original.clone().with_endpoints(Endpoints {
///     rpc_url: Some("https://rpc.example.org".into()),
///     ..Default::default()
/// });
/// assert_eq!(alternate.network_id(), original.network_id());
/// assert_ne!(alternate.rpc_url(), original.rpc_url());
/// assert_ne!(alternate.network_id(), NetworkConfig::mainnet().network_id());
/// ```
#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkConfig {
    #[serde(rename = "type")]
    kind: NetworkType,
    network_passphrase: String,
    #[serde(flatten)]
    endpoints: Endpoints,
}
impl std::fmt::Debug for NetworkConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Endpoints may contain provider credentials.
        f.debug_struct("NetworkConfig")
            .field("kind", &self.kind)
            .field("network_id", &hex::encode(self.network_id()))
            .finish_non_exhaustive()
    }
}
fn set<T>(slot: &mut Option<T>, value: T, property: &str) -> Result<()> {
    if slot.is_some() {
        return Err(NET_002
            .error(format!(
                "Property {property} is already set in the Network Config instance"
            ))
            .with_data(json!({"property":property})));
    }
    *slot = Some(value);
    Ok(())
}
fn unset(property: &str) -> ColibriError {
    NET_001
        .error(format!(
            "Property {property} is not set in the Network Config instance"
        ))
        .with_data(json!({"property":property}))
}
impl NetworkConfig {
    /// Configure Testnet RPC, Horizon and Friendbot over HTTPS.
    #[must_use]
    pub fn testnet() -> Self {
        Self::named(
            NetworkType::Testnet,
            TESTNET,
            "https://soroban-testnet.stellar.org:443",
            "https://horizon-testnet.stellar.org",
            Some("https://friendbot.stellar.org"),
        )
    }
    /// Configure Futurenet RPC, Horizon and Friendbot over HTTPS.
    #[must_use]
    pub fn futurenet() -> Self {
        Self::named(
            NetworkType::Futurenet,
            FUTURENET,
            "https://rpc-futurenet.stellar.org:443",
            "https://horizon-futurenet.stellar.org",
            Some("https://friendbot-futurenet.stellar.org"),
        )
    }
    /// Configure Mainnet RPC and Horizon. Mainnet has no Friendbot.
    #[must_use]
    pub fn mainnet() -> Self {
        Self::named(
            NetworkType::Mainnet,
            MAINNET,
            "https://mainnet.sorobanrpc.com",
            "https://horizon.stellar.org",
            None,
        )
    }
    fn named(
        kind: NetworkType,
        pass: &str,
        rpc: &str,
        horizon: &str,
        friendbot: Option<&str>,
    ) -> Self {
        Self::from_parts(
            kind,
            pass,
            Endpoints {
                rpc_url: Some(rpc.into()),
                horizon_url: Some(horizon.into()),
                friendbot_url: friendbot.map(String::from),
                allow_http: Some(false),
                ..Default::default()
            },
        )
    }
    /// Start with a passphrase and no service endpoints.
    #[must_use]
    pub fn custom(passphrase: impl Into<String>) -> Self {
        Self::from_parts(NetworkType::Custom, passphrase, Endpoints::default())
    }
    /// Combine an explicit identity and endpoints. URL validation occurs on use.
    #[must_use]
    pub fn from_parts(
        kind: NetworkType,
        passphrase: impl Into<String>,
        endpoints: Endpoints,
    ) -> Self {
        Self {
            kind,
            network_passphrase: passphrase.into(),
            endpoints,
        }
    }
    /// Override service URLs at construction, leaving other defaults intact.
    #[must_use]
    pub fn with_endpoints(mut self, overrides: Endpoints) -> Self {
        let old = self.endpoints;
        self.endpoints = Endpoints {
            rpc_url: overrides.rpc_url.or(old.rpc_url),
            horizon_url: overrides.horizon_url.or(old.horizon_url),
            archive_rpc_url: overrides.archive_rpc_url.or(old.archive_rpc_url),
            friendbot_url: overrides.friendbot_url.or(old.friendbot_url),
            allow_http: overrides.allow_http.or(old.allow_http),
        };
        self
    }
    /// Decode raw configuration, reporting missing required fields before endpoint use.
    pub fn from_json(value: serde_json::Value) -> Result<Self> {
        if value.get("type").is_none() {
            return Err(unset("type"));
        }
        if value.get("networkPassphrase").is_none() {
            return Err(unset("networkPassphrase"));
        }
        serde_json::from_value(value)
            .map_err(|e| NET_001.error("Invalid network configuration").with_cause(e))
    }
    /// Return the declared preset, independent of whether the passphrase matches it.
    pub fn kind(&self) -> NetworkType {
        self.kind
    }
    /// Return the exact passphrase used for network-bound hashes.
    pub fn passphrase(&self) -> &str {
        &self.network_passphrase
    }
    /// Hash the UTF-8 passphrase to obtain the protocol network ID.
    pub fn network_id(&self) -> [u8; 32] {
        hash(self.passphrase())
    }
    /// Inspect all configured endpoints and the transport policy.
    pub fn endpoints(&self) -> &Endpoints {
        &self.endpoints
    }
    /// Borrow the configured RPC URL before validation.
    pub fn rpc_url(&self) -> Option<&str> {
        self.endpoints.rpc_url.as_deref()
    }
    /// Borrow the historical RPC URL, if configured.
    pub fn archive_rpc_url(&self) -> Option<&str> {
        self.endpoints.archive_rpc_url.as_deref()
    }
    /// Borrow the Horizon URL, if configured.
    pub fn horizon_url(&self) -> Option<&str> {
        self.endpoints.horizon_url.as_deref()
    }
    /// Borrow the funding URL, if configured.
    pub fn friendbot_url(&self) -> Option<&str> {
        self.endpoints.friendbot_url.as_deref()
    }
    /// Whether endpoint validation accepts plaintext HTTP.
    pub fn allow_http(&self) -> bool {
        self.endpoints.allow_http.unwrap_or(false)
    }
    /// Set the RPC URL once. Use `with_endpoints` to override an existing preset.
    pub fn set_rpc_url(&mut self, url: impl Into<String>) -> Result<()> {
        set(&mut self.endpoints.rpc_url, url.into(), "rpcUrl")
    }
    /// Set the archive service only if the field is unset.
    pub fn set_archive_rpc_url(&mut self, url: impl Into<String>) -> Result<()> {
        set(
            &mut self.endpoints.archive_rpc_url,
            url.into(),
            "archiveRpcUrl",
        )
    }
    /// Set the Horizon service only if the field is unset.
    pub fn set_horizon_url(&mut self, url: impl Into<String>) -> Result<()> {
        set(&mut self.endpoints.horizon_url, url.into(), "horizonUrl")
    }
    /// Set the Friendbot service only if the field is unset.
    pub fn set_friendbot_url(&mut self, url: impl Into<String>) -> Result<()> {
        set(
            &mut self.endpoints.friendbot_url,
            url.into(),
            "friendbotUrl",
        )
    }
    /// Set the transport policy once. Presets already specify a policy.
    pub fn set_allow_http(&mut self, allow: bool) -> Result<()> {
        set(&mut self.endpoints.allow_http, allow, "allowHttp")
    }
    /// Check both the Testnet preset and its passphrase.
    pub fn is_testnet(&self) -> bool {
        self.kind == NetworkType::Testnet && self.passphrase() == TESTNET
    }
    /// Check both the Futurenet preset and its passphrase.
    pub fn is_futurenet(&self) -> bool {
        self.kind == NetworkType::Futurenet && self.passphrase() == FUTURENET
    }
    /// Check both the Mainnet preset and its passphrase.
    pub fn is_mainnet(&self) -> bool {
        self.kind == NetworkType::Mainnet && self.passphrase() == MAINNET
    }
    /// Whether the preset and passphrase fail to identify a built-in network.
    pub fn is_custom(&self) -> bool {
        !(self.is_testnet() || self.is_futurenet() || self.is_mainnet())
    }
    /// Require a configured RPC service and validate its URL.
    pub fn require_rpc_url(&self) -> Result<Url> {
        self.validate_endpoint(self.rpc_url().ok_or_else(|| unset("rpcUrl"))?)
    }
    /// Parse an HTTPS endpoint or an HTTP endpoint with explicit permission.
    pub fn validate_endpoint(&self, endpoint: &str) -> Result<Url> {
        let url = Url::parse(endpoint)
            .map_err(|err| NET_001.error("Invalid service URL").with_cause(err))?;
        match url.scheme() {
            "https" => Ok(url),
            "http" if self.allow_http() => Ok(url),
            _ => Err(NET_001.error("Service URL requires HTTPS or explicit HTTP opt-in")),
        }
    }
}
