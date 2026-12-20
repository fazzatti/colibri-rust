# stellar_colibri::friendbot

[API reference](../README.md) · [Connect a client and fund a test account](../../guides/networks.md)

Fund a test account and optionally wait until RPC can read it.

## On this page

**Struct** [`Friendbot`](#struct-friendbot) · [`Propagation`](#struct-propagation)

**Function** [`initialize_with_friendbot`](#function-initialize_with_friendbot)

## Struct Friendbot

Fund test accounts and optionally wait for their ledger entries.

`pub struct Friendbot` · [Source](../../../stellar-colibri/src/friendbot.rs#L30)

| Public field | Behavior |
| --- | --- |
| [`propagation: Propagation`](../../../stellar-colibri/src/friendbot.rs#L35) | Polling limits used when an RPC client is configured. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_network(network: &NetworkConfig) -> Result<Self>`](../../../stellar-colibri/src/friendbot.rs#L39) | Configure funding and optional RPC confirmation from the network endpoints. |
| [`pub fn new(endpoint: Url, http: HttpClient) -> Self`](../../../stellar-colibri/src/friendbot.rs#L56) | Use a specific Friendbot service and HTTP transport without RPC confirmation. |
| [`pub fn with_rpc(self, rpc: RpcClient) -> Self`](../../../stellar-colibri/src/friendbot.rs#L66) | Wait for the account’s ledger entry after a successful Friendbot response. |
| [`pub async fn initialize(&self, key: &str) -> Result<()>`](../../../stellar-colibri/src/friendbot.rs#L71) | Parse a G address before requesting test funds. |
| [`pub async fn fund(&self, id: &AccountId) -> Result<()>`](../../../stellar-colibri/src/friendbot.rs#L77) | Request test funds. An account already funded to the starting balance counts as success. |

## Function initialize_with_friendbot

Fund using an explicit network. Without an RPC URL, return immediately after Friendbot acknowledges the request.

`pub async fn initialize_with_friendbot(network: &NetworkConfig, key: &str) -> Result<()>` · [Source](../../../stellar-colibri/src/friendbot.rs#L139)

## Struct Propagation

Limit how long to wait for RPC to observe an account after funding.

`pub struct Propagation` · [Source](../../../stellar-colibri/src/friendbot.rs#L14)

[Default implementation](../../../stellar-colibri/src/friendbot.rs#L20).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`timeout: Duration`](../../../stellar-colibri/src/friendbot.rs#L16) | `Duration::from_secs(15)` | Maximum time to wait for account visibility. |
| [`poll_interval: Duration`](../../../stellar-colibri/src/friendbot.rs#L18) | `Duration::from_secs(1)` | Delay between ledger lookups. |
