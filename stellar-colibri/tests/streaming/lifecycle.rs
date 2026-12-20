use super::*;
use tokio::time::{Instant, sleep};

#[tokio::test(start_paused = true)]
async fn checkpoint_live() {
    let r = Rpc::new([health(), health(), health()]);
    let log = Log::default();
    standard(&r)
        .start_live(bounds().on_checkpoint(5, checkpoint(&log)), ignore)
        .await
        .unwrap();
    assert_eq!(&*log.lock().unwrap(), &[100])
}

#[tokio::test(start_paused = true)]
async fn checkpoint_auto() {
    let r = Rpc::new([health(), health(), health()]);
    let log = Log::default();
    standard(&r)
        .start(bounds().on_checkpoint(1, checkpoint(&log)), ignore)
        .await
        .unwrap();
    assert_eq!(&*log.lock().unwrap(), &[99, 100])
}

#[tokio::test(start_paused = true)]
async fn checkpoint_archive() {
    let s = custom(archive_config(&Rpc::default()));
    let log = Log::default();
    s.start_archive(bounds().on_checkpoint(1, checkpoint(&log)), ignore)
        .await
        .unwrap();
    assert_eq!(&*log.lock().unwrap(), &[99, 100])
}

#[tokio::test(start_paused = true)]
async fn checkpoint_every_hundred_by_default() {
    let log = Log::default();
    let opts = StartOptions {
        on_checkpoint: Some(Arc::new({
            let record = checkpoint(&log);
            move |n| Box::pin(record(n))
        })),
        ..bounds()
    };
    let r = Rpc::new([health(), health(), health()]);
    standard(&r).start(opts, ignore).await.unwrap();
    assert_eq!(&*log.lock().unwrap(), &[100])
}

#[tokio::test(start_paused = true)]
async fn skip_single_live() {
    let s = standard(&Rpc::new([health(), health(), health()]));
    let log = Log::default();
    let opts = bounds()
        .on_error(|e, n| n == 99 && e.is(RPC_006))
        .on_checkpoint(1, checkpoint(&log));
    s.start_live(opts, |n| async move {
        if n == 99 { fail(n).await } else { Ok(()) }
    })
    .await
    .unwrap();
    assert_eq!(s.next_ledger(), Some(101));
    assert_eq!(&*log.lock().unwrap(), &[100])
}

#[tokio::test(start_paused = true)]
async fn consumer_failure_live() {
    let s = standard(&Rpc::new([health(), health()]));
    let e = s.start_live(once(), fail).await.unwrap_err();
    assert_eq!(e.message, "consumer rejected");
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn live_declined() {
    let s = standard(&Rpc::new([health(), health()]));
    let e = s
        .start_live(once().on_error(|_, _| false), fail)
        .await
        .unwrap_err();
    assert!(e.is(RPC_006));
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn skip_live_in_auto() {
    let s = standard(&Rpc::new([health(), health()]));
    s.start(once().on_error(|e, n| n == 99 && e.is(RPC_006)), fail)
        .await
        .unwrap();
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn skip_archive_in_auto() {
    let s = custom(
        config(&Rpc::new([window(99, 104), window(99, 104)])).with_archive(Rpc::default().rpc()),
    );
    s.start(once().on_error(|e, n| n == 99 && e.is(RPC_006)), fail)
        .await
        .unwrap();
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn archive_fatal_in_auto() {
    let s = custom(
        config(&Rpc::new([window(99, 104), window(99, 104)])).with_archive(Rpc::default().rpc()),
    );
    let e = s.start(once(), fail).await.unwrap_err();
    assert_eq!(e.message, "consumer rejected");
    assert_eq!(s.next_ledger(), Some(99))
}
struct Inspect;
#[async_trait]
impl ArchiveIngestor<u32> for Inspect {
    async fn ingest_archive(
        &self,
        c: &mut IngestContext<'_, u32>,
        seq: u32,
        _: u32,
    ) -> Result<u32> {
        assert!(c.is_running());
        assert!(!c.signal().is_cancelled());
        let e = RPC_005.failure();
        if c.allows_skip(&e, seq) {
            Ok(seq + 1)
        } else {
            Err(e)
        }
    }
}

#[tokio::test(start_paused = true)]
async fn archive_observes_handler() {
    let s = custom(archive_config(&Rpc::default())).with_archive_ingestor(Inspect);
    s.start_archive(once().on_error(|e, n| e.is(RPC_005) && n == 99), ignore)
        .await
        .unwrap();
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn auto_archive_only_evaluates_error_once() {
    let s = custom(
        config(&Rpc::new([window(99, 104), window(99, 104)])).with_archive(Rpc::default().rpc()),
    )
    .with_archive_ingestor(Inspect);
    let log = Log::default();
    let observed = log.clone();
    let opts = once().on_error(move |_, n| {
        observed.lock().unwrap().push(n);
        false
    });
    assert!(s.start(opts, ignore).await.unwrap_err().is(RPC_005));
    assert_eq!(&*log.lock().unwrap(), &[99])
}

#[tokio::test(start_paused = true)]
async fn error_at_second_historical_ledger() {
    let s = custom(
        config(&Rpc::new([window(99, 104), window(99, 104)])).with_archive(Rpc::default().rpc()),
    );
    s.start(bounds().on_error(|_, n| n == 100), |n| async move {
        if n == 100 { fail(n).await } else { Ok(()) }
    })
    .await
    .unwrap();
    assert_eq!(s.next_ledger(), Some(101))
}

#[test]
fn no_handler() {
    assert!(!once().allows_skip(&RPC_006.failure(), 99))
}

#[test]
fn explicit_continuation() {
    let log = Log::default();
    let observed = log.clone();
    let options = once().on_error(move |_, n| {
        observed.lock().unwrap().push(n);
        true
    });
    assert!(options.allows_skip(&RPC_005.failure(), 99));
    assert_eq!(&*log.lock().unwrap(), &[99])
}

#[test]
fn accepts_skip() {
    assert!(
        once()
            .on_error(|_, _| true)
            .allows_skip(&RPC_005.failure(), 99)
    )
}

#[test]
fn refuses_skip() {
    assert!(
        !once()
            .on_error(|_, _| false)
            .allows_skip(&RPC_004.failure(), 99)
    )
}

#[tokio::test(start_paused = true)]
async fn live_ingestion_error() {
    let rpc = Rpc::new([health(), health()]);
    rpc.push(Err(RPC_004.failure()));
    let s = RpcStreamer::ledger(config(&rpc)).unwrap();
    assert!(s.start_live(once(), ignore).await.unwrap_err().is(RPC_004))
}

#[tokio::test(start_paused = true)]
async fn live_reject_ingestion_error() {
    let rpc = Rpc::new([health(), health()]);
    rpc.push(Err(RPC_004.failure()));
    let s = RpcStreamer::ledger(config(&rpc)).unwrap();
    assert!(
        s.start_live(once().on_error(|_, _| false), ignore)
            .await
            .unwrap_err()
            .is(RPC_004)
    )
}

#[tokio::test(start_paused = true)]
async fn archive_ingestion_error_auto() {
    let live = Rpc::new([window(99, 104), window(99, 104)]);
    let history = Rpc::default();
    history.push(Err(RPC_005.failure()));
    let s = RpcStreamer::ledger(config(&live).with_archive(history.rpc())).unwrap();
    assert!(s.start(once(), ignore).await.unwrap_err().is(RPC_005))
}

#[tokio::test(start_paused = true)]
async fn archive_declined_auto() {
    let s = custom(
        config(&Rpc::new([window(99, 104), window(99, 104)])).with_archive(Rpc::default().rpc()),
    );
    let e = s
        .start(once().on_error(|_, _| false), fail)
        .await
        .unwrap_err();
    assert_eq!(e.message, "consumer rejected")
}

#[tokio::test(start_paused = true)]
async fn live_auto_failure() {
    let s = standard(&Rpc::new([health(), health()]));
    let e = s.start(once(), fail).await.unwrap_err();
    assert_eq!(e.message, "consumer rejected")
}

#[tokio::test(start_paused = true)]
async fn live_auto_decline() {
    let s = standard(&Rpc::new([health(), health()]));
    let e = s
        .start(once().on_error(|_, _| false), fail)
        .await
        .unwrap_err();
    assert_eq!(e.message, "consumer rejected")
}

#[test]
fn checkpoint_failure_never_skippable() {
    assert!(
        !once()
            .on_error(|_, _| panic!("unexpected call"))
            .allows_skip(&RPC_023.failure(), 99)
    )
}

#[tokio::test(start_paused = true)]
async fn pre_aborted_wait() {
    let c = CancellationToken::new();
    c.cancel();
    let t = Instant::now();
    wait_for_stream(Duration::from_secs(90), &c).await;
    assert!(t.elapsed().is_zero())
}

#[tokio::test(start_paused = true)]
async fn interrupts_wait() {
    let c = CancellationToken::new();
    let t = Instant::now();
    tokio::join!(wait_for_stream(Duration::from_secs(90), &c), async {
        sleep(Duration::from_secs(1)).await;
        c.cancel()
    });
    assert_eq!(t.elapsed(), Duration::from_secs(1))
}

#[tokio::test(start_paused = true)]
async fn awaits_persistence() {
    let opts = once().on_checkpoint(1, |_| async {
        sleep(Duration::from_secs(1)).await;
        Ok(())
    });
    let t = Instant::now();
    opts.checkpoint(99).await.unwrap();
    assert_eq!(t.elapsed(), Duration::from_secs(1))
}

#[tokio::test(start_paused = true)]
async fn no_request_on_pre_abort() {
    let rpc = Rpc::new([health(), health()]);
    let s = standard(&rpc);
    let opts = once();
    opts.signal.cancel();
    s.start_live(opts, fail).await.unwrap();
    assert!(rpc.called().is_empty());
    assert!(!s.is_running());
    s.start_live(once(), ignore).await.unwrap();
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn cancel_auto_before_run() {
    let s = standard(&Rpc::default());
    let options = once();
    options.signal.cancel();
    s.start(options, fail).await.unwrap();
    assert_eq!(s.next_ledger(), None)
}

#[tokio::test(start_paused = true)]
async fn interval_zero_invalid() {
    let s = standard(&Rpc::default());
    let e = s
        .start(once().on_checkpoint(0, ignore), fail)
        .await
        .unwrap_err();
    assert!(e.is(RPC_001));
    assert!(!s.is_running())
}

#[tokio::test(start_paused = true)]
async fn manual_checkpoint_zero_invalid() {
    assert!(
        once()
            .on_checkpoint(0, ignore)
            .checkpoint(1)
            .await
            .unwrap_err()
            .is(RPC_001)
    )
}

#[tokio::test(start_paused = true)]
async fn rejected_checkpoint() {
    let s = standard(&Rpc::new([health(), health()]));
    let e = s
        .start(once().on_error(|_, _| true).on_checkpoint(1, fail), ignore)
        .await
        .unwrap_err();
    assert!(e.is(RPC_023));
    assert_eq!(e.data().unwrap()["ledgerSequence"], 99);
    assert!(std::error::Error::source(&e).unwrap().is::<ColibriError>());
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn rejected_checkpoint_archive() {
    let s = custom(archive_config(&Rpc::default()));
    let e = s
        .start_archive(once().on_checkpoint(1, fail).on_error(|_, _| true), ignore)
        .await
        .unwrap_err();
    assert!(e.is(RPC_023));
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn reject_ledger_wraparound() {
    let s = custom(archive_config(&Rpc::default()));
    let opts = StartOptions::range(u32::MAX, u32::MAX);
    let e = s.start_archive(opts, ignore).await.unwrap_err();
    assert!(e.is(RPC_007));
    assert_eq!(s.next_ledger(), Some(u32::MAX))
}

#[tokio::test(start_paused = true)]
async fn drop_in_flight_future() {
    let s = standard(&Rpc::new([health(), health(), health(), health()]));
    let h = s.handle();
    {
        let mut pending = Box::pin(s.start_live(once(), |_| std::future::pending()));
        assert!(futures::poll!(&mut pending).is_pending());
        assert!(h.is_running());
        h.stop();
        assert!(!h.is_running());
        assert!(s.start(once(), ignore).await.unwrap_err().is(RPC_008));
    }
    s.start_live(once(), ignore).await.unwrap();
    assert_eq!(h.next_ledger(), Some(100))
}
