use super::*;
use std::future::{Ready, ready};
use stellar_colibri::Result;
fn header() -> LedgerHeaderHistoryEntry {
    LedgerHeaderHistoryEntry {
        header: LedgerHeader {
            ledger_seq: 315,
            scp_value: StellarValue {
                close_time: TimePoint(1752133211),
                ..Default::default()
            },
            ..Default::default()
        },
        ..Default::default()
    }
}
fn result() -> TransactionResultPair {
    TransactionResultPair {
        transaction_hash: Hash([11; 32]),
        result: TransactionResult {
            result: TransactionResultResult::TxSuccess(Default::default()),
            ..Default::default()
        },
    }
}
fn meta() -> TransactionMeta {
    let system = ContractEvent {
        contract_id: None,
        type_: ContractEventType::System,
        ..payload(vec![symbol("fee")], ScVal::I64(100))
    };
    let contract = payload(vec![symbol("payment"), address()], ScVal::from(50i128));
    let op = OperationMetaV2 {
        events: vec![system, contract].try_into().unwrap(),
        ..Default::default()
    };
    TransactionMeta::V4(TransactionMetaV4 {
        operations: vec![Default::default(), op].try_into().unwrap(),
        ..Default::default()
    })
}
fn first() -> LedgerCloseMeta {
    let row = TransactionResultMeta {
        result: result(),
        tx_apply_processing: meta(),
        ..Default::default()
    };
    LedgerCloseMeta::V1(LedgerCloseMetaV1 {
        ledger_header: header(),
        tx_processing: vec![row].try_into().unwrap(),
        ..Default::default()
    })
}
fn second_with(result: TransactionResultPair, meta: TransactionMeta) -> LedgerCloseMeta {
    let row = TransactionResultMetaV1 {
        result,
        tx_apply_processing: meta,
        ..Default::default()
    };
    LedgerCloseMeta::V2(LedgerCloseMetaV2 {
        ledger_header: header(),
        tx_processing: vec![row.clone(), row].try_into().unwrap(),
        ..Default::default()
    })
}
fn second() -> LedgerCloseMeta {
    second_with(result(), meta())
}
fn one(v: &LedgerCloseMeta) -> Event {
    ledger_events(v, &[]).unwrap().next().unwrap().unwrap()
}
fn collect(v: &LedgerCloseMeta) -> Result<Vec<Event>> {
    ledger_events(v, &[])?.collect()
}
fn accepted(_: Event) -> Ready<Result<()>> {
    ready(Ok(()))
}

#[test]
fn v1() {
    assert!(is_ledger_close_meta_v1(&first()))
}

#[test]
fn v1_rejects_v2() {
    assert!(!is_ledger_close_meta_v1(&second()))
}

#[test]
fn v1_rejects_v0() {
    assert!(!is_ledger_close_meta_v1(&LedgerCloseMeta::default()))
}

#[test]
fn v2() {
    assert!(is_ledger_close_meta_v2(&second()))
}

#[test]
fn v2_rejects_v1() {
    assert!(!is_ledger_close_meta_v2(&first()))
}

#[test]
fn v2_rejects_v0() {
    assert!(!is_ledger_close_meta_v2(&LedgerCloseMeta::default()))
}

#[test]
fn truncated_version() {
    assert!(decode_event_ledger(&[0]).unwrap_err().is(EVP_001))
}

#[test]
fn broken_xdr() {
    assert!(
        decode_event_ledger(&1i32.to_be_bytes())
            .unwrap_err()
            .is(EVP_001)
    )
}

#[tokio::test]
async fn unsupported_genesis_version() {
    assert!(
        parse_events_from_ledger_close_meta(
            &LedgerCloseMeta::default(),
            &[],
            accepted as fn(Event) -> Ready<Result<()>>
        )
        .await
        .unwrap_err()
        .is(EVP_002)
    )
}

#[test]
fn future_version() {
    assert!(
        decode_event_ledger(&3i32.to_be_bytes())
            .unwrap_err()
            .is(EVP_002)
    )
}

#[tokio::test]
async fn before_v4() {
    let v = second_with(result(), TransactionMeta::V3(Default::default()));
    assert!(
        parse_events_from_ledger_close_meta(&v, &[], accepted as fn(Event) -> Ready<Result<()>>)
            .await
            .unwrap_err()
            .is(EVP_003)
    )
}

#[tokio::test]
async fn visit_first() {
    let mut events = vec![];
    parse_events_from_ledger_close_meta(&first(), &[], |e| {
        events.push(e);
        ready(Ok(()))
    })
    .await
    .unwrap();
    assert_eq!(events.len(), 2);
    assert!(events[0].id < events[1].id)
}

#[tokio::test]
async fn visit_second() {
    let mut events = vec![];
    parse_events_from_ledger_close_meta(&second(), &[], |e| {
        events.push(e);
        ready(Ok(()))
    })
    .await
    .unwrap();
    assert_eq!(events.len(), 4);
    assert!(events[1].id < events[2].id)
}

#[test]
fn ledger_sequence() {
    let e = one(&first());
    assert_eq!(e.ledger, 315);
    assert_eq!(e.id.position().ledger_sequence, 315)
}

#[test]
fn close_time() {
    assert_eq!(one(&second()).ledger_closed_at, "1752133211")
}

#[test]
fn transaction_hash() {
    assert_eq!(one(&first()).tx_hash, "0b".repeat(32))
}

#[test]
fn transaction_ordinal() {
    let v = collect(&second()).unwrap();
    assert_eq!(v[2].transaction_index, 2);
    assert_eq!(v[2].id.position().transaction_order, 2)
}

#[test]
fn operation_ordinal() {
    let e = one(&first());
    assert_eq!(e.operation_index, 2);
    assert_eq!(e.id.position().operation_index, 2)
}

#[test]
fn event_type() {
    let v = collect(&first()).unwrap();
    assert_eq!(v[0].event_type, EventType::System);
    assert_eq!(v[1].event_type, EventType::Contract)
}

#[test]
fn success() {
    assert_eq!(one(&first()).in_successful_contract_call, Some(true))
}

#[test]
fn bump_success() {
    let mut r = result();
    r.result.result = TransactionResultResult::TxFeeBumpInnerSuccess(Default::default());
    assert_eq!(
        one(&second_with(r, meta())).in_successful_contract_call,
        Some(true)
    )
}

#[test]
fn failure() {
    let mut r = result();
    r.result.result = TransactionResultResult::TxFailed(Default::default());
    assert_eq!(
        one(&second_with(r, meta())).in_successful_contract_call,
        Some(false)
    )
}

#[test]
fn no_contract() {
    assert!(one(&first()).contract_id.is_none())
}

#[test]
fn with_contract() {
    assert_eq!(collect(&first()).unwrap()[1].contract_id, Some(id()))
}

#[test]
fn empty_filters() {
    assert_eq!(collect(&first()).unwrap().len(), 2)
}

#[tokio::test]
async fn no_restriction() {
    parse_events_from_ledger_close_meta(&second(), &[], accepted as fn(Event) -> Ready<Result<()>>)
        .await
        .unwrap()
}

#[test]
fn filter_maintains_original_position() {
    let v = first();
    let f = EventFilter::new().of_type(EventType::Contract);
    let matches = ledger_events(&v, &[f])
        .unwrap()
        .collect::<Result<Vec<_>>>()
        .unwrap();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].id, EventId::from_parts(315, 1, 2, 2).unwrap())
}

#[tokio::test]
async fn no_matches() {
    let mut count = 0;
    let f = EventFilter::new()
        .of_type(EventType::Contract)
        .contract(other());
    parse_events_from_ledger_close_meta(&first(), &[f], |_| {
        count += 1;
        ready(Ok(()))
    })
    .await
    .unwrap();
    assert_eq!(count, 0)
}

#[test]
fn decode_valid() {
    let m = second();
    assert_eq!(decode_event_ledger(&wire::encode(&m).unwrap()).unwrap(), m)
}

#[tokio::test]
async fn callback_failure_stops_stream() {
    let mut count = 0;
    let err = parse_events_from_ledger_close_meta(&second(), &[], |_| {
        count += 1;
        ready(Err(EVT_005.failure()))
    })
    .await
    .unwrap_err();
    assert_eq!(count, 1);
    assert!(err.is(EVT_005))
}

#[tokio::test]
async fn failure_from_filter() {
    let filter = EventFilter::new().topic(vec![]);
    let e = parse_events_from_ledger_close_meta(
        &first(),
        &[filter],
        accepted as fn(Event) -> Ready<Result<()>>,
    )
    .await
    .unwrap_err();
    assert!(e.is(EVF_003))
}

#[test]
fn invalid_event_type() {
    let mut m = meta();
    let TransactionMeta::V4(v) = &mut m else {
        panic!()
    };
    v.operations
        .iter_mut()
        .nth(1)
        .unwrap()
        .events
        .iter_mut()
        .next()
        .unwrap()
        .type_ = ContractEventType::Diagnostic;
    assert!(collect(&second_with(result(), m)).unwrap_err().is(EVT_003))
}

#[test]
fn invalid_position() {
    let mut m = first();
    let LedgerCloseMeta::V1(v) = &mut m else {
        panic!()
    };
    v.ledger_header.header.ledger_seq = u32::MAX;
    assert!(collect(&m).unwrap_err().is(TOID_001))
}
fn rejecting(_: Event) -> Ready<Result<()>> {
    ready(Err(EVT_007.failure()))
}

#[tokio::test]
async fn direct_handler_preserves_cause() {
    let e = parse_events_from_ledger_close_meta(
        &first(),
        &[],
        rejecting as fn(Event) -> Ready<Result<()>>,
    )
    .await
    .unwrap_err();
    assert!(e.is(EVT_007))
}
#[test]
fn archived_fee_bump_failure() {
    let mut r = result();
    r.result.result = TransactionResultResult::TxFeeBumpInnerFailed(Default::default());
    let events = collect(&second_with(r, meta())).unwrap();
    assert_eq!(events.len(), 4);
    assert!(
        events
            .iter()
            .all(|e| e.in_successful_contract_call == Some(false))
    )
}

#[test]
fn archived_success() {
    let events = collect(&second_with(result(), meta())).unwrap();
    assert_eq!(events.len(), 4);
    assert!(
        events
            .iter()
            .all(|event| event.in_successful_contract_call == Some(true))
    );
}

#[test]
fn archived_failure() {
    let mut pair = result();
    pair.result.result = TransactionResultResult::TxFailed(Default::default());
    let events = collect(&second_with(pair, meta())).unwrap();
    assert_eq!(events.len(), 4);
    assert!(
        events
            .iter()
            .all(|event| event.in_successful_contract_call == Some(false))
    );
}

#[test]
fn archived_fee_bump_success() {
    let mut pair = result();
    pair.result.result = TransactionResultResult::TxFeeBumpInnerSuccess(Default::default());
    let events = collect(&second_with(pair, meta())).unwrap();
    assert_eq!(events.len(), 4);
    assert!(
        events
            .iter()
            .all(|event| event.in_successful_contract_call == Some(true))
    );
}
