# stellar_colibri::ledger::keys

[API reference](../README.md) · [Read current state and expiration ledgers](../../guides/ledger.md)

Typed builders and fallible adapters for user-supplied IDs.

## On this page

**Function** [`account`](#function-account) · [`claimable_balance`](#function-claimable_balance) · [`config_setting`](#function-config_setting) · [`contract_code`](#function-contract_code) · [`contract_data`](#function-contract_data) · [`contract_instance`](#function-contract_instance) · [`data`](#function-data) · [`external_reference`](#function-external_reference) · [`hash_bytes`](#function-hash_bytes) · [`hash_ledger_key`](#function-hash_ledger_key) · [`liquidity_pool`](#function-liquidity_pool) · [`offer`](#function-offer) · [`parse_account`](#function-parse_account) · [`parse_balance`](#function-parse_balance) · [`parse_contract`](#function-parse_contract) · [`parse_hash`](#function-parse_hash) · [`parse_offer_id`](#function-parse_offer_id) · [`parse_pool`](#function-parse_pool) · [`parse_setting`](#function-parse_setting) · [`trustline`](#function-trustline) · [`ttl`](#function-ttl) · [`ttl_from_hash`](#function-ttl_from_hash) · [`ttl_from_strkey`](#function-ttl_from_strkey)

## Function account

Key for a native account entry.

`pub fn account(id: &AccountId) -> LedgerKeyAccount` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L48)

## Function claimable_balance

Key for an outstanding claimable balance.

`pub fn claimable_balance(id: &ClaimableBalanceId) -> LedgerKeyClaimableBalance` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L81)

## Function config_setting

Key for one network configuration setting.

`pub fn config_setting(config_setting_id: ConfigSettingId) -> LedgerKeyConfigSetting` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L117)

## Function contract_code

Key for the code entry identified by its Wasm hash.

`pub fn contract_code(hash: Hash) -> LedgerKeyContractCode` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L113)

## Function contract_data

Key for a contract storage item with explicit durability.

`pub fn contract_data(id: &ContractId, key: ScVal, durability: ContractDataDurability) -> LedgerKeyContractData` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L93)

## Function contract_instance

Persistent storage key of the contract instance itself.

`pub fn contract_instance(id: &ContractId) -> LedgerKeyContractData` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L105)

## Function data

Build an account data key and enforce the XDR name length.

`pub fn data(id: &AccountId, name: impl AsRef<[u8]>) -> Result<LedgerKeyData>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L71)

## Function external_reference

CAP-85 tags are opaque bytes and need not be UTF-8.

`pub fn external_reference(owner: &str, tag: &[u8]) -> Result<ContractExecutableExternalRef>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L144)

## Function hash_bytes

Validate a binary 32-byte hash without rehashing it.

`pub fn hash_bytes(bytes: &[u8]) -> Result<Hash>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L28)

## Function hash_ledger_key

Hash the full XDR ledger key including its discriminant.

`pub fn hash_ledger_key(key: &LedgerKey) -> Result<Hash>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L121)

## Function liquidity_pool

Key for a liquidity pool’s shared state.

`pub fn liquidity_pool(id: &PoolId) -> LedgerKeyLiquidityPool` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L87)

## Function offer

Build an offer key from its seller and validated offer ID.

`pub fn offer(id: &AccountId, offer_id: i64) -> Result<LedgerKeyOffer>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L61)

## Function parse_account

Decode a public account identifier for ledger lookup.

`pub fn parse_account(id: &str) -> Result<AccountId>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L5)

## Function parse_balance

Decode a claimable balance identifier.

`pub fn parse_balance(id: &str) -> Result<ClaimableBalanceId>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L13)

## Function parse_contract

Decode a contract identifier for storage or instance lookup.

`pub fn parse_contract(id: &str) -> Result<ContractId>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L9)

## Function parse_hash

Parse exactly 32 bytes of hexadecimal hash data.

`pub fn parse_hash(text: &str) -> Result<Hash>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L21)

## Function parse_offer_id

Parse a nonnegative decimal offer ID fitting a signed 64-bit integer.

`pub fn parse_offer_id(text: &str) -> Result<i64>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L41)

## Function parse_pool

Decode a liquidity pool identifier.

`pub fn parse_pool(id: &str) -> Result<PoolId>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L17)

## Function parse_setting

Resolve an XDR setting name with or without its `configSetting` prefix.

`pub fn parse_setting(text: &str) -> Result<ConfigSettingId>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L32)

## Function trustline

Key for an account’s issued asset or pool-share holding.

`pub fn trustline(id: &AccountId, asset: TrustLineAsset) -> LedgerKeyTrustLine` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L54)

## Function ttl

Build a TTL key for local metadata decoding. Public RPC rejects direct TTL queries.

`pub fn ttl(key: &LedgerKey) -> Result<LedgerKeyTtl>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L125)

## Function ttl_from_hash

Use an already hashed 32-byte ledger key to build a TTL key.

`pub fn ttl_from_hash(raw: &[u8]) -> Result<LedgerKeyTtl>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L129)

## Function ttl_from_strkey

Build a TTL key from an X-encoded ledger key digest.

`pub fn ttl_from_strkey(value: &str) -> Result<LedgerKeyTtl>` · [Source](../../../stellar-colibri/src/ledger/keys.rs#L135)
