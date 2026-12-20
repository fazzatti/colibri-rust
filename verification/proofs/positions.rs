use super::kernel::{PositionError, pack, unpack};

#[kani::proof]
fn valid_position_round_trips() {
    let ledger: u32 = kani::any();
    let tx: u32 = kani::any();
    let op: u32 = kani::any();
    let sep35 = kani::any();
    kani::assume(ledger < 1 << 31);
    kani::assume(tx > 0 && tx < 1 << 20);
    kani::assume(op > 0 && op < 1 << 12);
    let id = pack(ledger, tx, op, sep35).expect("valid field widths");
    assert!(id <= i64::MAX as u64, "operation IDs are signed-safe");
    assert!(
        unpack(id, sep35) == (ledger, tx, op),
        "all position fields survive packing"
    );
    let rpc = pack(ledger, tx, op, false).unwrap();
    let standard = pack(ledger, tx, op, true).unwrap();
    assert!(rpc + 1 == standard, "SEP-35 offsets exactly one operation");
}

#[kani::proof]
fn invalid_position_rejected_before_packing() {
    let ledger: u32 = kani::any();
    let tx: u32 = kani::any();
    let op: u32 = kani::any();
    let r = pack(ledger, tx, op, kani::any());
    if ledger > 2147483647 {
        assert!(
            r == Err(PositionError::Ledger),
            "oversized ledger rejected before shifting"
        );
    } else if !(1..=1048575).contains(&tx) {
        assert!(
            r == Err(PositionError::Transaction),
            "invalid transaction order rejected"
        );
    } else if !(1..=4095).contains(&op) {
        assert!(
            r == Err(PositionError::Operation),
            "invalid operation order rejected"
        );
    } else {
        assert!(r.is_ok(), "all valid positions admitted");
    }
}

#[kani::proof]
fn position_order_lexicographic() {
    let (l1, t1, o1) = kani::any();
    let (l2, t2, o2) = kani::any();
    let kind = kani::any();
    if let (Ok(x), Ok(y)) = (pack(l1, t1, o1, kind), pack(l2, t2, o2, kind)) {
        assert!(
            x.cmp(&y) == (l1, t1, o1).cmp(&(l2, t2, o2)),
            "packed order matches ledger order"
        );
    }
}
