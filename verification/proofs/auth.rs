use super::kernel::*;

#[kani::proof]
fn absolute_and_relative_validity_are_distinct() {
    let n = kani::any();
    let absolute = expiry(LedgerValidity::Until(n));
    let relative = expiry(LedgerValidity::Ledgers(n));
    if n == 0 {
        assert!(
            absolute == Expiry::InvalidLedger && relative == Expiry::InvalidDistance,
            "zero validity rejected"
        );
    } else {
        assert!(absolute == Expiry::Absolute(n), "absolute expiry preserved");
        assert!(
            relative == Expiry::Relative(n),
            "relative validity preserved"
        );
    }
}

#[kani::proof]
fn validity_in_seconds_uses_ceiling() {
    let raw: u32 = kani::any();
    let result = expiry(LedgerValidity::Seconds(raw));
    if raw < 6 {
        assert!(
            result == Expiry::InvalidSeconds,
            "at most one ledger rejected"
        );
    } else {
        let Expiry::Relative(distance) = result else {
            panic!("seconds require relative validity")
        };
        let represented = u64::from(distance) * 5;
        assert!(
            represented >= u64::from(raw) && represented < u64::from(raw) + 5,
            "validity rounds up at most four seconds"
        );
    }
}

#[kani::proof]
fn ledger_advance_never_wraps() {
    let start: u32 = kani::any();
    let delta: u32 = kani::any();
    let end = advance(start, delta);
    let exact = u64::from(start) + u64::from(delta);
    assert!(
        end == u32::try_from(exact).ok(),
        "overflow is not a valid checkpoint"
    );
    if let Some(deadline) = end {
        assert!(
            expired(start, deadline) == (delta == 0),
            "expiry uses an exclusive ledger boundary"
        );
        assert!(
            expired(deadline, deadline),
            "credentials expire at their stated ledger"
        );
    }
}

#[kani::proof]
fn client_expiration_bounded_by_both_parties() {
    let latest: u32 = kani::any();
    let distance: u32 = kani::any();
    let server: u32 = kani::any();
    kani::assume(latest < server && distance > 0);
    let until = server_limited_expiry(latest, distance, server);
    assert!(
        latest < until && until <= server,
        "authorization stays within server window"
    );
    assert!(
        until - latest == distance.min(server - latest),
        "client validity never silently extended"
    );
}

#[kani::proof]
fn signing_preserves_bound_fields() {
    let (old, new, same_address, same_invocation, until, returned) = kani::any();
    let result = same_authorization(old, new, same_address, same_invocation, until, returned);
    let altered = old != new || !same_address || !same_invocation || until != returned;
    assert!(
        result != altered,
        "changing any bound field rejects the signed request"
    );
}
#[kani::proof]
fn default_fee_and_validity_are_stable() {
    assert!(
        TransactionFee::default() == TransactionFee::Base(100),
        "default ledger base fee stays at 100 stroops"
    );
    assert!(
        LedgerValidity::default() == LedgerValidity::Ledgers(120),
        "default authorization is 120 ledgers"
    );
}
