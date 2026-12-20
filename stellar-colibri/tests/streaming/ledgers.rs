use super::*;
use tokio::time::Instant;
fn ledger(mock: &Rpc) -> RpcStreamer<Ledger> {
    RpcStreamer::ledger(StreamConfig {
        passphrase: Some(MAINNET.into()),
        ..config(mock)
    })
    .unwrap()
}

#[tokio::test(start_paused = true)]
async fn transient_empty_live() {
    let rpc = Rpc::new([
        health(),
        health(),
        json!({"ledgers":[]}),
        health(),
        page(99),
    ]);
    let t = Instant::now();
    let s = ledger(&rpc);
    s.start_live(once(), ignore).await.unwrap();
    assert!(t.elapsed() >= Duration::from_millis(1));
    assert_eq!(rpc.params(2), rpc.params(4));
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn single_ledger() {
    let rpc = Rpc::new([health(), health(), page(99)]);
    let s = ledger(&rpc);
    let mut items = Collect::default();
    s.start_with(Mode::Live, once(), &mut items).await.unwrap();
    assert_eq!(items.0[0].sequence(), 99);
    assert_eq!(s.next_ledger(), Some(100));
    assert_eq!(
        rpc.params(2),
        json!({"startLedger":99,"pagination":{"limit":1}})
    )
}

#[tokio::test(start_paused = true)]
async fn live_tip_pacing() {
    let rpc = Rpc::new([
        health(),
        health(),
        json!({"ledgers":[entry(99)],"latestLedger":99}),
        health(),
        page(100),
    ]);
    let s = ledger(&rpc);
    let t = Instant::now();
    s.start_live(bounds(), ignore).await.unwrap();
    assert!(t.elapsed() >= Duration::from_millis(1))
}

#[tokio::test(start_paused = true)]
async fn past_end() {
    let s = ledger(&Rpc::new([health(), health(), page(101)]));
    s.start_live(bounds().on_checkpoint(1, fail), fail)
        .await
        .unwrap();
    assert_eq!(s.next_ledger(), Some(101))
}

#[tokio::test(start_paused = true)]
async fn archive_order() {
    let mock = Rpc::new([page(99), page(100)]);
    let s = RpcStreamer::ledger(archive_config(&mock)).unwrap();
    let mut items = Collect::default();
    s.start_with(Mode::Archive, bounds(), &mut items)
        .await
        .unwrap();
    assert_eq!(
        items.0.iter().map(Ledger::sequence).collect::<Vec<_>>(),
        [99, 100]
    );
    assert_eq!(s.next_ledger(), Some(101))
}

#[tokio::test(start_paused = true)]
async fn archive_checkpoint_interval() {
    let mock = Rpc::new([page(99), page(100)]);
    let s = RpcStreamer::ledger(archive_config(&mock)).unwrap();
    let log = Log::default();
    s.start_archive(bounds().on_checkpoint(2, checkpoint(&log)), ignore)
        .await
        .unwrap();
    assert_eq!(&*log.lock().unwrap(), &[100])
}

#[tokio::test(start_paused = true)]
async fn archive_empty() {
    let mock = Rpc::new([json!({}), page(100)]);
    let s = RpcStreamer::ledger(archive_config(&mock)).unwrap();
    let log = Log::default();
    s.start_archive(bounds().on_checkpoint(1, checkpoint(&log)), ignore)
        .await
        .unwrap();
    assert_eq!(&*log.lock().unwrap(), &[100])
}

#[tokio::test(start_paused = true)]
async fn archive_limit() {
    let s = RpcStreamer::ledger(archive_config(&Rpc::new([page(101)]))).unwrap();
    s.start_archive(bounds().on_checkpoint(1, fail), fail)
        .await
        .unwrap();
    assert_eq!(s.next_ledger(), Some(101))
}

#[tokio::test(start_paused = true)]
async fn archive_skip() {
    let r = Rpc::default();
    r.push(Err(RPC_005.failure()));
    r.push(Ok(page(100)));
    let s = RpcStreamer::ledger(archive_config(&r)).unwrap();
    let mut got = vec![];
    s.start_archive(bounds().on_error(|e, n| n == 99 && e.is(RPC_005)), |l| {
        got.push(l.sequence());
        ignore(l)
    })
    .await
    .unwrap();
    assert_eq!(got, [100]);
    assert_eq!(s.next_ledger(), Some(101))
}

#[tokio::test(start_paused = true)]
async fn archive_reject() {
    let s = RpcStreamer::ledger(archive_config(&Rpc::new([page(99)]))).unwrap();
    let e = s
        .start_archive(bounds().on_error(|_, _| false), fail)
        .await
        .unwrap_err();
    assert_eq!(e.message, "consumer rejected");
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn archive_stop_in_callback() {
    let mock = Rpc::new([page(99)]);
    let s = RpcStreamer::ledger(archive_config(&mock)).unwrap();
    s.start_archive(bounds(), |l| {
        s.stop();
        ignore(l)
    })
    .await
    .unwrap();
    assert_eq!(mock.called(), ["getLedgers"]);
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn network_is_bound() {
    let rpc = Rpc::default();
    let row = parse_ledger(&rpc.rpc(), raw(V0), Some(MAINNET))
        .await
        .unwrap();
    assert!(row.transaction_count().unwrap() > 0);
    assert!(rpc.called().is_empty())
}

#[tokio::test(start_paused = true)]
async fn discovery_cache_per_client() {
    let a = Rpc::new([json!({"passphrase":MAINNET})]);
    let b = Rpc::new([json!({"passphrase":"test"})]);
    let rpc = a.rpc();
    let other = b.rpc();
    parse_ledger(&rpc, entry(1), None).await.unwrap();
    parse_ledger(&rpc.clone(), entry(2), None).await.unwrap();
    parse_ledger(&other, entry(3), None).await.unwrap();
    assert_eq!(a.called(), ["getNetwork"]);
    assert_eq!(b.called(), ["getNetwork"])
}

#[tokio::test(start_paused = true)]
async fn retry_discovery_failure() {
    let a = Rpc::default();
    a.push(Err(RPC_002.failure()));
    a.push(Ok(json!({"passphrase":MAINNET})));
    let rpc = a.rpc();
    let e = parse_ledger(&rpc, entry(1), None).await.unwrap_err();
    assert!(e.is(RPC_025));
    assert!(std::error::Error::source(&e).is_some());
    parse_ledger(&rpc, entry(2), None).await.unwrap();
    assert_eq!(a.called(), ["getNetwork", "getNetwork"])
}

#[tokio::test(start_paused = true)]
async fn rejects_missing_passphrase() {
    let rpc = Rpc::new([json!({})]).rpc();
    assert!(
        parse_ledger(&rpc, entry(1), None)
            .await
            .unwrap_err()
            .is(RPC_026)
    )
}

#[tokio::test(start_paused = true)]
async fn retries_after_empty() {
    let a = Rpc::new([json!({"passphrase":""}), json!({"passphrase":MAINNET})]);
    let rpc = a.rpc();
    assert!(
        parse_ledger(&rpc, entry(1), None)
            .await
            .unwrap_err()
            .is(RPC_026)
    );
    assert_eq!(
        parse_ledger(&rpc, entry(2), None).await.unwrap().sequence(),
        2
    )
}

#[tokio::test(start_paused = true)]
async fn archive_interval() {
    let mock = Rpc::new([page(99), page(100)]);
    let opts = StreamOptions {
        archival_interval: Duration::from_secs(10),
        ..fast()
    };
    let s = RpcStreamer::ledger(archive_config(&mock).with_options(opts)).unwrap();
    let t = Instant::now();
    s.start_archive(bounds(), ignore).await.unwrap();
    assert_eq!(t.elapsed(), Duration::from_secs(10))
}

#[tokio::test(start_paused = true)]
async fn default_ledger_wait() {
    let rpc = Rpc::new([
        health(),
        health(),
        json!({"ledgers":[]}),
        health(),
        page(99),
        json!({"passphrase":MAINNET}),
    ]);
    let s = RpcStreamer::ledger(rpc.rpc()).unwrap();
    let t = Instant::now();
    s.start_live(once(), ignore).await.unwrap();
    assert_eq!(t.elapsed(), Duration::from_secs(5))
}

#[tokio::test(start_paused = true)]
async fn reject_live_regression() {
    let s = ledger(&Rpc::new([health(), health(), page(98)]));
    assert!(
        s.start_live(bounds(), ignore)
            .await
            .unwrap_err()
            .is(RPC_006)
    )
}

#[tokio::test(start_paused = true)]
async fn reject_archive_regression() {
    let s = RpcStreamer::ledger(archive_config(&Rpc::new([page(98)]))).unwrap();
    assert!(
        s.start_archive(once(), ignore)
            .await
            .unwrap_err()
            .is(RPC_006)
    )
}

#[tokio::test(start_paused = true)]
async fn live_unknown_network() {
    let s = RpcStreamer::ledger(config(&Rpc::new([
        health(),
        health(),
        page(99),
        json!({"passphrase":null}),
    ])))
    .unwrap();
    assert!(s.start_live(once(), ignore).await.unwrap_err().is(RPC_026))
}

#[tokio::test(start_paused = true)]
async fn malformed_archive_entry() {
    let s = RpcStreamer::ledger(archive_config(&Rpc::new([
        json!({"ledgers":[{"sequence":99}]}),
    ])))
    .unwrap();
    assert!(
        s.start_archive(bounds(), ignore)
            .await
            .unwrap_err()
            .is(LDP_001)
    )
}

#[tokio::test(start_paused = true)]
async fn live_callback_fatal() {
    let s = ledger(&Rpc::new([health(), health(), page(99)]));
    assert!(s.start_live(once(), fail).await.unwrap_err().is(RPC_006))
}

#[tokio::test(start_paused = true)]
async fn archive_checkpoint_fatal() {
    let s = RpcStreamer::ledger(archive_config(&Rpc::new([page(99)]))).unwrap();
    let e = s
        .start_archive(
            bounds().on_checkpoint(1, fail).on_error(|_, _| true),
            ignore,
        )
        .await
        .unwrap_err();
    assert!(e.is(RPC_023));
    assert_eq!(s.next_ledger(), Some(99))
}
