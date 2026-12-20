# stellar_colibri::plugins::channel

[API reference](../README.md) · [Sponsor fees, require memos and lease channels](../../guides/plugins.md)

Share channel accounts across pipelines. A lease covers all work from input injection through finalization and is returned on cancellation.

## On this page

**Struct** [`ChannelAccounts`](#struct-channelaccounts) · [`ChannelAccountsPlugin`](#struct-channelaccountsplugin) · [`ChannelLease`](#struct-channellease) · [`ChannelLimits`](#struct-channellimits) · [`ChannelPlan`](#struct-channelplan) · [`ChannelPool`](#struct-channelpool) · [`ChannelProxySigner`](#struct-channelproxysigner) · [`ChannelStats`](#struct-channelstats)

**Enum** [`ChannelTarget`](#enum-channeltarget)

**Function** [`resolve_close_signers`](#function-resolve_close_signers) · [`sponsor_can_sign`](#function-sponsor_can_sign)

**Constant** [`CHANNEL_ACCOUNTS_PLUGIN_ID`](#constant-channel_accounts_plugin_id) · [`CHANNEL_ACCOUNTS_PLUGIN_TARGETS`](#constant-channel_accounts_plugin_targets) · [`CNC_CAPACITY`](#constant-cnc_capacity) · [`CNC_CONFIG`](#constant-cnc_config) · [`MAX_CHANNELS_PER_TRANSACTION`](#constant-max_channels_per_transaction)

## Constant CHANNEL_ACCOUNTS_PLUGIN_ID

Stable identifier of the channel-account hook.

`pub const CHANNEL_ACCOUNTS_PLUGIN_ID: &str = "ChannelAccountsPlugin";` · [Source](../../../stellar-colibri/src/plugins/channel/mod.rs#L20)

## Constant CHANNEL_ACCOUNTS_PLUGIN_TARGETS

Pipeline IDs eligible for channel-based source substitution.

`pub const CHANNEL_ACCOUNTS_PLUGIN_TARGETS: [&str; 2];` · [Source](../../../stellar-colibri/src/plugins/channel/mod.rs#L22)

## Struct ChannelAccounts

Create and close batches of sponsored channel accounts.

`pub struct ChannelAccounts` · [Source](../../../stellar-colibri/src/plugins/channel/tools.rs#L160)

| Public field | Behavior |
| --- | --- |
| [`pipeline: ClassicTransactionPipeline`](../../../stellar-colibri/src/plugins/channel/tools.rs#L162) | Classic transaction pipeline used for each confirmed batch. |

| Method | Behavior |
| --- | --- |
| [`pub fn plan(sponsor: &NativeAccount, count: usize, authorize_sponsor: bool, config: TransactionConfig) -> Result<ChannelPlan>`](../../../stellar-colibri/src/plugins/channel/tools.rs#L186) | Generate signers and plan sponsored accounts without submitting a transaction. |
| [`pub async fn open(&self, sponsor: &NativeAccount, count: usize, authorize_sponsor: bool, config: TransactionConfig) -> Result<Vec<NativeAccount>>`](../../../stellar-colibri/src/plugins/channel/tools.rs#L220) | Submit a creation plan and return the new channels after confirmation. |
| [`pub async fn close(&self, sponsor: &NativeAccount, channels: &[NativeAccount], config: TransactionConfig) -> Result<Vec<ClassicOutcome>>`](../../../stellar-colibri/src/plugins/channel/tools.rs#L231) | Merge channels back into the sponsor’s account, submitting batches sequentially. |
| [`pub async fn close_with_concurrency(&self, sponsor: &NativeAccount, channels: &[NativeAccount], config: TransactionConfig, concurrency: usize) -> Result<Vec<ClassicOutcome>>`](../../../stellar-colibri/src/plugins/channel/tools.rs#L242) | Merge at most fifteen channels per transaction. Each subsequent batch reloads the source sequence after confirmation of the prior one. |

## Struct ChannelAccountsPlugin

Lease a separate transaction source for each concurrent run. Give operations explicit sources when they must retain the original account.

`pub struct ChannelAccountsPlugin` · [Source](../../../stellar-colibri/src/plugins/channel/mod.rs#L39)

| Public field | Behavior |
| --- | --- |
| [`pool: ChannelPool`](../../../stellar-colibri/src/plugins/channel/mod.rs#L41) | Shared queue of channel accounts and in-flight leases. |
| [`target: Option<ChannelTarget>`](../../../stellar-colibri/src/plugins/channel/mod.rs#L43) | Optional restriction to one of the two supported graphs. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(channels: impl IntoIterator<Item = NativeAccount>) -> Self`](../../../stellar-colibri/src/plugins/channel/mod.rs#L47) | Create a plugin and register an initial set of accounts. |
| [`pub fn with_pool(pool: ChannelPool) -> Self`](../../../stellar-colibri/src/plugins/channel/mod.rs#L51) | Reuse an existing pool, including its limits and active leases. |
| [`pub fn target(self, target: ChannelTarget) -> Self`](../../../stellar-colibri/src/plugins/channel/mod.rs#L56) | Restrict source replacement to one submission pipeline. |
| [`pub fn targets(&self, pipeline: &str) -> bool`](../../../stellar-colibri/src/plugins/channel/mod.rs#L61) | Whether the plugin operates on this graph ID. |
| [`pub fn register_channels(&self, channels: impl IntoIterator<Item = NativeAccount>)`](../../../stellar-colibri/src/plugins/channel/mod.rs#L69) | Add accounts to the running pool and wake eligible waiters. |
| [`pub fn channels(&self) -> Vec<NativeAccount>`](../../../stellar-colibri/src/plugins/channel/mod.rs#L73) | Snapshot the registered channels, including current allocations. |

**Conversions and other implementations**

- [`impl TransactionPlugin for ChannelAccountsPlugin`](../../../stellar-colibri/src/plugins/channel/mod.rs#L78)

## Struct ChannelLease

Scoped allocation. Dropping the last lease or outstanding reservation releases its account.

`pub struct ChannelLease` · [Source](../../../stellar-colibri/src/plugins/channel/pool.rs#L246)

| Method | Behavior |
| --- | --- |
| [`pub fn channel(&self) -> &NativeAccount`](../../../stellar-colibri/src/plugins/channel/pool.rs#L252) | Account reserved for this run. |
| [`pub fn run_id(&self) -> u64`](../../../stellar-colibri/src/plugins/channel/pool.rs#L256) | Convee run sharing this lease. |

## Struct ChannelLimits

Upper bounds on active and outstanding channel requests. Present limits must be positive integers no larger than 2⁵³ − 1, so configurations round-trip through the TypeScript plugin.

`pub struct ChannelLimits` · [Source](../../../stellar-colibri/src/plugins/channel/pool.rs#L29)

[Default implementation](../../../stellar-colibri/src/plugins/channel/pool.rs#L28).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`concurrency: Option<usize>`](../../../stellar-colibri/src/plugins/channel/pool.rs#L31) | `None` | Maximum simultaneous leases. Defaults to the size of the available pool. |
| [`max_pending: Option<usize>`](../../../stellar-colibri/src/plugins/channel/pool.rs#L33) | `None` | Counts active runs as well as waiters, even before channels are registered. |

## Struct ChannelPlan

Retain this value when retrying or reconciling a submission. Generated master signers are owned by the caller and are never serialized by the SDK.

`pub struct ChannelPlan` · [Source](../../../stellar-colibri/src/plugins/channel/tools.rs#L151)

| Public field | Behavior |
| --- | --- |
| [`channels: Vec<NativeAccount>`](../../../stellar-colibri/src/plugins/channel/tools.rs#L154) | New channel accounts with master signers. Preserve them across uncertain submissions. |
| [`input: TransactionInput`](../../../stellar-colibri/src/plugins/channel/tools.rs#L156) | Sponsored operations and capabilities ready for the classic pipeline. |

## Struct ChannelPool

Cloneable FIFO pool. Independent pipeline runs cannot hold the same channel concurrently.

`pub struct ChannelPool(/* private fields */);` · [Source](../../../stellar-colibri/src/plugins/channel/pool.rs#L129)

| Method | Behavior |
| --- | --- |
| [`pub fn new(channels: impl IntoIterator<Item = NativeAccount>) -> Self`](../../../stellar-colibri/src/plugins/channel/pool.rs#L132) | Register initial accounts with concurrency limited by the pool size. |
| [`pub fn with_limits(channels: impl IntoIterator<Item = NativeAccount>, limits: ChannelLimits) -> Result<Self>`](../../../stellar-colibri/src/plugins/channel/pool.rs#L145) | Create a pool with checked positive concurrency and admission limits. |
| [`pub fn register(&self, channels: impl IntoIterator<Item = NativeAccount>)`](../../../stellar-colibri/src/plugins/channel/pool.rs#L176) | Add distinct channels and assign free accounts to waiting runs. |
| [`pub fn channels(&self) -> Vec<NativeAccount>`](../../../stellar-colibri/src/plugins/channel/pool.rs#L186) | Snapshot both free and leased accounts. |
| [`pub fn stats(&self) -> ChannelStats`](../../../stellar-colibri/src/plugins/channel/pool.rs#L190) | Read occupancy under a single pool lock. |
| [`pub fn allocation(&self, id: u64) -> Result<NativeAccount>`](../../../stellar-colibri/src/plugins/channel/pool.rs#L203) | Look up the account already leased to a run without acquiring it. |
| [`pub async fn acquire(&self, id: u64) -> Result<ChannelLease>`](../../../stellar-colibri/src/plugins/channel/pool.rs#L218) | FIFO among runs. Concurrent requests for one run share one allocation. Dropping the last outstanding request or lease returns all capacity. |

## Struct ChannelProxySigner

A sponsor authorized on the channel may sign on its behalf without changing the signer's targets for unrelated concurrent transactions.

`pub struct ChannelProxySigner` · [Source](../../../stellar-colibri/src/plugins/channel/tools.rs#L8)

| Method | Behavior |
| --- | --- |
| [`pub fn new(channel: AccountId, provider: Arc<dyn KeypairSigner>) -> Self`](../../../stellar-colibri/src/plugins/channel/tools.rs#L14) | Limit an authorized provider’s proxy to a specific channel account. |

**Conversions and other implementations**

- [`impl AuthEntrySigner for ChannelProxySigner`](../../../stellar-colibri/src/plugins/channel/tools.rs#L52)
- [`impl EnvelopeSigner for ChannelProxySigner`](../../../stellar-colibri/src/plugins/channel/tools.rs#L32)
- [`impl RawSigner for ChannelProxySigner`](../../../stellar-colibri/src/plugins/channel/tools.rs#L23)
- [`impl Targeted for ChannelProxySigner`](../../../stellar-colibri/src/plugins/channel/tools.rs#L18)
- [`impl<T> KeypairSigner for T where T: RawSigner + EnvelopeSigner + AuthEntrySigner,`](../../../stellar-colibri/src/signer/mod.rs#L87)

## Struct ChannelStats

Instantaneous channel pool occupancy.

`pub struct ChannelStats` · [Source](../../../stellar-colibri/src/plugins/channel/pool.rs#L37)

| Public field | Behavior |
| --- | --- |
| [`total: usize`](../../../stellar-colibri/src/plugins/channel/pool.rs#L39) | Total number of registered accounts. |
| [`active: usize`](../../../stellar-colibri/src/plugins/channel/pool.rs#L41) | Distinct runs holding an allocation. |
| [`waiting: usize`](../../../stellar-colibri/src/plugins/channel/pool.rs#L43) | Distinct admitted runs waiting for a channel. |

## Enum ChannelTarget

Restrict the channel plugin to one submission path.

`pub enum ChannelTarget` · [Source](../../../stellar-colibri/src/plugins/channel/mod.rs#L30)

| Variant and payload | Behavior |
| --- | --- |
| [`Classic`](../../../stellar-colibri/src/plugins/channel/mod.rs#L32) | Use a channel only for native transactions. |
| [`Invoke`](../../../stellar-colibri/src/plugins/channel/mod.rs#L34) | Use a channel only for Soroban invocations. |

## Constant CNC_CAPACITY

The admission limit has been reached for pending channel requests.

`pub const CNC_CAPACITY: ErrorCode;` · [Source](../../../stellar-colibri/src/plugins/channel/pool.rs#L11)

## Constant CNC_CONFIG

The requested channel concurrency or pending cap is invalid.

`pub const CNC_CONFIG: ErrorCode;` · [Source](../../../stellar-colibri/src/plugins/channel/pool.rs#L14)

## Constant MAX_CHANNELS_PER_TRANSACTION

Maximum number of channels created or merged in a single transaction.

`pub const MAX_CHANNELS_PER_TRANSACTION: usize = 15;` · [Source](../../../stellar-colibri/src/plugins/channel/mod.rs#L27)

## Function resolve_close_signers

Bound lookup concurrency independently of network submission. The first read error cancels unfinished reads. Successful providers retain input order.

`pub async fn resolve_close_signers(ledger: &LedgerEntries, sponsor: &NativeAccount, channels: &[NativeAccount], concurrency: usize) -> Result<Vec<Arc<dyn KeypairSigner>>>` · [Source](../../../stellar-colibri/src/plugins/channel/tools.rs#L96)

## Function sponsor_can_sign

Check for a positive-weight sponsor key. The account thresholds still apply.

`pub fn sponsor_can_sign(account: &AccountEntry, sponsor: &AccountId) -> bool` · [Source](../../../stellar-colibri/src/plugins/channel/tools.rs#L66)
