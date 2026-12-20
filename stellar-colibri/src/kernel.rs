//! Total, allocation-free decision functions shared with the verification harnesses.
//! Keep validation and arithmetic together so proofs cover executable logic.

#[derive(Debug, PartialEq, Eq)]
pub enum PositionError {
    Ledger,
    Transaction,
    Operation,
}

pub const fn pack(ledger: u32, tx: u32, op: u32, sep35: bool) -> Result<u64, PositionError> {
    if ledger > i32::MAX as u32 {
        return Err(PositionError::Ledger);
    }
    if tx == 0 || tx > 0xf_ffff {
        return Err(PositionError::Transaction);
    }
    if op == 0 || op > 0xfff {
        return Err(PositionError::Operation);
    }
    let low = if sep35 { op } else { op - 1 };
    Ok((ledger as u64) << 32 | (tx as u64) << 12 | low as u64)
}

pub const fn unpack(value: u64, sep35: bool) -> (u32, u32, u32) {
    let op = (value & 0xfff) as u32;
    (
        (value >> 32) as u32,
        (value >> 12 & 0xf_ffff) as u32,
        if sep35 { op } else { op + 1 },
    )
}
/// Soroban fee metering saturates the product at signed 64-bit maximum
/// before rounding each complete metered dimension upward.
pub fn metered_fee(units: u32, rate: u64, increment: core::num::NonZeroU64) -> u64 {
    let product = u64::from(units).saturating_mul(rate).min(i64::MAX as u64);
    product.div_ceil(increment.get())
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResourceError {
    Below,
    Overflow,
}
/// Final resource limits cannot fall below simulation or exceed the wire bound.
pub fn resource_value(
    recommended: u32,
    adjustment: u64,
    absolute: bool,
) -> Result<u32, ResourceError> {
    let target = if absolute {
        adjustment
    } else {
        u64::from(recommended).saturating_add(adjustment)
    };
    let result = u32::try_from(target).map_err(|_| ResourceError::Overflow)?;
    if result < recommended {
        return Err(ResourceError::Below);
    }
    Ok(result)
}
/// Exactly one fee mode is selected. All units are stroops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionFee {
    /// Per-operation inclusion bid. Soroban fees are added once.
    Base(u64),
    /// Exact total inclusion bid, including any indivisible remainder.
    Inclusion(u64),
    /// Exact total cap, including Soroban fees.
    Max(u64),
}
impl Default for TransactionFee {
    fn default() -> Self {
        Self::Base(100)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeeError {
    Base,
    Inclusion,
    Max,
    Overflow,
}
pub fn fee_total(fee: TransactionFee, count: u32, resources: u32) -> Result<u32, FeeError> {
    let count = u64::from(count);
    let minimum = count * 100;
    let resources = u64::from(resources);
    let total = match fee {
        TransactionFee::Base(0) => return Err(FeeError::Base),
        TransactionFee::Base(base) => base.saturating_mul(count).saturating_add(resources),
        TransactionFee::Inclusion(bid) => {
            if bid < minimum {
                return Err(FeeError::Inclusion);
            }
            bid.saturating_add(resources)
        }
        TransactionFee::Max(max) => {
            if max < minimum + resources {
                return Err(FeeError::Max);
            }
            max
        }
    };
    u32::try_from(total).map_err(|_| FeeError::Overflow)
}
/// Compare positive price components using exact widened products.
pub fn compare_price(a: i32, b: i32, c: i32, d: i32) -> core::cmp::Ordering {
    (i64::from(a) * i64::from(d)).cmp(&(i64::from(c) * i64::from(b)))
}
/// Reversing a pool pair also reverses which bound is inclusive at the low end.
pub const fn reciprocal_interval(min: (i32, i32), max: (i32, i32)) -> ((i32, i32), (i32, i32)) {
    ((max.1, max.0), (min.1, min.0))
}
/// Strict nonnegative classic amount input, in stroops.
pub fn amount_from_units(units: i128) -> Option<i64> {
    i64::try_from(units).ok().filter(|n| *n >= 0)
}

/// Integer units per XLM or unit of a classic issued asset.
pub const STROOPS_PER_UNIT: i64 = 10_000_000;
/// The decimal parser has already constrained both components to digits
/// and scaled the fractional part to seven places.
pub fn combine_amount(whole: i64, tail: i64) -> Option<i64> {
    whole
        .checked_mul(STROOPS_PER_UNIT)
        .and_then(|v| v.checked_add(tail))
}

/// How to choose the last ledger in which an authorization is valid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerValidity {
    /// Absolute expiration. No network lookup is necessary.
    Until(u32),
    /// Ledger distance from the latest published ledger.
    Ledgers(u32),
    /// Round up to whole five-second ledger intervals.
    Seconds(u32),
}
impl Default for LedgerValidity {
    fn default() -> Self {
        Self::Ledgers(120)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Expiry {
    Absolute(u32),
    Relative(u32),
    InvalidLedger,
    InvalidDistance,
    InvalidSeconds,
}
pub fn expiry(validity: LedgerValidity) -> Expiry {
    match validity {
        LedgerValidity::Until(0) => Expiry::InvalidLedger,
        LedgerValidity::Until(sequence) => Expiry::Absolute(sequence),
        LedgerValidity::Ledgers(0) => Expiry::InvalidDistance,
        LedgerValidity::Ledgers(count) => Expiry::Relative(count),
        LedgerValidity::Seconds(0..=5) => Expiry::InvalidSeconds,
        LedgerValidity::Seconds(value) => Expiry::Relative(value.div_ceil(5)),
    }
}
pub const fn advance(ledger: u32, distance: u32) -> Option<u32> {
    ledger.checked_add(distance)
}
pub const fn expired(ledger: u32, until: u32) -> bool {
    ledger >= until
}

/// The caller supplies identity comparisons on canonical typed values.
pub fn same_authorization(
    old_nonce: i64,
    new_nonce: i64,
    same_address: bool,
    same_invocation: bool,
    expected: u32,
    returned: u32,
) -> bool {
    old_nonce == new_nonce && same_address && same_invocation && expected == returned
}

/// A poll cannot sleep beyond the remaining submission timeout.
pub fn polling_delay(
    timeout: core::time::Duration,
    elapsed: core::time::Duration,
    interval: core::time::Duration,
) -> Option<core::time::Duration> {
    let remaining = timeout.saturating_sub(elapsed);
    if remaining.is_zero() {
        None
    } else {
        Some(interval.min(remaining))
    }
}
/// Clamp SEP-45 client validity to the server's remaining window.
pub fn server_limited_expiry(latest: u32, distance: u32, server: u32) -> u32 {
    latest.saturating_add(distance).min(server)
}
