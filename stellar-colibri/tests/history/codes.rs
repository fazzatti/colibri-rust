use super::*;
use TransactionResultCode as Code;
use TransactionResultResult::*;
fn row(value: TransactionResultResult) -> TransactionResultMeta {
    let mut v = detached();
    v.result.result.result = value;
    wire::decode(wire::encode(&v).unwrap()).unwrap()
}

#[test]
fn success() {
    let r = row(TxSuccess(Default::default()));
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxSuccess);
    assert!(t.successful())
}

#[test]
fn failure() {
    let r = row(TxFailed(Default::default()));
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxFailed);
    assert!(!t.successful())
}

#[test]
fn too_early() {
    let r = row(TxTooEarly);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxTooEarly);
    assert!(!t.successful())
}

#[test]
fn too_late() {
    let r = row(TxTooLate);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxTooLate);
    assert!(!t.successful())
}

#[test]
fn missing_operation() {
    let r = row(TxMissingOperation);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxMissingOperation);
    assert!(!t.successful())
}

#[test]
fn bad_seq() {
    let r = row(TxBadSeq);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxBadSeq);
    assert_eq!(t.result_code() as i32, -5);
    assert!(!t.successful())
}

#[test]
fn bad_auth() {
    let r = row(TxBadAuth);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxBadAuth);
    assert!(!t.successful())
}

#[test]
fn insufficient_balance() {
    let r = row(TxInsufficientBalance);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxInsufficientBalance);
    assert!(!t.successful())
}

#[test]
fn missing_account() {
    let r = row(TxNoAccount);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxNoAccount);
    assert!(!t.successful())
}

#[test]
fn insufficient_fee() {
    let r = row(TxInsufficientFee);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxInsufficientFee);
    assert!(!t.successful())
}

#[test]
fn extra_auth() {
    let r = row(TxBadAuthExtra);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxBadAuthExtra);
    assert!(!t.successful())
}

#[test]
fn internal_error() {
    let r = row(TxInternalError);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxInternalError);
    assert!(!t.successful())
}

#[test]
fn not_supported() {
    let r = row(TxNotSupported);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxNotSupported);
    assert!(!t.successful())
}

#[test]
fn bad_sponsorship() {
    let r = row(TxBadSponsorship);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxBadSponsorship);
    assert!(!t.successful())
}

#[test]
fn minimum_sequence() {
    let r = row(TxBadMinSeqAgeOrGap);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxBadMinSeqAgeOrGap);
    assert!(!t.successful())
}

#[test]
fn malformed() {
    let r = row(TxMalformed);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxMalformed);
    assert!(!t.successful())
}

#[test]
fn soroban_invalid() {
    let r = row(TxSorobanInvalid);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxSorobanInvalid);
    assert!(!t.successful())
}

#[test]
fn frozen() {
    let r = row(TxFrozenKeyAccessed);
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxFrozenKeyAccessed);
    assert!(!t.successful())
}

#[test]
fn fee_bump_success() {
    let r = row(TxFeeBumpInnerSuccess(Default::default()));
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxFeeBumpInnerSuccess);
    assert_eq!(t.result_code() as i32, 1);
    assert!(t.successful())
}

#[test]
fn fee_bump_failure() {
    let r = row(TxFeeBumpInnerFailed(Default::default()));
    let t = LedgerTransaction::from_meta(&A, &r, 0).unwrap();
    assert_eq!(t.result_code(), Code::TxFeeBumpInnerFailed);
    assert!(!t.successful())
}
