use super::*;
use std::{cmp::Ordering, fmt, str::FromStr};

/// A positive quote-per-base price. Exact comparisons use widened cross-products.
/// Decimal construction fails if no exact positive XDR price exists.
#[derive(Clone, Copy, Debug)]
pub struct StellarPrice {
    n: i32,
    d: i32,
}
fn gcd(mut n: u128, mut d: u128) -> u128 {
    while d != 0 {
        (n, d) = (d, n % d);
    }
    n
}
fn reduced(n: u128, d: u128, code: ErrorCode) -> Result<StellarPrice> {
    let factor = gcd(n, d);
    let n = i32::try_from(n / factor).map_err(|e| code.caused_by(e))?;
    let d = i32::try_from(d / factor).map_err(|e| code.caused_by(e))?;
    Ok(StellarPrice { n, d })
}
fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}
fn decimal_parts(text: &str) -> Result<(&str, &str)> {
    let (whole, fraction) = match text.split_once('.') {
        Some((w, f)) if digits(f) => (w, f.trim_end_matches('0')),
        Some(_) => return Err(PRCE_001.failure()),
        None => (text, ""),
    };
    if !digits(whole) {
        return Err(PRCE_001.failure());
    }
    let whole = whole.trim_start_matches('0');
    if whole.is_empty() && fraction.is_empty() {
        return Err(PRCE_002.failure());
    }
    // After removing trailing zeroes at least one of 2^k or 5^k must
    // divide the reduced denominator. At k=31 it cannot fit an i32.
    if whole.len() > 10 || fraction.len() > 30 {
        return Err(PRCE_003.failure());
    }
    Ok((whole, fraction))
}
fn label(asset: &Asset) -> String {
    if asset == &Asset::Native {
        "XLM (native)".into()
    } else {
        asset::canonical(asset)
    }
}
impl StellarPrice {
    /// Construct an exact positive ratio, preserving both supplied XDR components.
    pub fn new(n: i32, d: i32) -> Result<Self> {
        if n <= 0 || d <= 0 {
            return Err(PRCE_004.data(json!({"n":n,"d":d})));
        }
        Ok(Self { n, d })
    }
    /// Compute and reduce quote amount divided by base amount, requiring two positive
    /// values.
    pub fn from_amounts(base: impl ClassicAmount, quote: impl ClassicAmount) -> Result<Self> {
        let base = base.amount()?.stroops();
        let quote = quote.amount()?.stroops();
        if base == 0 || quote == 0 {
            return Err(PRCE_005.failure());
        }
        reduced(quote as u128, base as u128, PRCE_006)
    }
    /// Parse an exact decimal and reject ratios that cannot fit the XDR price fields.
    pub fn from_decimal(text: &str) -> Result<Self> {
        let (whole, frac) = decimal_parts(text)?;
        // For k<=30 any representable numerator times 10^k/d fits in u128.
        let numerator = format!("{whole}{frac}")
            .parse::<u128>()
            .map_err(|e| PRCE_003.caused_by(e))?;
        reduced(numerator, 10u128.pow(frac.len() as u32), PRCE_003)
    }
    /// Quote component of the ratio.
    pub const fn numerator(self) -> i32 {
        self.n
    }
    /// Base component of the ratio.
    pub const fn denominator(self) -> i32 {
        self.d
    }
    /// Return the numerator and denominator in XDR order.
    pub const fn ratio(self) -> (i32, i32) {
        (self.n, self.d)
    }
    /// Exchange quote and base without rounding.
    pub const fn invert(self) -> Self {
        Self {
            n: self.d,
            d: self.n,
        }
    }
    /// Label the exact price with quote and base assets.
    pub fn describe(self, base: &Asset, quote: &Asset) -> String {
        format!("{self} {} per {}", label(quote), label(base))
    }
}
impl FromStr for StellarPrice {
    type Err = ColibriError;
    fn from_str(s: &str) -> Result<Self> {
        Self::from_decimal(s)
    }
}
impl TryFrom<Price> for StellarPrice {
    type Error = ColibriError;
    fn try_from(price: Price) -> Result<Self> {
        Self::new(price.n, price.d)
    }
}
impl From<StellarPrice> for Price {
    fn from(value: StellarPrice) -> Self {
        Price {
            n: value.n,
            d: value.d,
        }
    }
}
impl Ord for StellarPrice {
    fn cmp(&self, right: &Self) -> Ordering {
        kernel::compare_price(self.n, self.d, right.n, right.d)
    }
}
impl PartialOrd for StellarPrice {
    fn partial_cmp(&self, right: &Self) -> Option<Ordering> {
        Some(self.cmp(right))
    }
}
impl PartialEq for StellarPrice {
    fn eq(&self, right: &Self) -> bool {
        self.cmp(right) == Ordering::Equal
    }
}
impl Eq for StellarPrice {}
impl fmt::Display for StellarPrice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let k = gcd(self.n as u128, self.d as u128) as i64;
        let (n, d) = (i64::from(self.n) / k, i64::from(self.d) / k);
        let mut rest = d;
        for p in [2, 5] {
            while rest % p == 0 {
                rest /= p;
            }
        }
        if rest != 1 {
            return write!(f, "{n}/{d}");
        }
        let mut r = n % d;
        let mut text = (n / d).to_string();
        if r != 0 {
            text.push('.')
        }
        while r != 0 {
            r *= 10;
            text.push(char::from(b'0' + (r / d) as u8));
            r %= d;
        }
        f.write_str(&text)
    }
}

/// A named pool bound may be either an exact ratio or a decimal.
pub trait PriceInput {
    /// Convert the input to a positive, representable XDR ratio.
    fn price(self) -> Result<StellarPrice>;
}
impl PriceInput for StellarPrice {
    fn price(self) -> Result<StellarPrice> {
        Ok(self)
    }
}
impl PriceInput for &str {
    fn price(self) -> Result<StellarPrice> {
        self.parse()
    }
}
impl PriceInput for Price {
    fn price(self) -> Result<StellarPrice> {
        self.try_into()
    }
}
