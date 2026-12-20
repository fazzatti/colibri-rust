# stellar_colibri::ledger

[API reference](../README.md) · [Read current state and expiration ledgers](../../guides/ledger.md)

Read classic and Soroban ledger entries with canonical XDR keys, observed ledger numbers and typed values.

## Modules

| Module | Purpose |
| --- | --- |
| [`keys`](ledger-keys.md) | Typed builders and fallible adapters for user-supplied IDs. |

## On this page

**Struct** [`AccountFlagsView`](#struct-accountflagsview) · [`AccountThresholds`](#struct-accountthresholds) · [`Entry`](#struct-entry) · [`LedgerEntries`](#struct-ledgerentries) · [`Observation`](#struct-observation) · [`QueryResult`](#struct-queryresult) · [`ResolvedContractExecutable`](#struct-resolvedcontractexecutable) · [`TrustlineFlagsView`](#struct-trustlineflagsview)

**Trait** [`TypedLedgerKey`](#trait-typedledgerkey)

## Struct AccountFlagsView

Decoded account authorization bits alongside the original flags.

`pub struct AccountFlagsView` · [Source](../../../stellar-colibri/src/ledger/entry.rs#L129)

| Public field | Behavior |
| --- | --- |
| [`value: u32`](../../../stellar-colibri/src/ledger/entry.rs#L131) | Complete integer bitmask, including unrecognized bits. |
| [`auth_required: bool`](../../../stellar-colibri/src/ledger/entry.rs#L133) | Whether the issuer requires individual trustline authorization. |
| [`auth_revocable: bool`](../../../stellar-colibri/src/ledger/entry.rs#L135) | Whether the issuer may revoke authorization. |
| [`auth_immutable: bool`](../../../stellar-colibri/src/ledger/entry.rs#L137) | Whether authorization flags are immutable. |
| [`auth_clawback_enabled: bool`](../../../stellar-colibri/src/ledger/entry.rs#L139) | Whether new trustlines can enable clawback. |

**Conversions and other implementations**

- [`impl From<u32> for AccountFlagsView`](../../../stellar-colibri/src/ledger/entry.rs#L141)

## Struct AccountThresholds

Native signing weights and threshold values from an account entry.

`pub struct AccountThresholds` · [Source](../../../stellar-colibri/src/ledger/entry.rs#L106)

| Public field | Behavior |
| --- | --- |
| [`master_weight: u8`](../../../stellar-colibri/src/ledger/entry.rs#L108) | Weight of the account’s master key. |
| [`low: u8`](../../../stellar-colibri/src/ledger/entry.rs#L110) | Required combined weight for low-threshold operations. |
| [`medium: u8`](../../../stellar-colibri/src/ledger/entry.rs#L112) | Required combined weight for medium-threshold operations. |
| [`high: u8`](../../../stellar-colibri/src/ledger/entry.rs#L114) | Required combined weight for high-threshold operations. |

**Conversions and other implementations**

- [`impl From<&Thresholds> for AccountThresholds`](../../../stellar-colibri/src/ledger/entry.rs#L116)

## Struct Entry

Ledger value paired with its complete key and read provenance. Dereferences to `T`.

`pub struct Entry<T = LedgerEntryData>` · [Source](../../../stellar-colibri/src/ledger/entry.rs#L19)

| Public field | Behavior |
| --- | --- |
| [`key: LedgerKey`](../../../stellar-colibri/src/ledger/entry.rs#L21) | Protocol key checked against the decoded entry. |
| [`value: T`](../../../stellar-colibri/src/ledger/entry.rs#L23) | Typed ledger data. |
| [`observation: Observation`](../../../stellar-colibri/src/ledger/entry.rs#L25) | Ledger context retained for freshness and TTL decisions. |

| Method | Behavior |
| --- | --- |
| [`pub fn try_map<U>(self, f: impl FnOnce(T) -> Result<U>) -> Result<Entry<U>>`](../../../stellar-colibri/src/ledger/entry.rs#L35) | Convert the value while preserving the original key and observation. |
| [`pub fn decode(key: LedgerKey, value: LedgerEntryData, observation: Observation) -> Result<Self>`](../../../stellar-colibri/src/ledger/entry.rs#L45) | Also accepts locally decoded TTL entries, which public RPC cannot query. |
| `Entry<AccountEntry>` · [`pub fn thresholds(&self) -> AccountThresholds`](../../../stellar-colibri/src/ledger/entry.rs#L176) | Read the master weight and all three authorization thresholds. |
| `Entry<AccountEntry>` · [`pub fn flags(&self) -> AccountFlagsView`](../../../stellar-colibri/src/ledger/entry.rs#L180) | Decode the account’s authorization bits. |
| `Entry<TrustLineEntry>` · [`pub fn flags(&self) -> TrustlineFlagsView`](../../../stellar-colibri/src/ledger/entry.rs#L193) | Decode the trustline’s authorization and clawback bits. |
| `Entry<AccountEntry>` · [`pub fn liabilities(&self) -> Option<&Liabilities>`](../../../stellar-colibri/src/ledger/entry.rs#L184) | Borrow outstanding account liabilities when available in the extension. |
| `Entry<TrustLineEntry>` · [`pub fn liabilities(&self) -> Option<&Liabilities>`](../../../stellar-colibri/src/ledger/entry.rs#L197) | Borrow trustline liabilities when available in the extension. |
| `Entry<OfferEntry>` · [`pub fn passive(&self) -> bool`](../../../stellar-colibri/src/ledger/entry.rs#L206) | Whether an offer avoids crossing at exactly the same price. |
| `Entry<ClaimableBalanceEntry>` · [`pub fn clawback_enabled(&self) -> bool`](../../../stellar-colibri/src/ledger/entry.rs#L212) | Whether the issuer may reclaim this claimable balance. |
| `Entry<ContractCodeEntry>` · [`pub fn cost_inputs(&self) -> Option<&ContractCodeCostInputs>`](../../../stellar-colibri/src/ledger/entry.rs#L221) | Borrow the Wasm cost inputs for versions of the ledger entry that record them. |
| `Entry<ContractDataEntry>` · [`pub fn instance(&self) -> Result<&ScContractInstance>`](../../../stellar-colibri/src/ledger/entry.rs#L230) | Check both the instance key and value before borrowing the contract instance. |
| `Entry<ContractDataEntry>` · [`pub fn parsed_key(&self) -> Parsed`](../../../stellar-colibri/src/ledger/entry.rs#L237) | Project the Soroban storage key to a dynamic Rust value. |
| `Entry<ContractDataEntry>` · [`pub fn parsed_value(&self) -> Parsed`](../../../stellar-colibri/src/ledger/entry.rs#L241) | Project the stored Soroban value to a dynamic Rust value. |
| `Entry<ContractDataEntry>` · [`pub fn storage(&self) -> Result<Parsed>`](../../../stellar-colibri/src/ledger/entry.rs#L245) | Decode the instance’s own storage map, rejecting ordinary contract data. |
| `Entry<LiquidityPoolEntry>` · [`pub fn constant_product(&self) -> &LiquidityPoolEntryConstantProduct`](../../../stellar-colibri/src/markets/pool.rs#L62) | Borrow the pool’s parameters, reserves and share supply. |

**Conversions and other implementations**

- [`impl<T> Deref for Entry<T>`](../../../stellar-colibri/src/ledger/entry.rs#L27)

## Struct LedgerEntries

Typed single and batched ledger reads over a shared RPC transport.

`pub struct LedgerEntries` · [Source](../../../stellar-colibri/src/ledger/mod.rs#L16)

| Method | Behavior |
| --- | --- |
| [`pub async fn contract_code_for(&self, contract: &ContractId) -> Result<Entry<ContractCodeEntry>>`](../../../stellar-colibri/src/ledger/executable.rs#L19) | Resolve the current executable, then require its contract code entry. |
| [`pub async fn resolve_contract_executable(&self, id: &ContractId) -> Result<ResolvedContractExecutable>`](../../../stellar-colibri/src/ledger/executable.rs#L34) | Resolve direct Wasm, Stellar Asset and owner/tag-backed executables. Two separate observations are retained when the reference requires a second read. |
| [`pub async fn resolve_external_reference(&self, reference: ContractExecutableExternalRef) -> Result<ResolvedContractExecutable>`](../../../stellar-colibri/src/ledger/executable.rs#L66) | Read a persistent owner and tag reference and require an exact 32-byte code hash. |
| [`pub fn new(network: &NetworkConfig) -> Result<Self>`](../../../stellar-colibri/src/ledger/mod.rs#L64) | Create a ledger reader from a configuration with an RPC URL. |
| [`pub fn from_rpc(rpc: RpcClient) -> Self`](../../../stellar-colibri/src/ledger/mod.rs#L71) | Bind the reader to an existing transport or replay client. |
| [`pub fn rpc(&self) -> &RpcClient`](../../../stellar-colibri/src/ledger/mod.rs#L75) | Borrow the underlying RPC client. |
| [`pub async fn query_many(&self, keys: &[LedgerKey]) -> Result<QueryResult>`](../../../stellar-colibri/src/ledger/mod.rs#L80) | Query in the given order. A missing key yields None in its original position. Repeated keys are transmitted once. |
| [`pub async fn get_many(&self, keys: &[LedgerKey]) -> Result<Vec<Option<Entry>>>`](../../../stellar-colibri/src/ledger/mod.rs#L95) | Read heterogeneous keys, restoring both duplicates and absent positions. |
| [`pub async fn get<K: TypedLedgerKey>(&self, key: K) -> Result<Option<Entry<K::Value>>>`](../../../stellar-colibri/src/ledger/mod.rs#L99) | Read a typed key and distinguish a missing entry from an RPC failure. |
| [`pub async fn require<K: TypedLedgerKey>(&self, key: K) -> Result<Entry<K::Value>>`](../../../stellar-colibri/src/ledger/mod.rs#L109) | Read a typed key or return `LDE_009` with the missing key. |
| [`pub async fn account(&self, id: &AccountId) -> Result<Entry<AccountEntry>>`](../../../stellar-colibri/src/ledger/mod.rs#L121) | Require the current account entry, including sequence and balance. |
| [`pub async fn trustline(&self, id: &AccountId, asset: TrustLineAsset) -> Result<Entry<TrustLineEntry>>`](../../../stellar-colibri/src/ledger/mod.rs#L125) | Require a specific holding on a trustor account. |
| [`pub async fn offer(&self, id: &AccountId, offer_id: i64) -> Result<Entry<OfferEntry>>`](../../../stellar-colibri/src/ledger/mod.rs#L133) | Require an offer owned by the specified seller. |
| [`pub async fn data(&self, id: &AccountId, name: impl AsRef<[u8]>) -> Result<Entry<DataEntry>>`](../../../stellar-colibri/src/ledger/mod.rs#L137) | Require a named account data entry. |
| [`pub async fn claimable_balance(&self, id: &ClaimableBalanceId) -> Result<Entry<ClaimableBalanceEntry>>`](../../../stellar-colibri/src/ledger/mod.rs#L141) | Require an outstanding claimable balance by ID. |
| [`pub async fn liquidity_pool(&self, id: &PoolId) -> Result<Entry<LiquidityPoolEntry>>`](../../../stellar-colibri/src/ledger/mod.rs#L148) | Require pool state by its pool ID. |
| [`pub async fn contract_data(&self, id: &ContractId, key: ScVal, durability: ContractDataDurability) -> Result<Entry<ContractDataEntry>>`](../../../stellar-colibri/src/ledger/mod.rs#L152) | Require a storage entry with matching contract, key and durability. |
| [`pub async fn contract_instance(&self, id: &ContractId) -> Result<Entry<ContractDataEntry>>`](../../../stellar-colibri/src/ledger/mod.rs#L161) | Read and validate the persistent contract instance. |
| [`pub async fn contract_code(&self, hash: Hash) -> Result<Entry<ContractCodeEntry>>`](../../../stellar-colibri/src/ledger/mod.rs#L167) | Require the Wasm ledger entry at a content hash. |
| [`pub async fn config_setting(&self, id: ConfigSettingId) -> Result<Entry<ConfigSettingEntry>>`](../../../stellar-colibri/src/ledger/mod.rs#L171) | Require a configuration setting by its protocol identifier. |

## Struct Observation

A read records both when it happened and when the value last changed.

`pub struct Observation` · [Source](../../../stellar-colibri/src/ledger/entry.rs#L8)

| Public field | Behavior |
| --- | --- |
| [`observed_at_ledger: u32`](../../../stellar-colibri/src/ledger/entry.rs#L10) | Latest ledger reported by the RPC serving this read. |
| [`last_modified_ledger_seq: Option<u32>`](../../../stellar-colibri/src/ledger/entry.rs#L12) | Ledger of the most recent modification, if supplied. |
| [`live_until_ledger_seq: Option<u32>`](../../../stellar-colibri/src/ledger/entry.rs#L14) | Last live ledger reported for an expiring entry. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/ledger/entry.rs#L6) | Write the value through a Serde serializer. |

## Struct QueryResult

Results in caller order, including missing keys, plus the observed ledger.

`pub struct QueryResult` · [Source](../../../stellar-colibri/src/ledger/mod.rs#L21)

| Public field | Behavior |
| --- | --- |
| [`entries: Vec<Option<Entry>>`](../../../stellar-colibri/src/ledger/mod.rs#L23) | One optional result for each requested position. |
| [`latest_ledger: u32`](../../../stellar-colibri/src/ledger/mod.rs#L25) | Server’s latest ledger, or zero for an empty local request. |

## Struct ResolvedContractExecutable

Resolution of a direct, built-in or externally referenced contract executable.

`pub struct ResolvedContractExecutable` · [Source](../../../stellar-colibri/src/ledger/executable.rs#L4)

| Public field | Behavior |
| --- | --- |
| [`contract_id: Option<ContractId>`](../../../stellar-colibri/src/ledger/executable.rs#L6) | Deployed instance being inspected, absent for a standalone owner and tag. |
| [`executable: ContractExecutable`](../../../stellar-colibri/src/ledger/executable.rs#L8) | Original executable, retaining its external reference if present. |
| [`resolved_wasm_hash: Option<Hash>`](../../../stellar-colibri/src/ledger/executable.rs#L10) | Content hash of the resolved Wasm. Built-in asset contracts have no Wasm. |
| [`instance: Option<Observation>`](../../../stellar-colibri/src/ledger/executable.rs#L12) | Ledger observation for the deployed instance. |
| [`reference: Option<Observation>`](../../../stellar-colibri/src/ledger/executable.rs#L14) | Independent observation for the owner’s executable tag, when resolved. |

## Struct TrustlineFlagsView

Trustline permissions decoded from the original flag word.

`pub struct TrustlineFlagsView` · [Source](../../../stellar-colibri/src/ledger/entry.rs#L154)

| Public field | Behavior |
| --- | --- |
| [`value: u32`](../../../stellar-colibri/src/ledger/entry.rs#L156) | Complete integer bitmask. |
| [`authorized: bool`](../../../stellar-colibri/src/ledger/entry.rs#L158) | Whether this holding can participate in ordinary transfers. |
| [`authorized_to_maintain_liabilities: bool`](../../../stellar-colibri/src/ledger/entry.rs#L160) | Whether the line can maintain existing liabilities. |
| [`clawback_enabled: bool`](../../../stellar-colibri/src/ledger/entry.rs#L162) | Whether the issuer can claw back this balance. |

**Conversions and other implementations**

- [`impl From<u32> for TrustlineFlagsView`](../../../stellar-colibri/src/ledger/entry.rs#L164)

## Trait TypedLedgerKey

Passing a specific XDR key preserves its exact value type in single reads. Use the `LedgerKey` enum for heterogeneous batches.

`pub trait TypedLedgerKey: Into<LedgerKey>` · [Source](../../../stellar-colibri/src/ledger/entry.rs#L63)

| Associated item | Behavior |
| --- | --- |
| [`type Value`](../../../stellar-colibri/src/ledger/entry.rs#L65) | XDR entry type associated with this key. |

| Method | Behavior |
| --- | --- |
| [`fn extract(value: LedgerEntryData) -> Result<Self::Value>`](../../../stellar-colibri/src/ledger/entry.rs#L67) | Check the discriminant and extract this key’s data type. |

**Available implementations**

- [`impl TypedLedgerKey for LedgerKey`](../../../stellar-colibri/src/ledger/entry.rs#L69)
- [`impl TypedLedgerKey for LedgerKeyAccount`](../../../stellar-colibri/src/ledger/entry.rs#L89)
- [`impl TypedLedgerKey for LedgerKeyClaimableBalance`](../../../stellar-colibri/src/ledger/entry.rs#L93)
- [`impl TypedLedgerKey for LedgerKeyConfigSetting`](../../../stellar-colibri/src/ledger/entry.rs#L101)
- [`impl TypedLedgerKey for LedgerKeyContractCode`](../../../stellar-colibri/src/ledger/entry.rs#L100)
- [`impl TypedLedgerKey for LedgerKeyContractData`](../../../stellar-colibri/src/ledger/entry.rs#L99)
- [`impl TypedLedgerKey for LedgerKeyData`](../../../stellar-colibri/src/ledger/entry.rs#L92)
- [`impl TypedLedgerKey for LedgerKeyLiquidityPool`](../../../stellar-colibri/src/ledger/entry.rs#L98)
- [`impl TypedLedgerKey for LedgerKeyOffer`](../../../stellar-colibri/src/ledger/entry.rs#L91)
- [`impl TypedLedgerKey for LedgerKeyTrustLine`](../../../stellar-colibri/src/ledger/entry.rs#L90)
- [`impl TypedLedgerKey for LedgerKeyTtl`](../../../stellar-colibri/src/ledger/entry.rs#L102)
