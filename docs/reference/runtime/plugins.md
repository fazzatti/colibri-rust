# stellar_colibri::plugins

[API reference](../README.md) · [Sponsor fees, require memos and lease channels](../../guides/plugins.md)

Optional pipeline behaviors and standalone decision functions.

## Modules

| Module | Purpose |
| --- | --- |
| [`channel`](plugins-channel.md) | Share channel accounts across pipelines. A lease covers all work from input injection through finalization and is returned on cancellation. |

## On this page

**Type alias** [`ContractErrorMap`](#type-alias-contracterrormap)

**Struct** [`ContractErrorMatcher`](#struct-contracterrormatcher) · [`ErrorMatcher`](#struct-errormatcher) · [`FeeBumpConfig`](#struct-feebumpconfig) · [`FeeBumpInput`](#struct-feebumpinput) · [`FeeBumpPlugin`](#struct-feebumpplugin) · [`KnownContractError`](#struct-knowncontracterror) · [`KnownContractErrorMatch`](#struct-knowncontracterrormatch) · [`MemoDestination`](#struct-memodestination) · [`Sep29Plugin`](#struct-sep29plugin)

**Enum** [`MatchStrategy`](#enum-matchstrategy)

**Function** [`check_memo_on_network`](#function-check_memo_on_network) · [`check_memo_required`](#function-check_memo_required) · [`check_memo_xdr`](#function-check_memo_xdr) · [`extract_contract_error_map`](#function-extract_contract_error_map) · [`extract_contract_error_map_from_wasm`](#function-extract_contract_error_map_from_wasm) · [`memo_destinations`](#function-memo_destinations) · [`transaction_memo`](#function-transaction_memo)

**Constant** [`CONTRACT_ERROR_MATCHER_PLUGIN_ID`](#constant-contract_error_matcher_plugin_id) · [`CONTRACT_ERROR_MATCHER_PLUGIN_TARGET`](#constant-contract_error_matcher_plugin_target) · [`FEE_BUMP_PLUGIN_ID`](#constant-fee_bump_plugin_id) · [`FEE_BUMP_PLUGIN_TARGET`](#constant-fee_bump_plugin_target) · [`SEP29_MEMO_REQUIRED_DATA_NAME`](#constant-sep29_memo_required_data_name) · [`SEP29_PLUGIN_ID`](#constant-sep29_plugin_id) · [`SEP29_PLUGIN_TARGET`](#constant-sep29_plugin_target)

## Re-exports

| Also available here | Definition |
| --- | --- |
| `CHANNEL_ACCOUNTS_PLUGIN_ID` | [`stellar_colibri::plugins::channel::CHANNEL_ACCOUNTS_PLUGIN_ID`](plugins-channel.md#constant-channel_accounts_plugin_id) |
| `CHANNEL_ACCOUNTS_PLUGIN_TARGETS` | [`stellar_colibri::plugins::channel::CHANNEL_ACCOUNTS_PLUGIN_TARGETS`](plugins-channel.md#constant-channel_accounts_plugin_targets) |
| `ChannelAccounts` | [`stellar_colibri::plugins::channel::ChannelAccounts`](plugins-channel.md#struct-channelaccounts) |
| `ChannelAccountsPlugin` | [`stellar_colibri::plugins::channel::ChannelAccountsPlugin`](plugins-channel.md#struct-channelaccountsplugin) |
| `ChannelLease` | [`stellar_colibri::plugins::channel::ChannelLease`](plugins-channel.md#struct-channellease) |
| `ChannelLimits` | [`stellar_colibri::plugins::channel::ChannelLimits`](plugins-channel.md#struct-channellimits) |
| `ChannelPlan` | [`stellar_colibri::plugins::channel::ChannelPlan`](plugins-channel.md#struct-channelplan) |
| `ChannelPool` | [`stellar_colibri::plugins::channel::ChannelPool`](plugins-channel.md#struct-channelpool) |
| `ChannelProxySigner` | [`stellar_colibri::plugins::channel::ChannelProxySigner`](plugins-channel.md#struct-channelproxysigner) |
| `ChannelStats` | [`stellar_colibri::plugins::channel::ChannelStats`](plugins-channel.md#struct-channelstats) |
| `ChannelTarget` | [`stellar_colibri::plugins::channel::ChannelTarget`](plugins-channel.md#enum-channeltarget) |
| `CNC_CAPACITY` | [`stellar_colibri::plugins::channel::CNC_CAPACITY`](plugins-channel.md#constant-cnc_capacity) |
| `CNC_CONFIG` | [`stellar_colibri::plugins::channel::CNC_CONFIG`](plugins-channel.md#constant-cnc_config) |
| `MAX_CHANNELS_PER_TRANSACTION` | [`stellar_colibri::plugins::channel::MAX_CHANNELS_PER_TRANSACTION`](plugins-channel.md#constant-max_channels_per_transaction) |
| `resolve_close_signers` | [`stellar_colibri::plugins::channel::resolve_close_signers`](plugins-channel.md#function-resolve_close_signers) |
| `sponsor_can_sign` | [`stellar_colibri::plugins::channel::sponsor_can_sign`](plugins-channel.md#function-sponsor_can_sign) |

## Function check_memo_on_network

Check SEP-29 using the supplied network, opening RPC only when a check is needed.

`pub async fn check_memo_on_network(transaction: &TransactionEnvelope, network: &NetworkConfig) -> Result<()>` · [Source](../../../stellar-colibri/src/plugins/sep29.rs#L111)

## Function check_memo_required

Batch-check unmuxed recipients of a memo-less transaction using a shared RPC.

`pub async fn check_memo_required(transaction: &TransactionEnvelope, rpc: &RpcClient) -> Result<()>` · [Source](../../../stellar-colibri/src/plugins/sep29.rs#L107)

## Function check_memo_xdr

Decode a base64 envelope and enforce recipient memo requirements.

`pub async fn check_memo_xdr(base64: &str, rpc: &RpcClient) -> Result<()>` · [Source](../../../stellar-colibri/src/plugins/sep29.rs#L118)

## Constant CONTRACT_ERROR_MATCHER_PLUGIN_ID

Stable ID of the simulation-error mapping plugin.

`pub const CONTRACT_ERROR_MATCHER_PLUGIN_ID: &str = "contract-error-matcher";` · [Source](../../../stellar-colibri/src/plugins/matcher.rs#L11)

## Constant CONTRACT_ERROR_MATCHER_PLUGIN_TARGET

Simulation stage where the matcher interprets typed errors.

`pub const CONTRACT_ERROR_MATCHER_PLUGIN_TARGET: &str = "simulate-transaction";` · [Source](../../../stellar-colibri/src/plugins/matcher.rs#L13)

## Type alias ContractErrorMap

Ordered contract error definitions keyed by numeric code.

`pub type ContractErrorMap = BTreeMap<u32, KnownContractError>;` · [Source](../../../stellar-colibri/src/plugins/matcher.rs#L40)

## Struct ContractErrorMatcher

Ordered rules for mapping failures from the simulation stage.

`pub struct ContractErrorMatcher` · [Source](../../../stellar-colibri/src/plugins/matcher.rs#L103)

| Public field | Behavior |
| --- | --- |
| [`matchers: Vec<ErrorMatcher>`](../../../stellar-colibri/src/plugins/matcher.rs#L105) | Rules in precedence order. Specific rules should precede fallbacks. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(errors: ContractErrorMap) -> Self`](../../../stellar-colibri/src/plugins/matcher.rs#L127) | Use a single map without restricting the emitter. |
| [`pub fn ordered(matchers: impl IntoIterator<Item = ErrorMatcher>) -> Self`](../../../stellar-colibri/src/plugins/matcher.rs#L136) | Register scoped matchers in priority order. |
| [`pub fn find(&self, failure: &FailedSimulation) -> Option<KnownContractErrorMatch>`](../../../stellar-colibri/src/plugins/matcher.rs#L142) | First configured rule wins. Only frames with the surfaced code qualify. |
| [`pub fn map_error(&self, error: ColibriError) -> ColibriError`](../../../stellar-colibri/src/plugins/matcher.rs#L170) | Map only recognized failures, retaining the original simulation error as the cause. |

**Conversions and other implementations**

- [`impl TransactionPlugin for ContractErrorMatcher`](../../../stellar-colibri/src/pipelines/runtime.rs#L78)

## Struct ErrorMatcher

A map of known definitions restricted to an emitter scope.

`pub struct ErrorMatcher` · [Source](../../../stellar-colibri/src/plugins/matcher.rs#L95)

| Public field | Behavior |
| --- | --- |
| [`strategy: MatchStrategy`](../../../stellar-colibri/src/plugins/matcher.rs#L97) | Which contract frames may match. |
| [`errors: ContractErrorMap`](../../../stellar-colibri/src/plugins/matcher.rs#L99) | Available definitions by code. |

## Function extract_contract_error_map

Derive an error map from a contract spec, rejecting ambiguous duplicate numbers.

`pub fn extract_contract_error_map(spec: &Spec) -> Result<ContractErrorMap>` · [Source](../../../stellar-colibri/src/plugins/matcher.rs#L42)

## Function extract_contract_error_map_from_wasm

Load the embedded spec and derive its contract error map.

`pub fn extract_contract_error_map_from_wasm(bytes: &[u8]) -> Result<ContractErrorMap>` · [Source](../../../stellar-colibri/src/plugins/matcher.rs#L63)

## Constant FEE_BUMP_PLUGIN_ID

Stable hook ID for an independent outer fee payer.

`pub const FEE_BUMP_PLUGIN_ID: &str = "FeeBumpPlugin";` · [Source](../../../stellar-colibri/src/plugins/fee_bump.rs#L9)

## Constant FEE_BUMP_PLUGIN_TARGET

Submission stage where the plugin wraps the transaction.

`pub const FEE_BUMP_PLUGIN_TARGET: &str;` · [Source](../../../stellar-colibri/src/plugins/fee_bump.rs#L11)

## Struct FeeBumpConfig

An independent payer signs only the outer envelope. The bid is in stroops per operation, including the extra fee-bump operation.

`pub struct FeeBumpConfig` · [Source](../../../stellar-colibri/src/plugins/fee_bump.rs#L16)

| Public field | Behavior |
| --- | --- |
| [`source: MuxedAccount`](../../../stellar-colibri/src/plugins/fee_bump.rs#L18) | Outer fee source, possibly muxed. |
| [`base_fee: u64`](../../../stellar-colibri/src/plugins/fee_bump.rs#L20) | Bid per operation in stroops, including the extra wrapping operation. |
| [`signers: Signers`](../../../stellar-colibri/src/plugins/fee_bump.rs#L22) | Capabilities authorized to sign for the fee payer. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(source: impl Into<MuxedAccount>, base_fee: u64, signers: impl Into<Signers>) -> Self`](../../../stellar-colibri/src/plugins/fee_bump.rs#L26) | Configure an explicit payer, bid and signers. |
| [`pub fn signed_by(payer: &LocalSigner, base_fee: u64) -> Self`](../../../stellar-colibri/src/plugins/fee_bump.rs#L38) | Use the supplied local signer as the fee source. |

## Struct FeeBumpInput

Independent payer and signed inner transaction for a fee-bump run.

`pub struct FeeBumpInput` · [Source](../../../stellar-colibri/src/plugins/fee_bump.rs#L44)

| Public field | Behavior |
| --- | --- |
| [`config: FeeBumpConfig`](../../../stellar-colibri/src/plugins/fee_bump.rs#L46) | Payer’s bid and credentials. |
| [`transaction: TransactionEnvelope`](../../../stellar-colibri/src/plugins/fee_bump.rs#L48) | Already signed inner transaction. |

## Struct FeeBumpPlugin

Wrap and sign an outer envelope immediately before submission.

`pub struct FeeBumpPlugin` · [Source](../../../stellar-colibri/src/plugins/fee_bump.rs#L52)

| Public field | Behavior |
| --- | --- |
| [`config: FeeBumpConfig`](../../../stellar-colibri/src/plugins/fee_bump.rs#L54) | Payer and signing policy. |
| [`steps: FeeBumpSteps`](../../../stellar-colibri/src/plugins/fee_bump.rs#L56) | Replaceable stages of the nested fee-bump graph. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(config: FeeBumpConfig) -> Self`](../../../stellar-colibri/src/plugins/fee_bump.rs#L60) | Construct a plugin with the default fee-bump graph. |
| [`pub fn signed_by(payer: &LocalSigner, base_fee: u64) -> Self`](../../../stellar-colibri/src/plugins/fee_bump.rs#L67) | Use one local fee payer and the supplied per-operation bid. |
| [`pub fn pipeline(&self, client: Client) -> FeeBumpPipeline`](../../../stellar-colibri/src/plugins/fee_bump.rs#L71) | Instantiate the plugin’s stages against an explicit client. |
| [`pub async fn wrap(&self, client: &Client, transaction: TransactionEnvelope) -> Result<TransactionEnvelope>`](../../../stellar-colibri/src/plugins/fee_bump.rs#L77) | Create and sign the outer transaction without broadcasting it. |

**Conversions and other implementations**

- [`impl TransactionPlugin for FeeBumpPlugin`](../../../stellar-colibri/src/plugins/fee_bump.rs#L91)

## Struct KnownContractError

Application diagnostic for a numeric contract error.

`pub struct KnownContractError` · [Source](../../../stellar-colibri/src/plugins/matcher.rs#L17)

[Default implementation](../../../stellar-colibri/src/plugins/matcher.rs#L16).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`name: Option<String>`](../../../stellar-colibri/src/plugins/matcher.rs#L20) | `None` | Optional symbolic case name. |
| [`category: Option<String>`](../../../stellar-colibri/src/plugins/matcher.rs#L23) | `None` | Optional error enum or application category. |
| [`message: String`](../../../stellar-colibri/src/plugins/matcher.rs#L25) | `""` | Description surfaced to callers on a match. |
| [`details: Option<String>`](../../../stellar-colibri/src/plugins/matcher.rs#L28) | `None` | Additional explanation or remediation guidance. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(message: impl Into<String>) -> Self`](../../../stellar-colibri/src/plugins/matcher.rs#L32) | Create a message-only definition for an application error code. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/plugins/matcher.rs#L16) | Write the value through a Serde serializer. |

## Struct KnownContractErrorMatch

Evidence explaining the selected mapping for a surfaced error.

`pub struct KnownContractErrorMatch` · [Source](../../../stellar-colibri/src/plugins/matcher.rs#L109)

| Public field | Behavior |
| --- | --- |
| [`code: u32`](../../../stellar-colibri/src/plugins/matcher.rs#L111) | Surfaced contract error number. |
| [`definition: KnownContractError`](../../../stellar-colibri/src/plugins/matcher.rs#L113) | Matched application definition. |
| [`contract_id: ContractId`](../../../stellar-colibri/src/plugins/matcher.rs#L115) | Emitting contract from the diagnostic frame. |
| [`issued_from: Issuer`](../../../stellar-colibri/src/plugins/matcher.rs#L117) | Whether the emitter matches the root contract. |
| [`event_index: usize`](../../../stellar-colibri/src/plugins/matcher.rs#L119) | Original zero-based diagnostic position. |
| [`strategy: MatchStrategy`](../../../stellar-colibri/src/plugins/matcher.rs#L121) | Scope of the winning rule. |
| [`matcher_index: usize`](../../../stellar-colibri/src/plugins/matcher.rs#L123) | Zero-based rule position. |

## Enum MatchStrategy

Scope in which a numeric error definition may be used.

`pub enum MatchStrategy` · [Source](../../../stellar-colibri/src/plugins/matcher.rs#L68)

| Variant and payload | Behavior |
| --- | --- |
| [`Any`](../../../stellar-colibri/src/plugins/matcher.rs#L70) | Match the first frame with the surfaced numeric code. |
| [`Contract(ContractId)`](../../../stellar-colibri/src/plugins/matcher.rs#L72) | Require an exact emitting contract address. |
| [`IssuedFrom(Issuer)`](../../../stellar-colibri/src/plugins/matcher.rs#L74) | Require the root or a nested emitter. |

| Method | Behavior |
| --- | --- |
| [`pub fn name(&self) -> &'static str`](../../../stellar-colibri/src/plugins/matcher.rs#L78) | Portable strategy name for diagnostic evidence. |

**Conversions and other implementations**

- [`impl From<MatchStrategy> for ErrorScope`](../../../stellar-colibri/src/contract/load.rs#L37)

## Function memo_destinations

Preserve the first operation index per G address, skipping M destinations.

`pub fn memo_destinations(transaction: &TransactionEnvelope) -> Vec<MemoDestination>` · [Source](../../../stellar-colibri/src/plugins/sep29.rs#L33)

## Struct MemoDestination

Base account and the first operation that targets it.

`pub struct MemoDestination` · [Source](../../../stellar-colibri/src/plugins/sep29.rs#L17)

| Public field | Behavior |
| --- | --- |
| [`destination: AccountId`](../../../stellar-colibri/src/plugins/sep29.rs#L19) | Non-muxed payment or merge destination. |
| [`operation_index: usize`](../../../stellar-colibri/src/plugins/sep29.rs#L21) | Zero-based position of the qualifying operation. |

## Constant SEP29_MEMO_REQUIRED_DATA_NAME

SEP-29 account data field for requiring a memo.

`pub const SEP29_MEMO_REQUIRED_DATA_NAME: &str = "config.memo_required";` · [Source](../../../stellar-colibri/src/plugins/sep29.rs#L13)

## Constant SEP29_PLUGIN_ID

Stable ID of the memo-requirement hook.

`pub const SEP29_PLUGIN_ID: &str = "Sep29Plugin";` · [Source](../../../stellar-colibri/src/plugins/sep29.rs#L9)

## Constant SEP29_PLUGIN_TARGET

Stage at which destination settings are checked.

`pub const SEP29_PLUGIN_TARGET: &str;` · [Source](../../../stellar-colibri/src/plugins/sep29.rs#L11)

## Struct Sep29Plugin

Check destination data before sending an envelope and fail when a required memo is absent.

`pub struct Sep29Plugin;` · [Source](../../../stellar-colibri/src/plugins/sep29.rs#L125)

[Default implementation](../../../stellar-colibri/src/plugins/sep29.rs#L124).

**Conversions and other implementations**

- [`impl TransactionPlugin for Sep29Plugin`](../../../stellar-colibri/src/plugins/sep29.rs#L127)

## Function transaction_memo

Borrow the memo from an ordinary transaction or the inner transaction of a fee bump.

`pub fn transaction_memo(transaction: &TransactionEnvelope) -> &Memo` · [Source](../../../stellar-colibri/src/plugins/sep29.rs#L52)
