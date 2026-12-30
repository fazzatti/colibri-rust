//! Exact decimal inputs and classic Stellar amounts.
//!
//! `from_decimals("1.25", 7)` returns 12,500,000 stroops. A `BigInt` input
//! represents units already scaled. Prefer text at monetary boundaries.
use crate::{ColibriError, Result, error::codes::*};
pub use num_bigint::BigInt;
use num_bigint::Sign;
use serde_json::json;
use std::{borrow::Cow, fmt, str::FromStr};

/// Number of fractional digits for classic Stellar assets.
pub const STELLAR_DECIMALS: i32 = 7;
pub use crate::kernel::STROOPS_PER_UNIT;
const MAX_EXPONENT: i32 = 1_000_000;

/// Excess digits are rejected by default, even when all are zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExcessFraction {
    /// Return `HLP_UNT_04` if the input has too many decimal places.
    #[default]
    Error,
    /// Drop excess digits toward zero.
    Truncate,
}

/// Decimal formatting without implicit rounding.
#[derive(Clone, Copy, Debug)]
pub struct FormatOptions {
    /// Remove insignificant zeros and a trailing decimal point. Enabled by default.
    pub trim_trailing_zeros: bool,
    /// Limit the displayed fractional places by truncation. A negative limit is invalid.
    pub max_fraction_digits: Option<i32>,
}
impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            trim_trailing_zeros: true,
            max_fraction_digits: None,
        }
    }
}

/// Accepted input forms for scaling human amounts to integer units.
#[derive(Clone, Debug, PartialEq)]
pub enum DecimalInput<'a> {
    /// Decimal or scientific notation with optional sign and surrounding whitespace.
    Text(Cow<'a, str>),
    /// A finite number converted through its decimal representation. Prefer text for
    /// exact inputs.
    Number(f64),
    /// An already scaled integer, returned unchanged.
    Units(BigInt),
}
impl<'a> From<&'a str> for DecimalInput<'a> {
    fn from(v: &'a str) -> Self {
        Self::Text(v.into())
    }
}
impl From<String> for DecimalInput<'_> {
    fn from(v: String) -> Self {
        Self::Text(v.into())
    }
}
impl From<BigInt> for DecimalInput<'_> {
    fn from(v: BigInt) -> Self {
        Self::Units(v)
    }
}
impl From<f64> for DecimalInput<'_> {
    fn from(v: f64) -> Self {
        Self::Number(v)
    }
}
fn scale(decimals: i32) -> Result<usize> {
    if !(0..=MAX_EXPONENT).contains(&decimals) {
        return Err(HLP_UNT_01
            .data(json!({"decimals":decimals}))
            .with_details("Use a nonnegative decimal scale up to 1000000"));
    }
    Ok(decimals as usize)
}
fn digits(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit())
}
fn exponent(s: &str) -> Result<i32> {
    let magnitude = s.strip_prefix(['+', '-']).unwrap_or(s);
    if magnitude.is_empty() || !digits(magnitude) {
        return Err(HLP_UNT_06
            .failure()
            .with_details("A scientific exponent needs decimal digits"));
    }
    s.parse::<i32>()
        .ok()
        .filter(|exp| exp.unsigned_abs() <= MAX_EXPONENT as u32)
        .ok_or_else(|| {
            HLP_UNT_07
                .failure()
                .with_details("Exponent magnitude exceeds 1000000")
        })
}
fn decimal_parts(raw: &str) -> Result<(&str, &str, i32)> {
    let (base, exp) = match raw.split_once(['e', 'E']) {
        Some((base, suffix)) => (base, Some(suffix)),
        None => (raw, None),
    };
    let (whole, fraction) = base.split_once('.').unwrap_or((base, ""));
    if (whole.is_empty() && (exp.is_some() || fraction.is_empty()))
        || !digits(whole)
        || !digits(fraction)
    {
        let code = if exp.is_some() {
            HLP_UNT_06
        } else {
            HLP_UNT_03
        };
        return Err(code
            .failure()
            .with_details("Provide a decimal coefficient with at most one decimal point"));
    }
    Ok((
        whole,
        fraction,
        exp.map(exponent).transpose()?.unwrap_or_default(),
    ))
}
fn parse_decimal(text: &str, decimals: usize, policy: ExcessFraction) -> Result<BigInt> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(HLP_UNT_02
            .failure()
            .with_details("A decimal value is required"));
    }
    let unsigned = trimmed.strip_prefix(['+', '-']).unwrap_or(trimmed);
    let (whole, fraction, exp) = decimal_parts(unsigned)?;
    let sign = if trimmed.starts_with('-') {
        Sign::Minus
    } else {
        Sign::Plus
    };
    let fraction_digits = fraction.len().saturating_add_signed(-(exp as isize));
    if fraction_digits > decimals && policy == ExcessFraction::Error {
        return Err(HLP_UNT_04
            .data(json!({"value":text,"decimals":decimals,"fractionDigits":fraction_digits}))
            .with_details("Use fewer fractional digits or request truncation explicitly"));
    }
    let mut raw = String::with_capacity(whole.len() + fraction.len());
    raw.push_str(whole);
    raw.push_str(fraction);
    if fraction_digits > decimals {
        raw.truncate(raw.len().saturating_sub(fraction_digits - decimals));
    } else {
        let padding = (decimals as i64 + i64::from(exp) - fraction.len() as i64) as usize;
        raw.extend(std::iter::repeat_n('0', padding));
    }
    let magnitude = BigInt::parse_bytes(raw.as_bytes(), 10).unwrap_or_default();
    Ok(if sign == Sign::Minus {
        -magnitude
    } else {
        magnitude
    })
}

/// Scale a human-readable decimal. `BigInt` inputs pass through unchanged.
pub fn from_decimals<'a>(value: impl Into<DecimalInput<'a>>, decimals: i32) -> Result<BigInt> {
    from_decimals_with(value, decimals, ExcessFraction::Error)
}
/// Scale to integer units with an explicit policy for excess fractional digits.
pub fn from_decimals_with<'a>(
    value: impl Into<DecimalInput<'a>>,
    decimals: i32,
    policy: ExcessFraction,
) -> Result<BigInt> {
    parse_units(value.into(), decimals, policy)
}
fn parse_units(value: DecimalInput<'_>, decimals: i32, policy: ExcessFraction) -> Result<BigInt> {
    let decimals = scale(decimals)?;
    match value {
        DecimalInput::Text(s) => parse_decimal(&s, decimals, policy),
        DecimalInput::Number(n) if n.is_finite() => parse_decimal(&n.to_string(), decimals, policy),
        DecimalInput::Number(_) => Err(HLP_UNT_05
            .failure()
            .with_details("Expected a finite number")),
        DecimalInput::Units(v) => Ok(v),
    }
}

/// Format signed integer units as a decimal string without trailing fractional zeros.
pub fn to_decimals(amount: impl Into<BigInt>, decimals: i32) -> Result<String> {
    to_decimals_with(amount, decimals, FormatOptions::default())
}
/// Format signed units with a chosen display precision and zero policy.
pub fn to_decimals_with(
    amount: impl Into<BigInt>,
    decimals: i32,
    options: FormatOptions,
) -> Result<String> {
    format_units(&amount.into(), decimals, options)
}
/// Format a borrowed integer without changing its scale in storage.
pub fn format_units(amount: &BigInt, decimals: i32, options: FormatOptions) -> Result<String> {
    let decimals = scale(decimals)?;
    if decimals == 0 {
        return Ok(amount.to_string());
    }
    let max = options
        .max_fraction_digits
        .map(|v| {
            usize::try_from(v).map_err(|_| {
                HLP_UNT_08
                    .data(json!({"maxFractionDigits":v}))
                    .with_details("Fraction digit limit must be nonnegative")
            })
        })
        .transpose()?
        .unwrap_or(decimals);
    let sign = if amount.sign() == Sign::Minus {
        "-"
    } else {
        ""
    };
    let digits = format!("{:0width$}", amount.magnitude(), width = decimals + 1);
    let (whole, frac) = digits.split_at(digits.len() - decimals);
    let frac = &frac[..max.min(frac.len())];
    let frac = if options.trim_trailing_zeros {
        frac.trim_end_matches('0')
    } else {
        frac
    };
    let dot = if frac.is_empty() { "" } else { "." };
    Ok(format!("{sign}{whole}{dot}{frac}"))
}

/// A nonnegative signed 64-bit Stellar asset amount, stored in stroops.
/// This strict syntax excludes signs, whitespace and scientific notation.
///
/// Parse display text at a payment boundary. Use [Self::from_stroops] for an
/// already scaled integer, such as an XDR balance. A classic amount always has
/// seven fractional places of precision. For a contract with another scale,
/// use [from_decimals] and check that the result fits the contract's argument.
///
/// ```rust
/// use stellar_colibri::{Amount, Result, error::codes::AMNT_002};
///
/// fn main() -> Result<()> {
///     let price: Amount = "2.5000001".parse()?;
///     assert_eq!(price.stroops(), 25_000_001);
///     assert_eq!(Amount::from_stroops(25_000_001_i64)?, price);
///     assert!("2.50000001".parse::<Amount>().unwrap_err().is(AMNT_002));
///     Ok(())
/// }
/// ```
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Amount(i64);
impl Amount {
    /// The zero balance.
    pub const ZERO: Self = Self(0);
    /// Largest nonnegative amount representable in an XDR `i64`.
    pub const MAX: Self = Self(i64::MAX);
    /// Return the exact number of units at seven decimal places.
    pub const fn stroops(self) -> i64 {
        self.0
    }
    /// Check the raw integer is between zero and `i64::MAX`, inclusive.
    pub fn from_stroops(units: impl Into<i128>) -> Result<Self> {
        Self::try_units(units.into())
    }
    fn try_units(units: i128) -> Result<Self> {
        let result = crate::kernel::amount_from_units(units)
            .ok_or_else(|| AMNT_004.data(json!({"units":units.to_string()})))?;
        Ok(Self(result))
    }
}
impl FromStr for Amount {
    type Err = ColibriError;
    fn from_str(raw: &str) -> Result<Self> {
        let (whole, fraction) = raw.split_once('.').unwrap_or((raw, "0"));
        if whole.is_empty() || fraction.is_empty() || !digits(whole) || !digits(fraction) {
            return Err(AMNT_001.data(json!({"value":raw})));
        }
        let fraction = fraction.trim_end_matches('0');
        if fraction.len() > 7 {
            return Err(AMNT_002.data(json!({"value":raw})));
        }
        let whole = whole.parse::<i64>().map_err(|e| AMNT_003.caused_by(e))?;
        let tail = fraction.parse::<i64>().unwrap_or(0) * 10_i64.pow(7 - fraction.len() as u32);
        crate::kernel::combine_amount(whole, tail)
            .map(Self)
            .ok_or_else(|| AMNT_003.data(json!({"value":raw})))
    }
}
impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let whole = self.0 / STROOPS_PER_UNIT;
        let tail = self.0 % STROOPS_PER_UNIT;
        if tail == 0 {
            return write!(f, "{whole}");
        }
        let fraction = format!("{tail:07}");
        write!(f, "{whole}.{}", fraction.trim_end_matches('0'))
    }
}
impl serde::Serialize for Amount {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}
impl<'de> serde::Deserialize<'de> for Amount {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}
