# stellar_colibri::asset

[API reference](../README.md) · [Classic assets, trustlines and token contracts](../../guides/assets.md)

Classic assets, the canonical SEP-11 wire representation, SEP-41 tokens and the built-in Stellar Asset Contract (SAC).

## On this page

**Struct** [`ClassicInvocation`](#struct-classicinvocation) · [`Sep41TokenContract`](#struct-sep41tokencontract) · [`StellarAsset`](#struct-stellarasset) · [`StellarAssetContract`](#struct-stellarassetcontract) · [`TokenInvocation`](#struct-tokeninvocation) · [`TrustlineFlags`](#struct-trustlineflags)

**Enum** [`SacMethod`](#enum-sacmethod) · [`TokenMethod`](#enum-tokenmethod)

**Trait** [`ClassicAmount`](#trait-classicamount)

**Function** [`asset_code`](#function-asset_code) · [`asset_from_instance`](#function-asset_from_instance) · [`asset_issuer`](#function-asset_issuer) · [`canonical`](#function-canonical) · [`canonical_from_parts`](#function-canonical_from_parts) · [`change_trust_asset`](#function-change_trust_asset) · [`create_stellar_asset_contract`](#function-create_stellar_asset_contract) · [`decode_token_value`](#function-decode_token_value) · [`is_canonical`](#function-is_canonical) · [`is_canonical_value`](#function-is_canonical_value) · [`is_native_canonical`](#function-is_native_canonical) · [`issued_asset`](#function-issued_asset) · [`parse_asset_xdr`](#function-parse_asset_xdr) · [`parse_canonical`](#function-parse_canonical) · [`parse_change_trust_asset`](#function-parse_change_trust_asset) · [`parse_change_trust_asset_xdr`](#function-parse_change_trust_asset_xdr) · [`parse_trustline_asset`](#function-parse_trustline_asset) · [`parse_trustline_asset_xdr`](#function-parse_trustline_asset_xdr) · [`trustline_asset`](#function-trustline_asset)

## Function asset_code

Return `XLM` or the issued asset code without XDR padding.

`pub fn asset_code(asset: &Asset) -> String` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L28)

## Function asset_from_instance

Require a Stellar Asset executable and parse its canonical name from instance storage.

`pub fn asset_from_instance(instance: &ScContractInstance) -> Result<Asset>` · [Source](../../../stellar-colibri/src/asset/sac.rs#L101)

## Function asset_issuer

Return the issuing account for either credit asset variant.

`pub fn asset_issuer(asset: &Asset) -> Option<&AccountId>` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L36)

## Function canonical

Format a Stellar asset using SEP-11.

`pub fn canonical(asset: &Asset) -> String` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L82)

## Function canonical_from_parts

Validate and combine an asset code and optional issuer. Native XLM needs no issuer.

`pub fn canonical_from_parts(code: &str, issuer: Option<&str>) -> Result<String>` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L89)

## Function change_trust_asset

Convert a protocol asset to the change-trust operation type.

`pub fn change_trust_asset(asset: &Asset) -> ChangeTrustAsset` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L52)

## Trait ClassicAmount

Use decimal strings or a previously validated amount. Integers must use `Amount::from_stroops` explicitly to make their scale unambiguous.

`pub trait ClassicAmount` · [Source](../../../stellar-colibri/src/asset/classic.rs#L57)

| Method | Behavior |
| --- | --- |
| [`fn amount(self) -> Result<Amount>`](../../../stellar-colibri/src/asset/classic.rs#L59) | Convert a validated amount or decimal string to classic asset units. |

**Available implementations**

- [`impl ClassicAmount for &str`](../../../stellar-colibri/src/asset/classic.rs#L66)
- [`impl ClassicAmount for Amount`](../../../stellar-colibri/src/asset/classic.rs#L61)
- [`impl ClassicAmount for String`](../../../stellar-colibri/src/asset/classic.rs#L71)

## Struct ClassicInvocation

An optional operation source is independent from the envelope payer.

`pub struct ClassicInvocation` · [Source](../../../stellar-colibri/src/asset/classic.rs#L11)

| Public field | Behavior |
| --- | --- |
| [`config: TransactionConfig`](../../../stellar-colibri/src/asset/classic.rs#L13) | Transaction source, credentials and submission policy. |
| [`source: Option<MuxedAccount>`](../../../stellar-colibri/src/asset/classic.rs#L15) | Optional operation source, independent of the transaction source. |

| Method | Behavior |
| --- | --- |
| [`pub fn source(&self) -> &MuxedAccount`](../../../stellar-colibri/src/asset/classic.rs#L36) | Borrow the operation source or fall back to the configured transaction source. |
| [`pub fn operation(self, body: OperationBody) -> TransactionInput`](../../../stellar-colibri/src/asset/classic.rs#L41) | Bind the effective operation source before a channel plugin can change the transaction source. |

**Conversions and other implementations**

- [`impl From<TransactionConfig> for ClassicInvocation`](../../../stellar-colibri/src/asset/classic.rs#L17)

## Function create_stellar_asset_contract

Build the host operation for deploying the deterministic asset contract.

`pub fn create_stellar_asset_contract(asset: Asset) -> Operation` · [Source](../../../stellar-colibri/src/asset/sac.rs#L132)

## Function decode_token_value

Decode a typed token return value and specialize missing-result errors for the requested interface.

`pub fn decode_token_value<T: SorobanValue>(result: Result<ScVal>, method: &str, missing: ErrorCode) -> Result<T>` · [Source](../../../stellar-colibri/src/asset/token.rs#L345)

## Function is_canonical

Validate a complete native or issued SEP-11 asset string.

`pub fn is_canonical(text: &str) -> bool` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L68)

## Function is_canonical_value

Validate a canonical asset passed through a JSON interface.

`pub fn is_canonical_value(value: &Value) -> bool` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L64)

## Function is_native_canonical

Recognize exactly the SEP-11 literal `native`.

`pub fn is_native_canonical(text: &str) -> bool` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L60)

## Function issued_asset

Construct an issued asset. XLM with an issuer is an issued token.

`pub fn issued_asset(code: &str, issuer: AccountId) -> Result<Asset>` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L4)

## Function parse_asset_xdr

Decode binary asset XDR and return its canonical representation.

`pub fn parse_asset_xdr(bytes: &[u8]) -> Result<String>` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L118)

## Function parse_canonical

Parse `native` or `CODE:ISSUER` and check the code and account encoding.

`pub fn parse_canonical(text: &str) -> Result<Asset>` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L72)

## Function parse_change_trust_asset

Format change-trust assets, retaining pool parameters as hexadecimal XDR.

`pub fn parse_change_trust_asset(asset: &ChangeTrustAsset) -> Result<String>` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L107)

## Function parse_change_trust_asset_xdr

Decode change-trust asset XDR including complete liquidity pool parameters.

`pub fn parse_change_trust_asset_xdr(bytes: &[u8]) -> Result<String>` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L124)

## Function parse_trustline_asset

Classic trustlines use a pool StrKey, whereas change-trust operations carry the complete parameters in canonical XDR.

`pub fn parse_trustline_asset(asset: &TrustLineAsset) -> String` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L98)

## Function parse_trustline_asset_xdr

Decode trustline asset XDR, using the pool StrKey for shares.

`pub fn parse_trustline_asset_xdr(bytes: &[u8]) -> Result<String>` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L132)

## Enum SacMethod

Named functions on the built-in Stellar Asset Contract, including SEP-41 functions and its privileged administrative operations.

`#[repr(u8)] pub enum SacMethod` · [Source](../../../stellar-colibri/src/asset/sac.rs#L9)

| Variant and payload | Behavior |
| --- | --- |
| [`Decimals = 0`](../../../stellar-colibri/src/asset/sac.rs#L11) | Read token precision. |
| [`Name = 1`](../../../stellar-colibri/src/asset/sac.rs#L13) | Read the canonical asset name. |
| [`Symbol = 2`](../../../stellar-colibri/src/asset/sac.rs#L15) | Read the token symbol. |
| [`Allowance = 3`](../../../stellar-colibri/src/asset/sac.rs#L17) | Inspect a spending allowance. |
| [`Approve = 4`](../../../stellar-colibri/src/asset/sac.rs#L19) | Authorize an allowance until a ledger. |
| [`Balance = 5`](../../../stellar-colibri/src/asset/sac.rs#L21) | Read the balance in integer units. |
| [`Authorized = 6`](../../../stellar-colibri/src/asset/sac.rs#L23) | Check permission to hold or transfer the asset. |
| [`Trust = 7`](../../../stellar-colibri/src/asset/sac.rs#L25) | Establish trust for an address. |
| [`Transfer = 8`](../../../stellar-colibri/src/asset/sac.rs#L27) | Move units directly from an owner. |
| [`TransferFrom = 9`](../../../stellar-colibri/src/asset/sac.rs#L29) | Spend from an owner’s allowance. |
| [`Burn = 10`](../../../stellar-colibri/src/asset/sac.rs#L31) | Destroy the caller’s units. |
| [`BurnFrom = 11`](../../../stellar-colibri/src/asset/sac.rs#L33) | Burn units using an allowance. |
| [`SetAdmin = 12`](../../../stellar-colibri/src/asset/sac.rs#L35) | Replace the administrator. |
| [`Admin = 13`](../../../stellar-colibri/src/asset/sac.rs#L37) | Read the administrator. |
| [`SetAuthorized = 14`](../../../stellar-colibri/src/asset/sac.rs#L39) | Change an address’s authorization. |
| [`Mint = 15`](../../../stellar-colibri/src/asset/sac.rs#L41) | Issue units to a recipient. |
| [`Clawback = 16`](../../../stellar-colibri/src/asset/sac.rs#L43) | Reclaim units from a holder. |

| Method | Behavior |
| --- | --- |
| [`pub const fn name(self) -> &'static str`](../../../stellar-colibri/src/asset/sac.rs#L48) | The case-sensitive ABI symbol used for invocation. |

## Struct Sep41TokenContract

An unprivileged token interface. Use `contract` for extensions and for customizing either pipeline. The cache is restricted to descriptive reads.

`pub struct Sep41TokenContract` · [Source](../../../stellar-colibri/src/asset/token.rs#L162)

| Method | Behavior |
| --- | --- |
| [`pub fn new(client: Client, id: ContractId) -> Self`](../../../stellar-colibri/src/asset/token.rs#L173) | Bind the standard methods to an address without loading a contract spec. |
| [`pub fn contract(&self) -> &Contract`](../../../stellar-colibri/src/asset/token.rs#L188) | Access the underlying contract for nonstandard methods and inspection. |
| [`pub fn id(&self) -> &ContractId`](../../../stellar-colibri/src/asset/token.rs#L192) | Borrow the deployed token address. |
| [`pub fn with_cache(self, policy: MemoizePolicy) -> Self`](../../../stellar-colibri/src/asset/token.rs#L197) | Replace the name, symbol and precision caches with the supplied policy. |
| [`pub async fn clear_cache(&self)`](../../../stellar-colibri/src/asset/token.rs#L206) | Invalidate all three cached token description fields. |
| [`pub fn read_pipe(&mut self) -> &mut ReadFromContractPipeline`](../../../stellar-colibri/src/asset/token.rs#L212) | Customize the simulation-only pipeline. |
| [`pub fn invoke_pipe(&mut self) -> &mut InvokeContractPipeline`](../../../stellar-colibri/src/asset/token.rs#L216) | Customize the signed invocation pipeline. |
| [`pub fn call(&self, method: TokenMethod, args: Vec<ScVal>) -> Result<ContractCall>`](../../../stellar-colibri/src/asset/token.rs#L233) | Low-level access to every standard method, including the XDR arguments. |
| [`pub async fn name(&self) -> Result<String>`](../../../stellar-colibri/src/asset/token.rs#L237) | Read the token’s descriptive name using the configured cache policy. |
| [`pub async fn symbol(&self) -> Result<String>`](../../../stellar-colibri/src/asset/token.rs#L244) | Read the token symbol using the configured cache policy. |
| [`pub async fn decimals(&self) -> Result<u32>`](../../../stellar-colibri/src/asset/token.rs#L251) | Read the number of decimal places used to display integer balances. |
| [`pub async fn allowance(&self, from: &ScAddress, spender: &ScAddress) -> Result<i128>`](../../../stellar-colibri/src/asset/token.rs#L258) | Simulate the remaining amount a spender may use for an owner. |
| [`pub async fn balance(&self, id: &ScAddress) -> Result<i128>`](../../../stellar-colibri/src/asset/token.rs#L264) | Read the balance in integer units without caching it. |
| [`pub async fn approve(&self, from: &ScAddress, spender: &ScAddress, amount: i128, live_until_ledger: u32, params: impl Into<TokenInvocation>) -> Result<Submission>`](../../../stellar-colibri/src/asset/token.rs#L270) | Set an allowance in integer units with an absolute expiration ledger. |
| [`pub async fn transfer(&self, from: &ScAddress, to: &ScAddress, amount: i128, params: impl Into<TokenInvocation>) -> Result<Submission>`](../../../stellar-colibri/src/asset/token.rs#L290) | Transfer integer units directly between addresses. |
| [`pub async fn transfer_from(&self, spender: &ScAddress, from: &ScAddress, to: &ScAddress, amount: i128, params: impl Into<TokenInvocation>) -> Result<Submission>`](../../../stellar-colibri/src/asset/token.rs#L304) | Use a spender’s allowance to transfer the owner’s units. |
| [`pub async fn burn(&self, from: &ScAddress, amount: i128, params: impl Into<TokenInvocation>) -> Result<Submission>`](../../../stellar-colibri/src/asset/token.rs#L319) | Burn integer units from the given owner. |
| [`pub async fn burn_from(&self, spender: &ScAddress, from: &ScAddress, amount: i128, params: impl Into<TokenInvocation>) -> Result<Submission>`](../../../stellar-colibri/src/asset/token.rs#L329) | Use the spender’s allowance to burn the owner’s units. |

## Struct StellarAsset

A native or issued asset with typed ledger reads and classic operations.

`pub struct StellarAsset` · [Source](../../../stellar-colibri/src/asset/classic.rs#L125)

| Public field | Behavior |
| --- | --- |
| [`transaction_pipe: ClassicTransactionPipeline`](../../../stellar-colibri/src/asset/classic.rs#L127) | Customizable submission pipeline shared by the asset’s native operations. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(client: Client, code: &str, issuer: &str) -> Result<Self>`](../../../stellar-colibri/src/asset/classic.rs#L159) | Construct an issued asset from its code and issuer or use `XLM` with `native`. |
| [`pub fn from_asset(client: Client, asset: Asset) -> Self`](../../../stellar-colibri/src/asset/classic.rs#L170) | Reuse an existing client and an already decoded XDR asset. |
| [`pub fn from_network(network: NetworkConfig, asset: Asset) -> Result<Self>`](../../../stellar-colibri/src/asset/classic.rs#L178) | Create an RPC client and bind the supplied asset. |
| [`pub fn native_xlm(client: Client) -> Self`](../../../stellar-colibri/src/asset/classic.rs#L187) | Construct the network’s native asset client. |
| [`pub fn from_canonical(client: Client, text: &str) -> Result<Self>`](../../../stellar-colibri/src/asset/classic.rs#L191) | Parse a SEP-11 asset and bind it to this client. |
| [`pub fn with_plugin(self, plugin: impl TransactionPlugin + 'static) -> Self`](../../../stellar-colibri/src/asset/classic.rs#L196) | Attach a transaction plugin to this asset’s submission pipeline. |
| [`pub fn client(&self) -> &Client`](../../../stellar-colibri/src/asset/classic.rs#L201) | Borrow the network client used for ledger reads. |
| [`pub fn asset(&self) -> &Asset`](../../../stellar-colibri/src/asset/classic.rs#L205) | Borrow the underlying XDR asset. |
| [`pub fn is_native(&self) -> bool`](../../../stellar-colibri/src/asset/classic.rs#L209) | Whether this asset is native XLM. |
| [`pub fn code(&self) -> String`](../../../stellar-colibri/src/asset/classic.rs#L213) | Return the unpadded code or `XLM` for the native asset. |
| [`pub fn symbol(&self) -> String`](../../../stellar-colibri/src/asset/classic.rs#L217) | The classic asset code, exposed under the token metadata name. |
| [`pub fn issuer(&self) -> Option<&AccountId>`](../../../stellar-colibri/src/asset/classic.rs#L221) | Borrow the issuing account. Native XLM has no issuer. |
| [`pub fn decimals(&self) -> u32`](../../../stellar-colibri/src/asset/classic.rs#L228) | Classic assets always use seven fractional digits. |
| [`pub fn parse_amount(&self, amount: &str) -> Result<Amount>`](../../../stellar-colibri/src/asset/classic.rs#L232) | Parse a nonnegative classic decimal amount with checked precision. |
| [`pub fn format_amount(&self, amount: Amount) -> String`](../../../stellar-colibri/src/asset/classic.rs#L236) | Render a classic amount without insignificant trailing zeros. |
| [`pub fn to_contract(&self) -> Result<StellarAssetContract>`](../../../stellar-colibri/src/asset/classic.rs#L240) | Derive this asset’s contract client on the same network without deploying it. |
| [`pub async fn get_issuer(&self) -> Result<Option<Entry<AccountEntry>>>`](../../../stellar-colibri/src/asset/classic.rs#L245) | Read the issuer’s account or return `None` for XLM. |
| [`pub async fn get_trustline(&self, id: &AccountId) -> Result<Option<Entry<TrustLineEntry>>>`](../../../stellar-colibri/src/asset/classic.rs#L257) | Look up an optional trustline. XLM is held directly on the account. |
| [`pub async fn balance(&self, id: &AccountId) -> Result<i64>`](../../../stellar-colibri/src/asset/classic.rs#L288) | Returns integer stroops, including the account reserve. |
| [`pub async fn authorized(&self, id: &AccountId) -> Result<bool>`](../../../stellar-colibri/src/asset/classic.rs#L293) | Check the trustline’s transfer permission or confirm that the native account exists. |
| [`pub fn change_trust_operation(&self, limit: impl ClassicAmount, source: Option<MuxedAccount>) -> Result<Operation>`](../../../stellar-colibri/src/asset/classic.rs#L305) | Build one trustline operation for a batch or a sponsored reserve. Omit the operation source to inherit the transaction source. |
| [`pub async fn change_trust(&self, limit: impl ClassicAmount, params: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/asset/classic.rs#L323) | Submit a trustline limit change. A zero limit requests removal. |
| [`pub fn transfer_operation(&self, to: impl Into<MuxedAccount>, amount: impl ClassicAmount, source: Option<MuxedAccount>) -> Result<Operation>`](../../../stellar-colibri/src/asset/classic.rs#L353) | Build a payment without submitting it. A muxed destination and source retain their independent IDs in the resulting XDR. The display amount is converted to integer stroops. Pass `None` to inherit the transaction source. An explicit operation source can require an extra signature. Build operations first to include several payments in a batch. Use `Self::transfer` when the payment should be submitted immediately. |
| [`pub async fn transfer(&self, to: impl Into<MuxedAccount>, amount: impl ClassicAmount, params: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/asset/classic.rs#L371) | Send a native or issued asset to a G or M destination. |
| [`pub async fn mint(&self, to: impl Into<MuxedAccount>, amount: impl ClassicAmount, config: TransactionConfig) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/asset/classic.rs#L381) | Issue credit with the asset issuer as operation source. |
| [`pub async fn burn(&self, amount: impl ClassicAmount, params: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/asset/classic.rs#L392) | Return credit to the issuing account, reducing outstanding supply. |
| [`pub async fn set_trust_line_flags(&self, trustor: &AccountId, flags: TrustlineFlags, params: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/asset/classic.rs#L401) | Submit a set-trustline-flags operation as the issuer or selected operation source. |
| [`pub async fn set_authorized(&self, id: &AccountId, authorize: bool, config: TransactionConfig) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/asset/classic.rs#L420) | Grant ordinary transfer permission or revoke it while preserving existing liability permission. |
| [`pub async fn clawback(&self, from: impl Into<MuxedAccount>, amount: impl ClassicAmount, params: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/asset/classic.rs#L447) | Submit an issuer clawback of a positive amount from a holder. |
| [`pub async fn create_claimable_balance(&self, amount: impl ClassicAmount, claimants: Vec<Claimant>, params: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/asset/classic.rs#L463) | Create a claimable balance for the supplied claimant predicates. |

| Trait implementation | Behavior |
| --- | --- |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri/src/asset/classic.rs#L132) | Format the value with the standard Rust display formatter. |

## Struct StellarAssetContract

Standard SEP-41 operations plus the privileged Stellar Asset Contract interface.

`pub struct StellarAssetContract` · [Source](../../../stellar-colibri/src/asset/sac.rs#L74)

| Method | Behavior |
| --- | --- |
| [`pub fn native_xlm(client: Client) -> Result<Self>`](../../../stellar-colibri/src/asset/sac.rs#L147) | Derive the native XLM contract on this network. |
| [`pub fn new(client: Client, code: &str, issuer: &str) -> Result<Self>`](../../../stellar-colibri/src/asset/sac.rs#L151) | Derive a contract from an asset code and issuer, using `native` for XLM. |
| [`pub fn from_asset(client: Client, asset: Asset) -> Result<Self>`](../../../stellar-colibri/src/asset/sac.rs#L165) | Derive a deterministic contract ID from the client’s passphrase and decoded asset. |
| [`pub async fn from_contract_id(client: Client, id: &ContractId) -> Result<Self>`](../../../stellar-colibri/src/asset/sac.rs#L176) | Resolve the asset from the instance, ignoring the mutable administrator. Verify the network-bound ID before publishing the binding. |
| [`pub fn asset(&self) -> &Asset`](../../../stellar-colibri/src/asset/sac.rs#L195) | Borrow the associated classic asset. |
| [`pub fn code(&self) -> String`](../../../stellar-colibri/src/asset/sac.rs#L199) | Read its classic code without a contract invocation. |
| [`pub fn issuer(&self) -> Option<&AccountId>`](../../../stellar-colibri/src/asset/sac.rs#L203) | Account that issued this asset, absent for XLM. |
| [`pub fn is_native_xlm(&self) -> bool`](../../../stellar-colibri/src/asset/sac.rs#L207) | Whether the contract represents native XLM. |
| [`pub fn footprint(&self) -> LedgerKeyContractData`](../../../stellar-colibri/src/asset/sac.rs#L211) | Ledger key for the contract’s persistent instance data. |
| [`pub async fn instance(&self) -> Result<Entry<ContractDataEntry>>`](../../../stellar-colibri/src/asset/sac.rs#L215) | Require a deployed contract instance and its ledger observation. |
| [`pub fn with_cache(self, policy: MemoizePolicy) -> Self`](../../../stellar-colibri/src/asset/sac.rs#L220) | Replace the cache for descriptive reads such as symbol and decimals. |
| [`pub fn read_pipe(&mut self) -> &mut ReadFromContractPipeline`](../../../stellar-colibri/src/asset/sac.rs#L225) | Customize the simulation-only pipeline of the underlying token. |
| [`pub fn invoke_pipe(&mut self) -> &mut InvokeContractPipeline`](../../../stellar-colibri/src/asset/sac.rs#L229) | Customize the signed transaction pipeline of the underlying token. |
| [`pub async fn deploy(&self, config: TransactionConfig) -> Result<()>`](../../../stellar-colibri/src/asset/sac.rs#L233) | Idempotent only for an already-existing SAC with the expected ID. |
| [`pub async fn authorized(&self, id: &ScAddress) -> Result<bool>`](../../../stellar-colibri/src/asset/sac.rs#L252) | Query whether this address is authorized. |
| [`pub async fn admin(&self) -> Result<ScAddress>`](../../../stellar-colibri/src/asset/sac.rs#L257) | Read the current contract administrator. |
| [`pub async fn trust(&self, address: &ScAddress, params: impl Into<TokenInvocation>) -> Result<Submission>`](../../../stellar-colibri/src/asset/sac.rs#L271) | Request trust for an address through the contract. |
| [`pub async fn set_admin(&self, new_admin: &ScAddress, params: impl Into<TokenInvocation>) -> Result<Submission>`](../../../stellar-colibri/src/asset/sac.rs#L283) | Submit a change of administrator. |
| [`pub async fn set_authorized(&self, id: &ScAddress, authorize: bool, params: impl Into<TokenInvocation>) -> Result<Submission>`](../../../stellar-colibri/src/asset/sac.rs#L295) | Submit an authorization change for a holder. |
| [`pub async fn mint(&self, to: &ScAddress, amount: i128, params: impl Into<TokenInvocation>) -> Result<Submission>`](../../../stellar-colibri/src/asset/sac.rs#L312) | Submit an administrative mint denominated in integer token units. |
| [`pub async fn clawback(&self, from: &ScAddress, amount: i128, params: impl Into<TokenInvocation>) -> Result<Submission>`](../../../stellar-colibri/src/asset/sac.rs#L325) | Submit an administrative clawback denominated in integer token units. |

**Conversions and other implementations**

- [`impl Deref for StellarAssetContract`](../../../stellar-colibri/src/asset/sac.rs#L78)

## Struct TokenInvocation

Pass a normal transaction configuration or supply pre-existing Soroban authorizations (for example, from an interactive wallet) as well.

`pub struct TokenInvocation` · [Source](../../../stellar-colibri/src/asset/token.rs#L5)

| Public field | Behavior |
| --- | --- |
| [`config: TransactionConfig`](../../../stellar-colibri/src/asset/token.rs#L7) | Signers, resource settings and submission options. |
| [`auth: VecM<SorobanAuthorizationEntry>`](../../../stellar-colibri/src/asset/token.rs#L9) | Preexisting authorization entries for the host function. |

**Conversions and other implementations**

- [`impl From<TransactionConfig> for TokenInvocation`](../../../stellar-colibri/src/asset/token.rs#L11)

## Enum TokenMethod

Standard SEP-41 method identifiers with their original contract names.

`pub enum TokenMethod` · [Source](../../../stellar-colibri/src/asset/token.rs#L27)

| Variant and payload | Behavior |
| --- | --- |
| [`Allowance`](../../../stellar-colibri/src/asset/token.rs#L29) | Query a spender’s remaining allowance. |
| [`Approve`](../../../stellar-colibri/src/asset/token.rs#L31) | Set an allowance and its expiration. |
| [`Balance`](../../../stellar-colibri/src/asset/token.rs#L33) | Read an account or contract balance. |
| [`Transfer`](../../../stellar-colibri/src/asset/token.rs#L35) | Transfer as the owner. |
| [`TransferFrom`](../../../stellar-colibri/src/asset/token.rs#L37) | Transfer as an approved spender. |
| [`Burn`](../../../stellar-colibri/src/asset/token.rs#L39) | Burn the owner’s units. |
| [`BurnFrom`](../../../stellar-colibri/src/asset/token.rs#L41) | Burn as an approved spender. |
| [`Decimals`](../../../stellar-colibri/src/asset/token.rs#L43) | Read the decimal scale. |
| [`Name`](../../../stellar-colibri/src/asset/token.rs#L45) | Read the descriptive token name. |
| [`Symbol`](../../../stellar-colibri/src/asset/token.rs#L47) | Read the token symbol. |

| Method | Behavior |
| --- | --- |
| [`pub const fn name(self) -> &'static str`](../../../stellar-colibri/src/asset/token.rs#L75) | Exact SEP-41 function symbol used in XDR. |
| [`pub fn call(self, id: &ContractId, args: Vec<ScVal>) -> Result<ContractCall>`](../../../stellar-colibri/src/asset/token.rs#L127) | Validate a raw call before submitting or signing, including each argument's error code. |

## Function trustline_asset

Convert a protocol asset to the corresponding trustline discriminant.

`pub fn trustline_asset(asset: &Asset) -> TrustLineAsset` · [Source](../../../stellar-colibri/src/asset/sep11.rs#L44)

## Struct TrustlineFlags

Requested trustline flag changes. Leave a field unset to preserve its current bit.

`pub struct TrustlineFlags` · [Source](../../../stellar-colibri/src/asset/classic.rs#L86)

[Default implementation](../../../stellar-colibri/src/asset/classic.rs#L85).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`authorized: Option<bool>`](../../../stellar-colibri/src/asset/classic.rs#L88) | `None` | Allow ordinary transfers on this trustline. |
| [`maintain_liabilities: Option<bool>`](../../../stellar-colibri/src/asset/classic.rs#L90) | `None` | Allow outstanding liabilities to be maintained without full authorization. |
| [`clawback_enabled: Option<bool>`](../../../stellar-colibri/src/asset/classic.rs#L92) | `None` | Select the trustline clawback flag, subject to the issuer’s ledger permissions. |

| Method | Behavior |
| --- | --- |
| [`pub fn masks(self) -> Result<(u32, u32)>`](../../../stellar-colibri/src/asset/classic.rs#L97) | Return the set and clear bitmasks, rejecting simultaneous full and limited authorization. |
