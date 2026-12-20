use super::kernel::*;
use core::num::NonZeroU64;

#[kani::proof]
fn resource_floor_and_ceiling() {
    let simulated: u32 = kani::any();
    let amount: u64 = kani::any();
    let absolute = kani::any();
    let wanted = u128::from(amount) + if absolute { 0 } else { u128::from(simulated) };
    let result = resource_value(simulated, amount, absolute);
    if wanted < u128::from(simulated) {
        assert!(
            result == Err(ResourceError::Below),
            "reductions below simulation rejected"
        );
    } else if wanted > u128::from(u32::MAX) {
        assert!(
            result == Err(ResourceError::Overflow),
            "padding overflow never wraps"
        );
    } else {
        assert!(
            result.map(u128::from) == Ok(wanted),
            "approved resources exact"
        );
    }
}

#[kani::proof]
fn maximum_fee_accounts_for_resources() {
    let count: u32 = kani::any();
    let extra: u32 = kani::any();
    let cap: u64 = kani::any();
    let total = fee_total(TransactionFee::Max(cap), count, extra);
    if cap < u64::from(count) * 100 + u64::from(extra) {
        assert!(
            total == Err(FeeError::Max),
            "cap covers minimum inclusion and resource fees"
        );
    } else if cap > u64::from(u32::MAX) {
        assert!(total == Err(FeeError::Overflow), "cap fits the wire");
    } else {
        assert!(total.map(u64::from) == Ok(cap), "cap not charged twice");
    }
}

#[kani::proof]
fn inclusion_retains_remainders() {
    let count: u32 = kani::any();
    let extra: u32 = kani::any();
    let bid: u64 = kani::any();
    let total = fee_total(TransactionFee::Inclusion(bid), count, extra);
    if bid < u64::from(count) * 100 {
        assert!(
            total == Err(FeeError::Inclusion),
            "insufficient inclusion bid rejected"
        );
    } else {
        let amount = u128::from(bid) + u128::from(extra);
        assert!(
            total == u32::try_from(amount).map_err(|_| FeeError::Overflow),
            "inclusion bid plus resources exact"
        );
    }
}

#[kani::proof]
fn base_fee_multiplies_without_wrapping() {
    let count: u32 = kani::any();
    let extra: u32 = kani::any();
    let bid: u64 = kani::any();
    let total = fee_total(TransactionFee::Base(bid), count, extra);
    if bid == 0 {
        assert!(total == Err(FeeError::Base), "zero base fee rejected");
    } else {
        let amount = u128::from(bid) * u128::from(count) + u128::from(extra);
        assert!(
            total == u32::try_from(amount).map_err(|_| FeeError::Overflow),
            "base bid charged per operation"
        );
    }
}

#[kani::proof]
fn metering_saturates_at_signed_maximum() {
    let units: u32 = kani::any();
    let rate: u64 = kani::any();
    let raw = u128::from(units) * u128::from(rate);
    let value = metered_fee(units, rate, NonZeroU64::MIN);
    assert!(
        u128::from(value) == raw.min((1u128 << 63) - 1),
        "metering saturates before rounding"
    );
}

#[kani::proof]
fn metering_rounds_partial_units_up() {
    // Any clamped metered product is reachable with one unit.
    let rate: u64 = kani::any();
    let raw = rate.min(i64::MAX as u64);
    let by_kibibytes = metered_fee(1, rate, NonZeroU64::new(1024).unwrap());
    assert!(
        by_kibibytes == (raw + 1023) >> 10,
        "a fractional kilobyte rounds up"
    );
}

#[kani::proof]
fn instruction_fee_uses_full_increments() {
    // Exercise all remainders across several whole increments at both
    // wire boundaries. Dafny proves the general ceiling identity.
    let window = u64::from(kani::any::<u16>());
    let raw = if kani::any() {
        window
    } else {
        (i64::MAX as u64) - window
    };
    let value = metered_fee(1, raw, NonZeroU64::new(10_000).unwrap());
    assert!(
        value == (raw + 9999) / 10_000,
        "partial instruction increments are billed once"
    );
}
#[kani::proof]
fn instruction_fee_matches_meter_rule() {
    // All u64 rates include every clamped product. Show that charging a
    // partial increment corresponds to the independent integer model.
    let rate: u64 = kani::any();
    let product = rate.min(i64::MAX as u64);
    let charged = metered_fee(1, rate, NonZeroU64::new(10_000).unwrap());
    let increments = product / 10_000;
    let partial = product % 10_000;
    assert!(
        u128::from(charged) == u128::from(increments) + u128::from(partial != 0),
        "instruction rounding agrees with quotient and remainder"
    );
}
