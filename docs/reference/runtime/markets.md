# stellar_colibri::markets

[API reference](../README.md) · [Offers, exact prices and liquidity pools](../../guides/markets.md)

Exact exchange prices, order book operations and constant-product pools.

## On this page

**Type alias** [`PoolAssetAmount`](#type-alias-poolassetamount)

**Struct** [`NativeLiquidityPool`](#struct-nativeliquiditypool) · [`Ownership`](#struct-ownership) · [`PoolPosition`](#struct-poolposition) · [`PoolPriceBounds`](#struct-poolpricebounds) · [`Sdex`](#struct-sdex) · [`StellarPrice`](#struct-stellarprice)

**Trait** [`PriceInput`](#trait-priceinput)

**Function** [`offer_id_from_number`](#function-offer_id_from_number)

**Constant** [`CONSTANT_PRODUCT_FEE`](#constant-constant_product_fee)

## Re-exports

| Also available here | Definition |
| --- | --- |
| `SDEX` | [`stellar_colibri::markets::Sdex`](#struct-sdex) |

## Constant CONSTANT_PRODUCT_FEE

Constant-product swap fee in basis points.

`pub const CONSTANT_PRODUCT_FEE: i32 = 30;` · [Source](../../../stellar-colibri/src/markets/pool.rs#L4)

## Struct NativeLiquidityPool

Constant-product pool with assets in protocol order and a deterministic ID.

`pub struct NativeLiquidityPool` · [Source](../../../stellar-colibri/src/markets/pool.rs#L69)

| Public field | Behavior |
| --- | --- |
| [`transaction_pipe: ClassicTransactionPipeline`](../../../stellar-colibri/src/markets/pool.rs#L73) | Classic pipeline for changes to this pool or its share trustline. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(client: Client, first: Asset, second: Asset) -> Result<Self>`](../../../stellar-colibri/src/markets/pool.rs#L85) | Sort the asset pair, encode its parameters and derive the pool ID. |
| [`pub fn from_network(network: NetworkConfig, a: Asset, b: Asset) -> Result<Self>`](../../../stellar-colibri/src/markets/pool.rs#L107) | Initialize a network client and its canonical pool. |
| [`pub fn with_plugin(self, plugin: impl TransactionPlugin + 'static) -> Self`](../../../stellar-colibri/src/markets/pool.rs#L113) | Add a plugin to the pool’s classic transaction pipeline. |
| [`pub fn pool_id(&self) -> &PoolId`](../../../stellar-colibri/src/markets/pool.rs#L118) | Borrow the pool identifier derived from the canonical parameters. |
| [`pub fn asset_a(&self) -> &Asset`](../../../stellar-colibri/src/markets/pool.rs#L122) | First asset in protocol order, independent of constructor order. |
| [`pub fn asset_b(&self) -> &Asset`](../../../stellar-colibri/src/markets/pool.rs#L126) | Second asset in protocol order. |
| [`pub fn pool_share_asset(&self) -> ChangeTrustAsset`](../../../stellar-colibri/src/markets/pool.rs#L130) | Change-trust representation containing the complete pool parameters. |
| [`pub fn trustline_asset(&self) -> TrustLineAsset`](../../../stellar-colibri/src/markets/pool.rs#L136) | Trustline entry identifier containing the pool ID. |
| [`pub fn price_bounds(&self, base: &Asset, quote: &Asset, minimum: impl PriceInput, maximum: impl PriceInput) -> Result<PoolPriceBounds>`](../../../stellar-colibri/src/markets/pool.rs#L141) | Convert caller-specified quote-per-base bounds to A per B, inverting both endpoints when needed. |
| [`pub async fn get_state(&self) -> Result<Entry<LiquidityPoolEntry>>`](../../../stellar-colibri/src/markets/pool.rs#L166) | Require the pool’s current ledger entry. |
| [`pub async fn get_trustline(&self, id: &AccountId) -> Result<Entry<TrustLineEntry>>`](../../../stellar-colibri/src/markets/pool.rs#L176) | Require an account’s share trustline for this pool. |
| [`pub async fn get_position(&self, account: &AccountId) -> Result<PoolPosition>`](../../../stellar-colibri/src/markets/pool.rs#L185) | Both values are decoded from a single RPC response at one observed ledger. |
| [`pub fn change_trust_operation(&self, limit: impl ClassicAmount, source: Option<MuxedAccount>) -> Result<Operation>`](../../../stellar-colibri/src/markets/pool.rs#L221) | Construct a pool-share trustline operation with the requested limit. |
| [`pub fn deposit_operation(&self, maximum_a: impl ClassicAmount, maximum_b: impl ClassicAmount, bounds: PoolPriceBounds, source: Option<MuxedAccount>) -> Result<Operation>`](../../../stellar-colibri/src/markets/pool.rs#L235) | Construct a deposit with maximum inputs in canonical A and B order. |
| [`pub fn withdraw_operation(&self, amount: impl ClassicAmount, minimum_a: impl ClassicAmount, minimum_b: impl ClassicAmount, source: Option<MuxedAccount>) -> Result<Operation>`](../../../stellar-colibri/src/markets/pool.rs#L272) | Construct a share withdrawal with minimum outputs in A and B order. |
| [`pub async fn change_trust(&self, limit: impl ClassicAmount, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/pool.rs#L308) | Submit a change to the holder’s pool-share trustline. |
| [`pub async fn deposit(&self, maximum_a: impl ClassicAmount, maximum_b: impl ClassicAmount, bounds: PoolPriceBounds, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/pool.rs#L317) | Deposit up to the two input limits within the allowed price interval. |
| [`pub async fn withdraw(&self, amount: impl ClassicAmount, minimum_a: impl ClassicAmount, minimum_b: impl ClassicAmount, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/pool.rs#L331) | Redeem shares subject to minimum amounts of each underlying asset. |
| [`pub async fn deposit_by_asset(&self, maximum: &[PoolAssetAmount<'_>], bounds: PoolPriceBounds, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/pool.rs#L356) | Deposit amounts keyed by asset so caller order is immaterial. |
| [`pub async fn withdraw_by_asset(&self, amount: impl ClassicAmount, minimum: &[PoolAssetAmount<'_>], tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/pool.rs#L366) | Redeem shares with minimum outputs keyed by asset. |

## Function offer_id_from_number

For inputs from JavaScript or JSON applications using binary64. Use an i64 or `keys::parse_offer_id` for full-width native IDs.

`pub fn offer_id_from_number(n: f64) -> Result<i64>` · [Source](../../../stellar-colibri/src/markets/sdex.rs#L18)

## Struct Ownership

Exact ownership fraction expressed in integer pool-share units.

`pub struct Ownership` · [Source](../../../stellar-colibri/src/markets/pool.rs#L42)

| Public field | Behavior |
| --- | --- |
| [`shares: i64`](../../../stellar-colibri/src/markets/pool.rs#L44) | Pool shares held by this account. |
| [`total_shares: i64`](../../../stellar-colibri/src/markets/pool.rs#L46) | All outstanding shares at the same observation. |

## Type alias PoolAssetAmount

A labelled amount lets callers use either order without changing the bound pair.

`pub type PoolAssetAmount<'a> = (&'a Asset, &'a str);` · [Source](../../../stellar-colibri/src/markets/pool.rs#L82)

## Struct PoolPosition

Pool state and a holder’s position from a single batch read.

`pub struct PoolPosition` · [Source](../../../stellar-colibri/src/markets/pool.rs#L50)

| Public field | Behavior |
| --- | --- |
| [`pool: Entry<LiquidityPoolEntry>`](../../../stellar-colibri/src/markets/pool.rs#L52) | Pool reserves and supply. |
| [`trustline: Entry<TrustLineEntry>`](../../../stellar-colibri/src/markets/pool.rs#L54) | Holder’s share balance and trustline settings. |
| [`ownership: Option<Ownership>`](../../../stellar-colibri/src/markets/pool.rs#L56) | Exact share fraction or `None` for a zero-supply pool. |
| [`observed_at_ledger: u32`](../../../stellar-colibri/src/markets/pool.rs#L58) | RPC ledger shared by both readings. |

## Struct PoolPriceBounds

Bounds are expressed in units of A per B, exactly as the deposit operation.

`pub struct PoolPriceBounds` · [Source](../../../stellar-colibri/src/markets/pool.rs#L8)

| Public field | Behavior |
| --- | --- |
| [`min_price: StellarPrice`](../../../stellar-colibri/src/markets/pool.rs#L10) | Lowest permitted A-per-B reserve ratio. |
| [`max_price: StellarPrice`](../../../stellar-colibri/src/markets/pool.rs#L12) | Highest permitted A-per-B reserve ratio. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(minimum: impl PriceInput, maximum: impl PriceInput) -> Result<Self>`](../../../stellar-colibri/src/markets/pool.rs#L16) | Check two exact, positive prices and their ordering. |
| [`pub fn invert(self) -> Self`](../../../stellar-colibri/src/markets/pool.rs#L31) | Take reciprocals and exchange endpoints to preserve increasing order. |

## Trait PriceInput

A named pool bound may be either an exact ratio or a decimal.

`pub trait PriceInput` · [Source](../../../stellar-colibri/src/markets/price.rs#L168)

| Method | Behavior |
| --- | --- |
| [`fn price(self) -> Result<StellarPrice>`](../../../stellar-colibri/src/markets/price.rs#L170) | Convert the input to a positive, representable XDR ratio. |

**Available implementations**

- [`impl PriceInput for &str`](../../../stellar-colibri/src/markets/price.rs#L177)
- [`impl PriceInput for Price`](../../../stellar-colibri/src/markets/price.rs#L182)
- [`impl PriceInput for StellarPrice`](../../../stellar-colibri/src/markets/price.rs#L172)

## Struct Sdex

The decentralized exchange reuses a classic pipeline. The operation source is pinned before a plugin can select a channel for the envelope.

`pub struct Sdex` · [Source](../../../stellar-colibri/src/markets/sdex.rs#L5)

| Public field | Behavior |
| --- | --- |
| [`transaction_pipe: ClassicTransactionPipeline`](../../../stellar-colibri/src/markets/sdex.rs#L7) | Pipeline used for submitting exchange operations. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(client: Client) -> Self`](../../../stellar-colibri/src/markets/sdex.rs#L115) | Bind order management to an existing client. |
| [`pub fn with_plugin(self, p: impl TransactionPlugin + 'static) -> Self`](../../../stellar-colibri/src/markets/sdex.rs#L122) | Add a hook to the exchange’s classic transaction pipeline. |
| [`pub async fn get_offer(&self, seller: &AccountId, offer_id: i64) -> Result<Option<Entry<OfferEntry>>>`](../../../stellar-colibri/src/markets/sdex.rs#L127) | Read an optional offer by its seller and ID. |
| [`pub async fn create_sell_offer(&self, selling: Asset, buying: Asset, amount: impl ClassicAmount, price: impl PriceInput, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/sdex.rs#L150) | Sell a specified amount at a minimum price in buying units per selling unit. |
| [`pub async fn update_sell_offer(&self, id: i64, selling: Asset, buying: Asset, amount: impl ClassicAmount, price: impl PriceInput, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/sdex.rs#L166) | Replace a sell offer by ID using the native manage-sell operation. |
| [`pub async fn create_buy_offer(&self, selling: Asset, buying: Asset, buy_amount: impl ClassicAmount, price: impl PriceInput, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/sdex.rs#L183) | Buy a specified amount at a maximum price in selling units per buying unit. |
| [`pub async fn update_buy_offer(&self, id: i64, selling: Asset, buying: Asset, buy_amount: impl ClassicAmount, price: impl PriceInput, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/sdex.rs#L199) | Replace a buy offer by ID using the native manage-buy operation. |
| [`pub async fn create_passive_sell_offer(&self, selling: Asset, buying: Asset, amount: impl ClassicAmount, price: impl PriceInput, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/sdex.rs#L216) | Submit a passive offer that avoids matching existing offers at exactly its price. |
| [`pub async fn cancel_offer(&self, seller: &AccountId, id: i64, config: TransactionConfig) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/sdex.rs#L232) | Read the existing offer and submit a zero-amount update with the seller as source. |
| [`pub async fn sell(&self, asset: Asset, amount: impl ClassicAmount, receive: Asset, minimum_receive_per_unit: impl PriceInput, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/sdex.rs#L256) | Sell `amount` of `asset` with a minimum receive-per-unit price. |
| [`pub async fn buy(&self, asset: Asset, amount: impl ClassicAmount, pay_with: Asset, maximum_spend_per_unit: impl PriceInput, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/sdex.rs#L268) | Buy `amount` of `asset` with a maximum spend-per-unit price. |
| [`pub async fn update_sell(&self, id: i64, asset: Asset, amount: impl ClassicAmount, receive: Asset, minimum_receive_per_unit: impl PriceInput, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/sdex.rs#L280) | Update a sale using the asset sold, amount and minimum receive-per-unit price. |
| [`pub async fn update_buy(&self, id: i64, asset: Asset, amount: impl ClassicAmount, pay_with: Asset, maximum_spend_per_unit: impl PriceInput, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/sdex.rs#L293) | Update a purchase using the asset bought, amount and maximum spend-per-unit price. |
| [`pub async fn passive_sell(&self, asset: Asset, amount: impl ClassicAmount, receive: Asset, minimum_receive_per_unit: impl PriceInput, tx: impl Into<ClassicInvocation>) -> Result<ClassicOutcome>`](../../../stellar-colibri/src/markets/sdex.rs#L306) | Sell passively using an explicit minimum receive-per-unit price. |

## Struct StellarPrice

A positive quote-per-base price. Exact comparisons use widened cross-products. Decimal construction fails if no exact positive XDR price exists.

`pub struct StellarPrice` · [Source](../../../stellar-colibri/src/markets/price.rs#L7)

| Method | Behavior |
| --- | --- |
| [`pub fn new(n: i32, d: i32) -> Result<Self>`](../../../stellar-colibri/src/markets/price.rs#L55) | Construct an exact positive ratio, preserving both supplied XDR components. |
| [`pub fn from_amounts(base: impl ClassicAmount, quote: impl ClassicAmount) -> Result<Self>`](../../../stellar-colibri/src/markets/price.rs#L63) | Compute and reduce quote amount divided by base amount, requiring two positive values. |
| [`pub fn from_decimal(text: &str) -> Result<Self>`](../../../stellar-colibri/src/markets/price.rs#L72) | Parse an exact decimal and reject ratios that cannot fit the XDR price fields. |
| [`pub const fn numerator(self) -> i32`](../../../stellar-colibri/src/markets/price.rs#L81) | Quote component of the ratio. |
| [`pub const fn denominator(self) -> i32`](../../../stellar-colibri/src/markets/price.rs#L85) | Base component of the ratio. |
| [`pub const fn ratio(self) -> (i32, i32)`](../../../stellar-colibri/src/markets/price.rs#L89) | Return the numerator and denominator in XDR order. |
| [`pub const fn invert(self) -> Self`](../../../stellar-colibri/src/markets/price.rs#L93) | Exchange quote and base without rounding. |
| [`pub fn describe(self, base: &Asset, quote: &Asset) -> String`](../../../stellar-colibri/src/markets/price.rs#L100) | Label the exact price with quote and base assets. |

| Trait implementation | Behavior |
| --- | --- |
| `FromStr` · [`fn from_str(s: &str) -> Result<Self>`](../../../stellar-colibri/src/markets/price.rs#L106) | Parse text using `str::parse` and handle the associated error. |
| `Ord` · [`fn cmp(&self, right: &Self) -> Ordering`](../../../stellar-colibri/src/markets/price.rs#L125) | Compare two values using their total ordering. |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri/src/markets/price.rs#L141) | Format the value with the standard Rust display formatter. |

**Conversions and other implementations**

- [`impl From<StellarPrice> for Price`](../../../stellar-colibri/src/markets/price.rs#L116)
- [`impl PriceInput for StellarPrice`](../../../stellar-colibri/src/markets/price.rs#L172)
- [`impl TryFrom<Price> for StellarPrice`](../../../stellar-colibri/src/markets/price.rs#L110)
