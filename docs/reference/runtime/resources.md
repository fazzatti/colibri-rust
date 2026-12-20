# stellar_colibri::resources

[API reference](../README.md) · [Fee policies and Soroban resources](../../guides/fees.md)

Explicit Soroban limits and network-priced resource padding. `TransactionResources::apply` changes only the requested dimensions. `calculate_resource_padding` also prices those changes and produces a configuration to apply once, after the last simulation.

## On this page

**Struct** [`FeeBreakdown`](#struct-feebreakdown) · [`FeeRates`](#struct-feerates) · [`NetworkResourceSettings`](#struct-networkresourcesettings) · [`ResourceLimits`](#struct-resourcelimits) · [`ResourcePaddingCalculation`](#struct-resourcepaddingcalculation) · [`ResourcePaddingRequest`](#struct-resourcepaddingrequest) · [`TransactionResources`](#struct-transactionresources)

**Enum** [`Adjustment`](#enum-adjustment) · [`ResourceChange`](#enum-resourcechange)

**Function** [`apply_resource_config`](#function-apply_resource_config) · [`calculate_resource_padding`](#function-calculate_resource_padding) · [`get_network_resource_settings`](#function-get_network_resource_settings)

## Enum Adjustment

Extra units requested relative to a simulation’s recommended value.

`pub enum Adjustment` · [Source](../../../stellar-colibri/src/resources/mod.rs#L22)

[Default implementation](../../../stellar-colibri/src/resources/mod.rs#L28) selects `Adjustment::Amount(0)`.

| Variant and payload | Behavior |
| --- | --- |
| [`Amount(u64)`](../../../stellar-colibri/src/resources/mod.rs#L24) | A fixed number of units in the field’s native scale. |
| [`Percent(f64)`](../../../stellar-colibri/src/resources/mod.rs#L26) | A decimal percentage. For example 0.5 means half a percent. |

| Method | Behavior |
| --- | --- |
| [`pub fn amount(self, base: u32, field: &str) -> Result<u64>`](../../../stellar-colibri/src/resources/mod.rs#L95) | Convert to added units, rounding a percentage up to a whole unit. |

## Function apply_resource_config

Require simulation data and return an adjusted copy for assembly.

`pub fn apply_resource_config(data: Option<&SorobanTransactionData>, config: &TransactionResources) -> Result<SorobanTransactionData>` · [Source](../../../stellar-colibri/src/resources/mod.rs#L143)

## Function calculate_resource_padding

Quote differences of rounded totals. Percentage-based refundable padding is measured against the original resource fee and charged exactly once.

`pub fn calculate_resource_padding(data: Option<&SorobanTransactionData>, simulation_ledger: u32, settings: &NetworkResourceSettings, request: ResourcePaddingRequest) -> Result<ResourcePaddingCalculation>` · [Source](../../../stellar-colibri/src/resources/quote.rs#L126)

## Struct FeeBreakdown

Additional fees in stroops, relative to the original simulation.

`pub struct FeeBreakdown` · [Source](../../../stellar-colibri/src/resources/quote.rs#L19)

| Public field | Behavior |
| --- | --- |
| [`non_refundable_fee: u64`](../../../stellar-colibri/src/resources/quote.rs#L21) | Incremental charges for metered resources after rounding. |
| [`refundable_fee: u64`](../../../stellar-colibri/src/resources/quote.rs#L23) | Requested extra refundable amount. |
| [`resource_fee: u64`](../../../stellar-colibri/src/resources/quote.rs#L25) | Total amount to add to the simulated fee. |

## Struct FeeRates

Rates in stroops for the resources supported by the padding calculator.

`pub struct FeeRates` · [Source](../../../stellar-colibri/src/resources/settings.rs#L20)

| Public field | Behavior |
| --- | --- |
| [`per_instruction_increment: u64`](../../../stellar-colibri/src/resources/settings.rs#L22) | Fee per 10,000 CPU instructions. |
| [`per_disk_read_kb: u64`](../../../stellar-colibri/src/resources/settings.rs#L24) | Fee per 1,024 bytes read from disk. |
| [`per_write_kb: u64`](../../../stellar-colibri/src/resources/settings.rs#L26) | Fee per 1,024 bytes written. |

## Function get_network_resource_settings

Read protocol identity and three settings in parallel, without submitting a transaction.

`pub async fn get_network_resource_settings(rpc: &RpcClient) -> Result<NetworkResourceSettings>` · [Source](../../../stellar-colibri/src/resources/settings.rs#L86)

## Struct NetworkResourceSettings

Network limits and rates with the identity and ledger at which they were observed.

`pub struct NetworkResourceSettings` · [Source](../../../stellar-colibri/src/resources/settings.rs#L30)

| Public field | Behavior |
| --- | --- |
| [`network_passphrase: String`](../../../stellar-colibri/src/resources/settings.rs#L32) | Network for which the settings are valid. |
| [`protocol_version: u32`](../../../stellar-colibri/src/resources/settings.rs#L34) | Protocol version active at observation. |
| [`latest_ledger: u32`](../../../stellar-colibri/src/resources/settings.rs#L36) | Latest ledger returned with the configuration entries. |
| [`limits: ResourceLimits`](../../../stellar-colibri/src/resources/settings.rs#L38) | Applicable per-transaction limits. |
| [`fees: FeeRates`](../../../stellar-colibri/src/resources/settings.rs#L40) | Rates used when pricing additional resources. |

## Enum ResourceChange

Policy for one field of a Soroban resource declaration.

`pub enum ResourceChange` · [Source](../../../stellar-colibri/src/resources/mod.rs#L35)

[Default implementation](../../../stellar-colibri/src/resources/mod.rs#L34) selects `ResourceChange::Keep`.

| Variant and payload | Behavior |
| --- | --- |
| [`Keep`](../../../stellar-colibri/src/resources/mod.rs#L38) | Use the simulation’s value unchanged. |
| [`Override(u64)`](../../../stellar-colibri/src/resources/mod.rs#L40) | Choose an absolute value at least as large as the recommendation. |
| [`Pad(Adjustment)`](../../../stellar-colibri/src/resources/mod.rs#L42) | Add a fixed or percentage amount to the recommendation. |

| Method | Behavior |
| --- | --- |
| [`pub fn resolve(self, base: u32, field: &str) -> Result<u32>`](../../../stellar-colibri/src/resources/mod.rs#L105) | Apply the change, enforcing the recommendation as a floor and the XDR width as a ceiling. |

## Struct ResourceLimits

Per-transaction Soroban limits reported by the network.

`pub struct ResourceLimits` · [Source](../../../stellar-colibri/src/resources/settings.rs#L6)

| Public field | Behavior |
| --- | --- |
| [`instructions: u64`](../../../stellar-colibri/src/resources/settings.rs#L8) | Maximum CPU instructions. |
| [`disk_read_bytes: u32`](../../../stellar-colibri/src/resources/settings.rs#L10) | Maximum bytes read from disk. |
| [`write_bytes: u32`](../../../stellar-colibri/src/resources/settings.rs#L12) | Maximum bytes written to the ledger. |
| [`memory_bytes: u32`](../../../stellar-colibri/src/resources/settings.rs#L14) | Memory allowance in bytes. |
| [`footprint_entries: u32`](../../../stellar-colibri/src/resources/settings.rs#L16) | Maximum number of entries in the transaction footprint. |

## Struct ResourcePaddingCalculation

Priced adjustments with enough provenance to compare against later simulations.

`pub struct ResourcePaddingCalculation` · [Source](../../../stellar-colibri/src/resources/quote.rs#L29)

| Public field | Behavior |
| --- | --- |
| [`padding: TransactionResources`](../../../stellar-colibri/src/resources/quote.rs#L31) | Resolved additions ready for transaction assembly. |
| [`breakdown: FeeBreakdown`](../../../stellar-colibri/src/resources/quote.rs#L33) | Additional fee components, in stroops. |
| [`simulation_data_xdr: String`](../../../stellar-colibri/src/resources/quote.rs#L35) | Original transaction data as base64 XDR. |
| [`simulation_ledger: u32`](../../../stellar-colibri/src/resources/quote.rs#L37) | Ledger used for the simulation. |
| [`settings_ledger: u32`](../../../stellar-colibri/src/resources/quote.rs#L39) | Ledger at which the fee settings were observed. |
| [`protocol_version: u32`](../../../stellar-colibri/src/resources/quote.rs#L41) | Protocol version for the pricing rules. |
| [`network_passphrase: String`](../../../stellar-colibri/src/resources/quote.rs#L43) | Network identity used for this quote. |

## Struct ResourcePaddingRequest

Extra resources to price against the network settings.

`pub struct ResourcePaddingRequest` · [Source](../../../stellar-colibri/src/resources/quote.rs#L7)

[Default implementation](../../../stellar-colibri/src/resources/quote.rs#L6).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`instructions: Adjustment`](../../../stellar-colibri/src/resources/quote.rs#L9) | `Adjustment::default()` | Additional instruction budget. |
| [`disk_read_bytes: Adjustment`](../../../stellar-colibri/src/resources/quote.rs#L11) | `Adjustment::default()` | Additional disk reads in bytes. |
| [`write_bytes: Adjustment`](../../../stellar-colibri/src/resources/quote.rs#L13) | `Adjustment::default()` | Additional writes in bytes. |
| [`refundable_fee: Adjustment`](../../../stellar-colibri/src/resources/quote.rs#L15) | `Adjustment::default()` | Extra refundable allowance. Percentages apply to the original resource fee. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_json(input: &Value) -> Result<Self>`](../../../stellar-colibri/src/resources/config.rs#L68) | Decode untyped resource settings and reject conflicting or malformed adjustments. |

## Struct TransactionResources

Independent resource adjustments. Unspecified fields retain the simulated budget.

`pub struct TransactionResources` · [Source](../../../stellar-colibri/src/resources/mod.rs#L47)

[Default implementation](../../../stellar-colibri/src/resources/mod.rs#L46).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`instructions: ResourceChange`](../../../stellar-colibri/src/resources/mod.rs#L49) | `ResourceChange::default()` | Change the CPU instruction allowance. |
| [`disk_read_bytes: ResourceChange`](../../../stellar-colibri/src/resources/mod.rs#L51) | `ResourceChange::default()` | Change the disk read budget in bytes. |
| [`write_bytes: ResourceChange`](../../../stellar-colibri/src/resources/mod.rs#L53) | `ResourceChange::default()` | Change the ledger write budget in bytes. |
| [`resource_fee: ResourceChange`](../../../stellar-colibri/src/resources/mod.rs#L55) | `ResourceChange::default()` | Change the resource fee bid in stroops. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_json(input: &Value) -> Result<Self>`](../../../stellar-colibri/src/resources/config.rs#L39) | Parse the TypeScript configuration shape at an external JSON boundary. |
| [`pub fn apply(&self, data: &SorobanTransactionData) -> Result<SorobanTransactionData>`](../../../stellar-colibri/src/resources/mod.rs#L122) | Apply to a copy, preserving footprint, archived indexes and the input. |
