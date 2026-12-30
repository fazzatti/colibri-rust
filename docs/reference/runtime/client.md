# stellar_colibri::client

[API reference](../README.md) · [Connect a client and fund a test account](../../guides/networks.md)

Share a network identity and reusable RPC and HTTP transports between workflows.

## On this page

**Struct** [`Client`](#struct-client)

## Struct Client

Cloneable network context shared by ledger readers, signers and pipelines. Construct the client once for each network and clone it for workers. Construction validates the endpoint locally. To check service availability, request the latest ledger through `Self::rpc`. A client can also come from `StellarEnv::client` in the optional testkit. Keep the injected client to preserve its local transports.

`pub struct Client` · [Source](../../../stellar-colibri/src/client.rs#L28)

| Method | Behavior |
| --- | --- |
| [`pub fn asset(&self, asset: Asset) -> StellarAsset`](../../../stellar-colibri/src/asset/classic.rs#L145) | Bind a protocol asset to this network. |
| [`pub fn native_xlm(&self) -> StellarAsset`](../../../stellar-colibri/src/asset/classic.rs#L149) | Select the network’s native XLM. |
| [`pub fn token(&self, id: ContractId) -> Sep41TokenContract`](../../../stellar-colibri/src/asset/classic.rs#L153) | Bind a deployed contract to the SEP-41 token interface. |
| [`pub fn new(network: impl Into<NetworkConfig>) -> Result<Self>`](../../../stellar-colibri/src/client.rs#L36) | Validate the RPC URL and create one HTTP pool shared by RPC and service requests. |
| [`pub fn with_clients(network: NetworkConfig, rpc: RpcClient, http: HttpClient) -> Self`](../../../stellar-colibri/src/client.rs#L46) | Inject preconfigured transports. The caller is responsible for matching them to the network. |
| [`pub fn network(&self) -> &NetworkConfig`](../../../stellar-colibri/src/client.rs#L55) | Borrow the network identity and endpoints selected at construction. |
| [`pub fn rpc(&self) -> &RpcClient`](../../../stellar-colibri/src/client.rs#L59) | Reuse the RPC transport for typed calls or custom JSON-RPC methods. |
| [`pub fn http(&self) -> &HttpClient`](../../../stellar-colibri/src/client.rs#L63) | Reuse the service transport for HTTP calls outside the RPC interface. |
| [`pub fn passphrase(&self) -> &str`](../../../stellar-colibri/src/client.rs#L67) | The exact network passphrase used when preparing signatures. |
| [`pub fn contract(&self, id: ContractId) -> Contract`](../../../stellar-colibri/src/contract/mod.rs#L90) | Create an address-bound handle without fetching code. |
| [`pub fn wasm(&self, bytes: impl AsRef<[u8]>) -> Contract`](../../../stellar-colibri/src/contract/mod.rs#L94) | Create a local Wasm handle sharing the client’s network. |
| [`pub fn friendbot(&self) -> Result<Friendbot>`](../../../stellar-colibri/src/friendbot.rs#L128) | Reuse the client’s HTTP and RPC transports for Friendbot. |
| [`pub async fn fund(&self, id: &AccountId) -> Result<()>`](../../../stellar-colibri/src/friendbot.rs#L133) | Fund an account and wait until this client can read it through RPC. |
| [`pub fn ledger_entries(&self) -> LedgerEntries`](../../../stellar-colibri/src/ledger/mod.rs#L58) | Reuse this client’s RPC connection for ledger lookups. |
| [`pub fn liquidity_pool(&self, first: Asset, second: Asset) -> Result<NativeLiquidityPool>`](../../../stellar-colibri/src/markets/pool.rs#L77) | Construct the canonical pool for two distinct assets. |
| [`pub fn sdex(&self) -> Sdex`](../../../stellar-colibri/src/markets/sdex.rs#L12) | Create an exchange client sharing this network and RPC transport. |
| [`pub fn read_pipeline(&self) -> ReadFromContractPipeline`](../../../stellar-colibri/src/pipelines/graphs.rs#L165) | Create an independent read pipeline using this client’s transports. |
| [`pub fn classic_pipeline(&self) -> ClassicTransactionPipeline`](../../../stellar-colibri/src/pipelines/graphs.rs#L169) | Create a customizable native transaction graph. |
| [`pub fn invoke_pipeline(&self) -> InvokeContractPipeline`](../../../stellar-colibri/src/pipelines/graphs.rs#L173) | Create a customizable Soroban invocation graph. |
| [`pub async fn read(&self, input: impl Into<ReadFromContractInput>) -> Result<ScVal>`](../../../stellar-colibri/src/pipelines/graphs.rs#L177) | Simulate a contract operation and return its Soroban value without submission. |
| [`pub async fn classic(&self, input: TransactionInput) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/pipelines/graphs.rs#L181) | Build, sign and submit a native transaction and interpret each result. |
| [`pub async fn invoke(&self, input: TransactionInput) -> Result<Submission>`](../../../stellar-colibri/src/pipelines/graphs.rs#L185) | Simulate, authorize, assemble, sign and submit a contract transaction. |
| [`pub fn fee_bump_pipeline(&self) -> FeeBumpPipeline`](../../../stellar-colibri/src/pipelines/graphs.rs#L217) | Create a fee-bump graph for the client’s network. |
| [`pub fn observe(&mut self, observer: Arc<dyn PipelineObserver>)`](../../../stellar-colibri/src/pipelines/observe.rs#L61) | Observe pipelines created from this client, including by contract wrappers. |
| [`pub fn channel_accounts(&self) -> ChannelAccounts`](../../../stellar-colibri/src/plugins/channel/tools.rs#L166) | Create a channel manager using this client’s default classic pipeline. |
| [`pub async fn send(&self, tx: &TransactionEnvelope) -> Result<Submission>`](../../../stellar-colibri/src/processes/send.rs#L235) | Submit this signed envelope once and wait using the default confirmation policy. |
| [`pub async fn reconcile(&self, tx: &TransactionEnvelope, options: SendOptions) -> Result<Submission>`](../../../stellar-colibri/src/processes/send.rs#L239) | Poll by the envelope’s network-bound hash without submitting it again. |
| [`pub async fn build(&self, builder: &TransactionBuilder) -> Result<TransactionEnvelope>`](../../../stellar-colibri/src/transaction/build.rs#L313) | Build using this client’s RPC for any required account lookup. |

**Conversions and other implementations**

- [`impl From<&Client> for StreamConfig`](../../../stellar-colibri/src/streamer/config.rs#L83)
- [`impl From<&Client> for WebAuthOptions`](../../../stellar-colibri/src/webauth/options.rs#L53)
