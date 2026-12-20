use super::*;

#[test]
fn outer_fee_exceeds_cap_preserves_inner_resources() {
    let e = transaction::wrap_fee_bump(&fixture("assembled"), mux(), 16000).unwrap();
    assert_eq!(wire::base64(&e).unwrap(), read("bumpInvoke"));
    assert_eq!(total_fee(&e), 66390);
    assert_eq!(resource_fee(&e), 34390);
}

#[test]
fn compares_bid_to_inclusion() {
    assert!(
        wrap_fee_bump(&fixture("assembled"), second(), 15609)
            .unwrap_err()
            .is(WFB_005)
    );
    assert!(wrap_fee_bump(&fixture("assembled"), second(), 15610).is_ok());
}

#[test]
fn classic_matches_native_fee_bump() {
    let bumped = wrap_fee_bump(&fixture("classic"), second(), 150).unwrap();
    assert_eq!(wire::base64(&bumped).unwrap(), read("bump"));
    assert_eq!(total_fee(&bumped), 450);
    assert_eq!(total_fee(&with_fee(&bumped, 451)), 451);
}

#[test]
fn fee_bump_inner_preserved() {
    let original = classic().build().unwrap();
    let e = wrap_fee_bump(&original, second(), 101).unwrap();
    let TransactionEnvelope::TxFeeBump(v) = e else {
        panic!()
    };
    assert_eq!(TransactionEnvelope::Tx(inner(&v).clone()), original);
    assert_eq!(v.tx.fee, 202);
}

#[test]
fn muxed_fee_payer() {
    let bumped = wrap_fee_bump(&classic().build().unwrap(), mux(), 200).unwrap();
    assert_eq!(source(&bumped), mux());
}

#[test]
fn rejects_nested_bump() {
    assert!(
        wrap_fee_bump(&fixture("bump"), id(), 500)
            .unwrap_err()
            .is(WFB_002)
    );
}

#[test]
fn rejects_outer_overflow() {
    assert!(
        wrap_fee_bump(&base(), id(), u64::MAX)
            .unwrap_err()
            .is(WFB_004)
    );
}

#[test]
fn minimum_outer_bid() {
    assert!(
        wrap_fee_bump(
            &classic().fee(TransactionFee::Base(1)).build().unwrap(),
            second(),
            99
        )
        .unwrap_err()
        .is(WFB_005)
    );
}

#[test]
fn converts_v0_signature_set() {
    let e = wrap_fee_bump(&v0(), second(), 100).unwrap();
    let TransactionEnvelope::TxFeeBump(v) = e else {
        panic!()
    };
    assert_eq!(inner(&v).signatures.len(), 1);
    assert_eq!(inner(&v).tx.fee, 100);
}

#[test]
fn no_time_bounds_in_v0() {
    assert!(
        wrap_fee_bump(&TransactionEnvelope::TxV0(Default::default()), id(), 100)
            .unwrap_err()
            .is(WFB_004)
    );
}

#[test]
fn negative_resource_fee_invalid() {
    let mut envelope = base();
    let TransactionEnvelope::Tx(v) = &mut envelope else {
        panic!()
    };
    v.tx.ext = TransactionExt::V1(data(-1));
    assert!(wrap_fee_bump(&envelope, id(), 200).unwrap_err().is(WFB_004));
}

#[test]
fn decimal_base_bid() {
    let e = wrap_fee_bump_decimal(&base(), mux(), "100.0").unwrap();
    assert_eq!(total_fee(&e), 200);
}

#[test]
fn scientific_base_bid() {
    let e = wrap_fee_bump_decimal(&base(), mux(), "1e3").unwrap();
    assert_eq!(total_fee(&e), 2000);
}

#[test]
fn invalid_decimal_bid() {
    assert!(
        wrap_fee_bump_decimal(&base(), mux(), "abc")
            .unwrap_err()
            .is(WFB_004)
    );
}

#[test]
fn negative_bid() {
    assert!(
        wrap_fee_bump_decimal(&base(), mux(), "-100")
            .unwrap_err()
            .is(WFB_005)
    );
}

#[test]
fn rejects_fractional_stroop() {
    assert!(
        wrap_fee_bump_decimal(&base(), mux(), "100.1")
            .unwrap_err()
            .is(WFB_004)
    );
}
