# stellar_colibri::network

[API reference](../README.md) · [Connect a client and fund a test account](../../guides/networks.md)

Network identity and endpoints. The passphrase determines the signature domain.

## On this page

**Struct** [`Endpoints`](#struct-endpoints) · [`NetworkConfig`](#struct-networkconfig)

**Enum** [`NetworkType`](#enum-networktype)

**Constant** [`FUTURENET`](#constant-futurenet) · [`MAINNET`](#constant-mainnet) · [`TESTNET`](#constant-testnet)

## Struct Endpoints

Endpoint overrides for named networks or a fresh custom configuration.

`pub struct Endpoints` · [Source](../../../stellar-colibri/src/network.rs#L31)

[Default implementation](../../../stellar-colibri/src/network.rs#L29).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`rpc_url: Option<String>`](../../../stellar-colibri/src/network.rs#L34) | `None` | RPC service for recent ledger reads, simulation and submission. |
| [`archive_rpc_url: Option<String>`](../../../stellar-colibri/src/network.rs#L37) | `None` | Optional archive RPC service for historical reads. |
| [`horizon_url: Option<String>`](../../../stellar-colibri/src/network.rs#L40) | `None` | Optional Horizon REST endpoint. |
| [`friendbot_url: Option<String>`](../../../stellar-colibri/src/network.rs#L43) | `None` | Optional test-account funding service. |
| [`allow_http: Option<bool>`](../../../stellar-colibri/src/network.rs#L46) | `None` | Explicit permission for plaintext HTTP endpoints. Defaults to false. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/network.rs#L29) | Write the value through a Serde serializer. |

## Constant FUTURENET

Network passphrase for the public Stellar Futurenet.

`pub const FUTURENET: &str = "Test SDF Future Network ; October 2022";` · [Source](../../../stellar-colibri/src/network.rs#L10)

## Constant MAINNET

Network passphrase for the production Stellar network.

`pub const MAINNET: &str = "Public Global Stellar Network ; September 2015";` · [Source](../../../stellar-colibri/src/network.rs#L12)

## Struct NetworkConfig

A write-once identity with independently optional service endpoints. The passphrase identifies the signature domain. An RPC URL chooses a provider. Changing only the provider keeps the same network ID. Check that a custom endpoint actually serves that network before signing. An HTTP URL requires an explicit opt-in and is useful for a trusted local test server.

`pub struct NetworkConfig` · [Source](../../../stellar-colibri/src/network.rs#L70)

| Method | Behavior |
| --- | --- |
| [`pub fn testnet() -> Self`](../../../stellar-colibri/src/network.rs#L107) | Configure Testnet RPC, Horizon and Friendbot over HTTPS. |
| [`pub fn futurenet() -> Self`](../../../stellar-colibri/src/network.rs#L118) | Configure Futurenet RPC, Horizon and Friendbot over HTTPS. |
| [`pub fn mainnet() -> Self`](../../../stellar-colibri/src/network.rs#L129) | Configure Mainnet RPC and Horizon. Mainnet has no Friendbot. |
| [`pub fn custom(passphrase: impl Into<String>) -> Self`](../../../stellar-colibri/src/network.rs#L159) | Start with a passphrase and no service endpoints. |
| [`pub fn from_parts(kind: NetworkType, passphrase: impl Into<String>, endpoints: Endpoints) -> Self`](../../../stellar-colibri/src/network.rs#L164) | Combine an explicit identity and endpoints. URL validation occurs on use. |
| [`pub fn with_endpoints(self, overrides: Endpoints) -> Self`](../../../stellar-colibri/src/network.rs#L177) | Override service URLs at construction, leaving other defaults intact. |
| [`pub fn from_json(value: Value) -> Result<Self>`](../../../stellar-colibri/src/network.rs#L189) | Decode raw configuration, reporting missing required fields before endpoint use. |
| [`pub fn kind(&self) -> NetworkType`](../../../stellar-colibri/src/network.rs#L200) | Return the declared preset, independent of whether the passphrase matches it. |
| [`pub fn passphrase(&self) -> &str`](../../../stellar-colibri/src/network.rs#L204) | Return the exact passphrase used for network-bound hashes. |
| [`pub fn network_id(&self) -> [u8; 32]`](../../../stellar-colibri/src/network.rs#L208) | Hash the UTF-8 passphrase to obtain the protocol network ID. |
| [`pub fn endpoints(&self) -> &Endpoints`](../../../stellar-colibri/src/network.rs#L212) | Inspect all configured endpoints and the transport policy. |
| [`pub fn rpc_url(&self) -> Option<&str>`](../../../stellar-colibri/src/network.rs#L216) | Borrow the configured RPC URL before validation. |
| [`pub fn archive_rpc_url(&self) -> Option<&str>`](../../../stellar-colibri/src/network.rs#L220) | Borrow the historical RPC URL, if configured. |
| [`pub fn horizon_url(&self) -> Option<&str>`](../../../stellar-colibri/src/network.rs#L224) | Borrow the Horizon URL, if configured. |
| [`pub fn friendbot_url(&self) -> Option<&str>`](../../../stellar-colibri/src/network.rs#L228) | Borrow the funding URL, if configured. |
| [`pub fn allow_http(&self) -> bool`](../../../stellar-colibri/src/network.rs#L232) | Whether endpoint validation accepts plaintext HTTP. |
| [`pub fn set_rpc_url(&mut self, url: impl Into<String>) -> Result<()>`](../../../stellar-colibri/src/network.rs#L236) | Set the RPC URL once. Use `with_endpoints` to override an existing preset. |
| [`pub fn set_archive_rpc_url(&mut self, url: impl Into<String>) -> Result<()>`](../../../stellar-colibri/src/network.rs#L240) | Set the archive service only if the field is unset. |
| [`pub fn set_horizon_url(&mut self, url: impl Into<String>) -> Result<()>`](../../../stellar-colibri/src/network.rs#L248) | Set the Horizon service only if the field is unset. |
| [`pub fn set_friendbot_url(&mut self, url: impl Into<String>) -> Result<()>`](../../../stellar-colibri/src/network.rs#L252) | Set the Friendbot service only if the field is unset. |
| [`pub fn set_allow_http(&mut self, allow: bool) -> Result<()>`](../../../stellar-colibri/src/network.rs#L260) | Set the transport policy once. Presets already specify a policy. |
| [`pub fn is_testnet(&self) -> bool`](../../../stellar-colibri/src/network.rs#L264) | Check both the Testnet preset and its passphrase. |
| [`pub fn is_futurenet(&self) -> bool`](../../../stellar-colibri/src/network.rs#L268) | Check both the Futurenet preset and its passphrase. |
| [`pub fn is_mainnet(&self) -> bool`](../../../stellar-colibri/src/network.rs#L272) | Check both the Mainnet preset and its passphrase. |
| [`pub fn is_custom(&self) -> bool`](../../../stellar-colibri/src/network.rs#L276) | Whether the preset and passphrase fail to identify a built-in network. |
| [`pub fn require_rpc_url(&self) -> Result<Url>`](../../../stellar-colibri/src/network.rs#L280) | Require a configured RPC service and validate its URL. |
| [`pub fn validate_endpoint(&self, endpoint: &str) -> Result<Url>`](../../../stellar-colibri/src/network.rs#L284) | Parse an HTTPS endpoint or an HTTP endpoint with explicit permission. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/network.rs#L68) | Write the value through a Serde serializer. |

**Conversions and other implementations**

- [`impl From<NetworkConfig> for StreamConfig`](../../../stellar-colibri/src/streamer/config.rs#L75)

## Enum NetworkType

Network preset. The exact passphrase determines the signing domain.

`pub enum NetworkType` · [Source](../../../stellar-colibri/src/network.rs#L17)

| Variant and payload | Behavior |
| --- | --- |
| [`Testnet`](../../../stellar-colibri/src/network.rs#L19) | Shared network for testing with disposable balances. |
| [`Futurenet`](../../../stellar-colibri/src/network.rs#L21) | Preview network for upcoming protocol changes. |
| [`Mainnet`](../../../stellar-colibri/src/network.rs#L23) | Production network with real assets. |
| [`Custom`](../../../stellar-colibri/src/network.rs#L25) | Explicit network identity, including standalone Quickstart. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/network.rs#L15) | Write the value through a Serde serializer. |

## Constant TESTNET

Network passphrase for the public Stellar Testnet.

`pub const TESTNET: &str = "Test SDF Network ; September 2015";` · [Source](../../../stellar-colibri/src/network.rs#L8)
