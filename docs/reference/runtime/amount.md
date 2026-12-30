# stellar_colibri::amount

[API reference](../README.md) · [Amounts, precision and rounding](../../guides/amounts.md)

Exact decimal inputs and classic Stellar amounts. `from_decimals("1.25", 7)` returns 12,500,000 stroops. A `BigInt` input represents units already scaled. Prefer text at monetary boundaries.

## On this page

**Struct** [`Amount`](#struct-amount) · [`FormatOptions`](#struct-formatoptions)

**Enum** [`DecimalInput`](#enum-decimalinput) · [`ExcessFraction`](#enum-excessfraction)

**Function** [`format_units`](#function-format_units) · [`from_decimals`](#function-from_decimals) · [`from_decimals_with`](#function-from_decimals_with) · [`to_decimals`](#function-to_decimals) · [`to_decimals_with`](#function-to_decimals_with)

**Constant** [`STELLAR_DECIMALS`](#constant-stellar_decimals) · [`STROOPS_PER_UNIT`](#constant-stroops_per_unit)

**Import** [`BigInt`](#import-bigint)

## Struct Amount

A nonnegative signed 64-bit Stellar asset amount, stored in stroops. This strict syntax excludes signs, whitespace and scientific notation. Parse display text at a payment boundary. Use `Self::from_stroops` for an already scaled integer, such as an XDR balance. A classic amount always has seven fractional places of precision. For a contract with another scale, use [from_decimals] and check that the result fits the contract's argument.

`pub struct Amount(/* private fields */);` · [Source](../../../stellar-colibri/src/amount.rs#L253)

[Default implementation](../../../stellar-colibri/src/amount.rs#L252).

| Associated item | Behavior |
| --- | --- |
| [`pub const ZERO: Self`](../../../stellar-colibri/src/amount.rs#L256) | The zero balance. |
| [`pub const MAX: Self`](../../../stellar-colibri/src/amount.rs#L258) | Largest nonnegative amount representable in an XDR `i64`. |

| Method | Behavior |
| --- | --- |
| [`pub const fn stroops(self) -> i64`](../../../stellar-colibri/src/amount.rs#L260) | Return the exact number of units at seven decimal places. |
| [`pub fn from_stroops(units: impl Into<i128>) -> Result<Self>`](../../../stellar-colibri/src/amount.rs#L264) | Check the raw integer is between zero and `i64::MAX`, inclusive. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &Amount) -> Ordering`](../../../stellar-colibri/src/amount.rs#L252) | Compare two values using their total ordering. |
| `FromStr` · [`fn from_str(raw: &str) -> Result<Self>`](../../../stellar-colibri/src/amount.rs#L275) | Parse text using `str::parse` and handle the associated error. |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri/src/amount.rs#L292) | Format the value with the standard Rust display formatter. |
| `Serialize` · [`fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error>`](../../../stellar-colibri/src/amount.rs#L303) | Write the value through a Serde serializer. |

**Conversions and other implementations**

- [`impl ClassicAmount for Amount`](../../../stellar-colibri/src/asset/classic.rs#L61)

## Import BigInt

Arbitrary-precision signed integer for decimal conversion before choosing a wire width. Imported from `num_bigint::BigInt`. [Import](../../../stellar-colibri/src/amount.rs#L6)

## Enum DecimalInput

Accepted input forms for scaling human amounts to integer units.

`pub enum DecimalInput<'a>` · [Source](../../../stellar-colibri/src/amount.rs#L45)

| Variant and payload | Behavior |
| --- | --- |
| [`Text(Cow<'a, str>)`](../../../stellar-colibri/src/amount.rs#L47) | Decimal or scientific notation with optional sign and surrounding whitespace. |
| [`Number(f64)`](../../../stellar-colibri/src/amount.rs#L50) | A finite number converted through its decimal representation. Prefer text for exact inputs. |
| [`Units(BigInt)`](../../../stellar-colibri/src/amount.rs#L52) | An already scaled integer, returned unchanged. |

**Conversions and other implementations**

- [`impl From<BigInt> for DecimalInput<'_>`](../../../stellar-colibri/src/amount.rs#L64)
- [`impl From<String> for DecimalInput<'_>`](../../../stellar-colibri/src/amount.rs#L59)
- [`impl From<f64> for DecimalInput<'_>`](../../../stellar-colibri/src/amount.rs#L69)
- [`impl<'a> From<&'a str> for DecimalInput<'a>`](../../../stellar-colibri/src/amount.rs#L54)

## Enum ExcessFraction

Excess digits are rejected by default, even when all are zero.

`pub enum ExcessFraction` · [Source](../../../stellar-colibri/src/amount.rs#L18)

[Default implementation](../../../stellar-colibri/src/amount.rs#L17) selects `ExcessFraction::Error`.

| Variant and payload | Behavior |
| --- | --- |
| [`Error`](../../../stellar-colibri/src/amount.rs#L21) | Return `HLP_UNT_04` if the input has too many decimal places. |
| [`Truncate`](../../../stellar-colibri/src/amount.rs#L23) | Drop excess digits toward zero. |

## Function format_units

Format a borrowed integer without changing its scale in storage.

`pub fn format_units(amount: &BigInt, decimals: i32, options: FormatOptions) -> Result<String>` · [Source](../../../stellar-colibri/src/amount.rs#L200)

## Struct FormatOptions

Decimal formatting without implicit rounding.

`pub struct FormatOptions` · [Source](../../../stellar-colibri/src/amount.rs#L28)

[Default implementation](../../../stellar-colibri/src/amount.rs#L34).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`trim_trailing_zeros: bool`](../../../stellar-colibri/src/amount.rs#L30) | `true` | Remove insignificant zeros and a trailing decimal point. Enabled by default. |
| [`max_fraction_digits: Option<i32>`](../../../stellar-colibri/src/amount.rs#L32) | `None` | Limit the displayed fractional places by truncation. A negative limit is invalid. |

## Function from_decimals

Scale a human-readable decimal. `BigInt` inputs pass through unchanged.

`pub fn from_decimals<'a>(value: impl Into<DecimalInput<'a>>, decimals: i32) -> Result<BigInt>` · [Source](../../../stellar-colibri/src/amount.rs#L164)

## Function from_decimals_with

Scale to integer units with an explicit policy for excess fractional digits.

`pub fn from_decimals_with<'a>(value: impl Into<DecimalInput<'a>>, decimals: i32, policy: ExcessFraction) -> Result<BigInt>` · [Source](../../../stellar-colibri/src/amount.rs#L168)

## Constant STELLAR_DECIMALS

Number of fractional digits for classic Stellar assets.

`pub const STELLAR_DECIMALS: i32 = 7;` · [Source](../../../stellar-colibri/src/amount.rs#L12)

## Constant STROOPS_PER_UNIT

Integer units per XLM or unit of a classic issued asset.

`pub const STROOPS_PER_UNIT: i64 = 10_000_000;` · [Source](../../../stellar-colibri/src/kernel.rs#L121)

## Function to_decimals

Format signed integer units as a decimal string without trailing fractional zeros.

`pub fn to_decimals(amount: impl Into<BigInt>, decimals: i32) -> Result<String>` · [Source](../../../stellar-colibri/src/amount.rs#L188)

## Function to_decimals_with

Format signed units with a chosen display precision and zero policy.

`pub fn to_decimals_with(amount: impl Into<BigInt>, decimals: i32, options: FormatOptions) -> Result<String>` · [Source](../../../stellar-colibri/src/amount.rs#L192)
