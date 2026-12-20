use super::*;
use std::time::{Duration, UNIX_EPOCH};
use stellar_colibri::{
    predicates::*,
    sponsorship::{wrap_addresses, wrap_sponsorship},
};
fn abs(n: i64) -> ClaimPredicate {
    ClaimPredicate::BeforeAbsoluteTime(n)
}
fn rel(n: i64) -> ClaimPredicate {
    ClaimPredicate::BeforeRelativeTime(n)
}
fn epoch(ms: u64) -> std::time::SystemTime {
    UNIX_EPOCH + Duration::from_millis(ms)
}

#[test]
fn all_balanced() {
    let conditions = [abs(1), abs(2), abs(3), abs(4), abs(5)];
    assert_eq!(
        all_of(&conditions).unwrap(),
        and(
            and(abs(1), abs(2)).unwrap(),
            and(abs(3), and(abs(4), abs(5)).unwrap()).unwrap()
        )
        .unwrap()
    );
}

#[test]
fn any_balanced() {
    assert_eq!(
        any_of(&[abs(1), abs(2), abs(3)]).unwrap(),
        or(abs(1), or(abs(2), abs(3)).unwrap()).unwrap()
    )
}

#[test]
fn singleton() {
    assert_eq!(all_of(&[abs(5)]).unwrap(), abs(5))
}

#[test]
fn empty_all() {
    assert!(all_of(&[]).unwrap_err().is(CBPR_011))
}

#[test]
fn empty_any() {
    assert!(any_of(&[]).unwrap_err().is(CBPR_012))
}

#[test]
fn half_open_window() {
    assert_eq!(at_or_after(epoch(1001)).unwrap(), not(abs(2)).unwrap());
    assert_eq!(
        between(epoch(1001), epoch(3500)).unwrap(),
        and(not(abs(2)).unwrap(), abs(4)).unwrap()
    );
}

#[test]
fn empty_at_second_precision() {
    assert!(between(epoch(1100), epoch(1900)).unwrap_err().is(CBPR_013))
}

#[test]
fn max_absolute() {
    assert_eq!(
        before_absolute_time("9223372036854775807").unwrap(),
        abs(i64::MAX)
    )
}

#[test]
fn relative() {
    assert_eq!(before_relative_time(10).unwrap(), rel(10))
}

#[test]
fn zero() {
    assert_eq!(before_absolute_time("000").unwrap(), abs(0))
}

#[test]
fn exact_second() {
    assert_eq!(before(epoch(1000)).unwrap(), abs(1))
}

#[test]
fn ceil_millisecond() {
    assert_eq!(before(epoch(1)).unwrap(), abs(1))
}

#[test]
fn negative_date() {
    assert!(
        before(UNIX_EPOCH - Duration::from_secs(1))
            .unwrap_err()
            .is(CBPR_001)
    )
}

#[test]
fn invalid_start() {
    assert!(
        between(UNIX_EPOCH - Duration::from_secs(1), epoch(1))
            .unwrap_err()
            .is(CBPR_001)
    )
}

#[test]
fn invalid_end() {
    assert!(
        between(epoch(1), UNIX_EPOCH - Duration::from_secs(1))
            .unwrap_err()
            .is(CBPR_001)
    )
}

#[test]
fn malformed() {
    assert!(before_absolute_time(" 99").unwrap_err().is(CBPR_002))
}

#[test]
fn fractional_relative() {
    assert!(before_relative_time("2.5").unwrap_err().is(CBPR_003))
}

#[test]
fn negative_absolute() {
    assert!(before_absolute_time(-1).unwrap_err().is(CBPR_002))
}

#[test]
fn overflow() {
    assert!(before_relative_time(1u64 << 63).unwrap_err().is(CBPR_003))
}

#[test]
fn composition() {
    let a = abs(30);
    let predicate = and(a.clone(), not(rel(5)).unwrap()).unwrap();
    assert_eq!(a, abs(30));
    assert_eq!(
        decode_predicate(&wire::encode(&predicate).unwrap()).unwrap(),
        predicate
    );
}

#[test]
fn four_levels() {
    let valid = all_of(&vec![unconditional(); 8]).unwrap();
    assert!(validate_predicate(&valid).is_ok())
}

#[test]
fn five_levels() {
    assert!(any_of(&vec![unconditional(); 9]).unwrap_err().is(CBPR_005))
}

#[test]
fn empty_and() {
    assert!(
        validate_predicate(&ClaimPredicate::And(Default::default()))
            .unwrap_err()
            .is(CBPR_006)
    )
}

#[test]
fn unary_or() {
    assert!(
        validate_predicate(&ClaimPredicate::Or(vec![abs(2)].try_into().unwrap()))
            .unwrap_err()
            .is(CBPR_007)
    )
}

#[test]
fn empty_not() {
    assert!(not(ClaimPredicate::Not(None)).unwrap_err().is(CBPR_008))
}

#[test]
fn invalid_absolute() {
    assert!(and(abs(-10), rel(0)).unwrap_err().is(CBPR_009))
}

#[test]
fn invalid_relative() {
    assert!(or(abs(1), rel(-1)).unwrap_err().is(CBPR_010))
}

#[test]
fn left_subtree() {
    assert!(all_of(&[abs(-2), rel(3)]).unwrap_err().is(CBPR_009))
}

#[test]
fn right_subtree() {
    assert!(any_of(&[rel(3), abs(-2)]).unwrap_err().is(CBPR_009))
}

#[test]
fn invalid_input() {
    assert!(decode_predicate(&[0xff]).unwrap_err().is(CBPR_004))
}

#[test]
fn registered_depth_error() {
    assert_eq!(ErrorCode::lookup("CBPR_005"), Some(CBPR_005))
}

#[test]
fn claim_balance() {
    let id = ClaimableBalanceId::ClaimableBalanceIdTypeV0(Hash([2; 32]));
    let op = claim(id.clone(), other());
    assert_eq!(op.source_account, Some(other().into()));
    assert_eq!(
        op.body,
        OperationBody::ClaimClaimableBalance(ClaimClaimableBalanceOp { balance_id: id })
    );
}

#[test]
fn preserves_order_and_sources() {
    let first = Operation {
        source_account: Some(other().into()),
        body: OperationBody::SetOptions(Default::default()),
    };
    let second = Operation::default();
    let block = wrap_sponsorship(
        issuer().public_key(),
        user().public_key(),
        [first.clone(), second.clone()],
    );
    assert_eq!(block.len(), 4);
    assert_eq!(block[1], first);
    assert_eq!(block[2], second);
    assert_eq!(block[0].source_account, Some(issuer().public_key().into()));
    assert_eq!(block[3].source_account, Some(user().public_key().into()));
    assert!(matches!(
        block[0].body,
        OperationBody::BeginSponsoringFutureReserves(_)
    ));
    assert_eq!(block[3].body, OperationBody::EndSponsoringFutureReserves);
}

#[test]
fn empty_block() {
    let mux = stellar_colibri::strkey::muxed_account(&other(), 8);
    let block = wrap_addresses(&mux.to_string(), &user().public_key().to_string(), []).unwrap();
    assert_eq!(block.len(), 2);
    assert_eq!(block[0].source_account, Some(mux));
}

#[test]
fn invalid_sponsor() {
    assert!(
        wrap_addresses("bad", &other().to_string(), [])
            .unwrap_err()
            .is(SPNS_001)
    )
}

#[test]
fn invalid_sponsored() {
    assert!(
        wrap_addresses(&other().to_string(), "bad", [])
            .unwrap_err()
            .is(SPNS_002)
    )
}
#[test]
fn timestamp_overflow() {
    assert!(
        ledger_seconds(Duration::from_secs(i64::MAX as u64 + 1))
            .unwrap_err()
            .is(CBPR_001)
    )
}
