use super::*;
use stellar_colibri::{ScVal, event::EventId, wire};
use tokio::time::Instant;

fn event(ledger: u32, n: i64) -> Value {
    json!({"type":"contract","id":EventId::from_parts(ledger,1,1,n).unwrap(),"ledger":ledger,"ledgerClosedAt":"1730000000",
 "transactionIndex":1,"operationIndex":1,"inSuccessfulContractCall":true,"txHash":"ab".repeat(32),
 "topic":[],"value":wire::base64(&ScVal::I64(n)).unwrap()})
}
fn events(r: &Rpc) -> RpcStreamer<Event> {
    RpcStreamer::event(config(r), vec![]).unwrap()
}
fn single(n: i64) -> Value {
    json!({"latestLedger":104,"events":[event(99,n)]})
}
fn first() -> Value {
    json!({"latestLedger":104,"events":[event(99,1)],"cursor":"a"})
}

#[tokio::test(start_paused = true)]
async fn earlier_and_duplicate_events() {
    let rpc = Rpc::new([
        health(),
        health(),
        json!({"latestLedger":104,"events":[event(98,1),event(99,2),event(99,2)]}),
    ]);
    let mut got = Collect::default();
    events(&rpc)
        .start_with(Mode::Live, once(), &mut got)
        .await
        .unwrap();
    assert_eq!(got.0.len(), 1);
    assert_eq!(got.0[0].scval_value, ScVal::I64(2))
}

#[tokio::test(start_paused = true)]
async fn paging() {
    let rpc = Rpc::new([health(), health(), first(), single(2)]);
    let s = events(&rpc);
    let mut got = Collect::default();
    s.start_with(Mode::Live, once(), &mut got).await.unwrap();
    assert_eq!(got.0.len(), 2);
    assert_eq!(
        rpc.params(2),
        json!({"startLedger":99,"endLedger":100,"filters":[],"pagination":{"limit":10}})
    );
    assert_eq!(
        rpc.params(3),
        json!({"filters":[],"pagination":{"limit":10,"cursor":"a"}})
    );
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn wait_for_event_index() {
    let r = Rpc::new([
        health(),
        health(),
        json!({"events":[],"latestLedger":98,"cursor":"a"}),
        health(),
        single(1),
    ]);
    let s = events(&r);
    let t = Instant::now();
    let log = Log::default();
    s.start_live(once().on_checkpoint(1, checkpoint(&log)), ignore)
        .await
        .unwrap();
    assert!(t.elapsed() >= Duration::from_millis(1));
    assert_eq!(&*log.lock().unwrap(), &[99]);
    assert_eq!(r.params(2), r.params(4))
}

#[tokio::test(start_paused = true)]
async fn wait_after_tip() {
    let r = Rpc::new([
        health(),
        health(),
        json!({"events":[],"latestLedger":99}),
        health(),
        json!({"events":[],"latestLedger":100}),
    ]);
    let s = events(&r);
    let t = Instant::now();
    s.start_live(bounds(), ignore).await.unwrap();
    assert!(t.elapsed() >= Duration::from_millis(1));
    assert_eq!(r.params(4)["startLedger"], 100)
}

#[tokio::test(start_paused = true)]
async fn later_ledger_does_not_cross_boundary() {
    let r = Rpc::new([
        health(),
        health(),
        json!({"events":[event(99,1),event(100,2)],"cursor":"next","latestLedger":107}),
    ]);
    let s = events(&r);
    let mut got = Collect::default();
    s.start_with(Mode::Live, once(), &mut got).await.unwrap();
    assert_eq!(got.0.len(), 1);
    assert_eq!(got.0[0].ledger, 99);
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn filters_passed_to_all_pages() {
    let r = Rpc::new([health(), health(), first(), single(2)]);
    let filter = EventFilter::new().of_type(EventType::Contract);
    let s = RpcStreamer::event(config(&r), vec![filter]).unwrap();
    s.start_live(once(), ignore).await.unwrap();
    assert_eq!(r.params(2)["filters"], json!([{"type":"contract"}]));
    assert_eq!(r.params(2)["filters"], r.params(3)["filters"])
}

#[tokio::test(start_paused = true)]
async fn no_id_eviction() {
    let page = (1..=35).map(|i| event(99, i)).collect::<Vec<_>>();
    let r = Rpc::new([
        health(),
        health(),
        json!({"latestLedger":104,"events":page,"cursor":"second"}),
        json!({"latestLedger":104,"events":[event(99,1),event(99,36)]}),
    ]);
    let s = events(&r);
    let mut got = Collect::default();
    s.start_with(Mode::Auto, once(), &mut got).await.unwrap();
    assert_eq!(got.0.len(), 36);
    assert_eq!(got.0[35].scval_value, ScVal::I64(36))
}

#[tokio::test(start_paused = true)]
async fn event_failure_then_next() {
    let r = Rpc::new([health(), health()]);
    r.push(Err(RPC_004.failure()));
    r.push(Ok(health()));
    r.push(Ok(json!({"latestLedger":104,"events":[event(100,1)]})));
    let s = events(&r);
    let mut got = Collect::default();
    s.start_with(
        Mode::Live,
        bounds().on_error(|e, n| e.is(RPC_004) && n == 99),
        &mut got,
    )
    .await
    .unwrap();
    assert_eq!(got.0[0].ledger, 100)
}

#[tokio::test(start_paused = true)]
async fn event_decline() {
    let r = Rpc::new([health(), health(), single(1)]);
    let s = events(&r);
    let e = s
        .start_live(once().on_error(|_, _| false), fail)
        .await
        .unwrap_err();
    assert!(e.is(RPC_006));
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn unhandled_event_error() {
    let r = Rpc::new([health(), health(), single(1)]);
    let s = events(&r);
    assert_eq!(
        s.start_live(once(), fail).await.unwrap_err().message,
        "consumer rejected"
    )
}

#[tokio::test(start_paused = true)]
async fn wait_for_page() {
    let r = Rpc::new([health(), health(), first(), single(2)]);
    let s = RpcStreamer::event(r.rpc(), vec![]).unwrap();
    let t = Instant::now();
    s.start_live(once(), ignore).await.unwrap();
    assert_eq!(t.elapsed(), Duration::from_millis(100))
}

#[tokio::test(start_paused = true)]
async fn invalid_event() {
    let mut page = single(1);
    page["events"][0]["type"] = json!("not-real");
    let r = Rpc::new([health(), health(), page]);
    let s = events(&r);
    assert!(s.start_live(once(), ignore).await.unwrap_err().is(EVT_003))
}

#[tokio::test(start_paused = true)]
async fn repeated_page_cycle() {
    let r = Rpc::new([health(), health(), first(), first()]);
    let s = events(&r);
    let mut got = Collect::default();
    let err = s
        .start_with(Mode::Live, once(), &mut got)
        .await
        .unwrap_err();
    assert!(err.is(RPC_004));
    assert_eq!(s.next_ledger(), Some(99));
    assert_eq!(got.0.len(), 1)
}

#[tokio::test(start_paused = true)]
async fn empty_cursor_completes() {
    let r = Rpc::new([
        health(),
        health(),
        json!({"events":[event(99,1)],"latestLedger":104,"cursor":""}),
    ]);
    let s = events(&r);
    s.start_live(once(), ignore).await.unwrap();
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn abort_during_page() {
    let r = Rpc::new([
        health(),
        health(),
        json!({"events":[event(99,1),event(99,2)],"latestLedger":104}),
    ]);
    let s = events(&r);
    let mut got = vec![];
    s.start_live(once().on_checkpoint(1, fail), |e| {
        got.push(e.id);
        s.stop();
        ignore(e)
    })
    .await
    .unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn cancel_paging_wait() {
    let r = Rpc::new([health(), health(), first()]);
    let s = RpcStreamer::event(r.rpc(), vec![]).unwrap();
    let (result, ()) = tokio::join!(s.start_live(once().on_checkpoint(1, fail), ignore), async {
        tokio::task::yield_now().await;
        s.stop()
    });
    result.unwrap();
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn invalid_archive_data() {
    let s = RpcStreamer::event(archive_config(&Rpc::new([page(99)])), vec![]).unwrap();
    assert!(
        s.start_archive(once(), ignore)
            .await
            .unwrap_err()
            .is(LDP_003)
    )
}

#[tokio::test(start_paused = true)]
async fn missing_meta() {
    let s =
        RpcStreamer::event(archive_config(&Rpc::new([json!({"ledgers":[{}]})])), vec![]).unwrap();
    assert!(
        s.start_archive(once(), ignore)
            .await
            .unwrap_err()
            .is(RPC_006)
    )
}

#[tokio::test(start_paused = true)]
async fn failed_archive_connection() {
    let r = Rpc::default();
    r.push(Err(RPC_005.failure()));
    let s = RpcStreamer::event(archive_config(&r), vec![]).unwrap();
    assert!(
        s.start_archive(once(), ignore)
            .await
            .unwrap_err()
            .is(RPC_005)
    )
}

#[tokio::test(start_paused = true)]
async fn invalid_archive_version() {
    let s = RpcStreamer::event(archive_config(&Rpc::new([captured(V0)])), vec![]).unwrap();
    let result = s
        .start_archive(StartOptions::range(30000000, 30000000), ignore)
        .await;
    assert!(result.is_err())
}

// Captured from rpc.lightsail.network on 2026-12-20, ledger 66087725.
#[test]
fn live_fee_event_without_success_marker() {
    let e=Event::from_json(json!({"type": "contract", "ledger": 66087725, "ledgerClosedAt": "2026-12-20T01:26:36Z", "contractId": "CAS3J7GYLGXMF6TDJBBYYSE3HQ6BBSMLNUQ34T6TZMYMW2EVH34XOWMA", "id": "0283844617542041600-0000000000", "operationIndex": 0, "transactionIndex": 0, "txHash": "51cafa11a9f946d170c832a2fe5f777d67d68347b9c5e48c6df5e3ba1ffd3299", "topic": ["AAAADwAAAANmZWUA", "AAAAEgAAAAAAAAAA863YnAZB61zRlFkLn6ltGuZj269VgkPqnXUGDHQX3cU="], "value": "AAAACgAAAAAAAAAAAAAAAAAAAGQ="})).unwrap();
    assert_eq!(e.ledger, 66087725);
    assert!(e.in_successful_contract_call.is_none());
    assert_eq!(e.scval_value, ScVal::from(100i128))
}
#[tokio::test]
async fn no_contract_or_topics() {
    let mut data = event(99, 1);
    data["contractId"] = json!("");
    data["topic"] = Value::Null;
    let e = Event::from_json(data).unwrap();
    assert_eq!(e.contract_id, None);
    assert!(e.scval_topics.is_empty())
}

#[tokio::test]
async fn null_list_is_drained() {
    let rpc = Rpc::new([health(), health(), json!({"latestLedger":99,"events":null})]);
    let s = events(&rpc);
    s.start_live(once(), fail).await.unwrap();
    assert_eq!(s.next_ledger(), Some(100))
}
