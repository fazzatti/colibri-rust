use super::*;
use tokio::time::Instant;

#[derive(Copy, Clone)]
struct Jump(LiveIngestion);
#[async_trait]
impl LiveIngestor<u32> for Jump {
    async fn ingest_live(
        &self,
        _: &mut IngestContext<'_, u32>,
        _: u32,
        _: Option<u32>,
    ) -> Result<LiveIngestion> {
        Ok(self.0)
    }
}
#[async_trait]
impl ArchiveIngestor<u32> for Jump {
    async fn ingest_archive(&self, _: &mut IngestContext<'_, u32>, _: u32, _: u32) -> Result<u32> {
        Ok(self.0.next_ledger)
    }
}

#[test]
fn idle_stop() {
    let stream = standard(&Rpc::default());
    stream.stop();
    assert!(!stream.is_running());
    assert_eq!(stream.next_ledger(), None)
}

#[tokio::test(start_paused = true)]
async fn stop_inside_live_callback() {
    let s = standard(&Rpc::new([health(), health()]));
    let mut received = vec![];
    s.start_live(bounds(), |n| {
        assert!(s.is_running());
        received.push(n);
        s.stop();
        assert!(!s.is_running());
        async { Ok(()) }
    })
    .await
    .unwrap();
    assert_eq!(received, [99]);
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn concurrent_live() {
    let s = standard(&Rpc::new([health(), health()]));
    s.start_live(once(), |_| async {
        assert!(s.start_live(once(), ignore).await.unwrap_err().is(RPC_008));
        Ok(())
    })
    .await
    .unwrap()
}

#[tokio::test(start_paused = true)]
async fn missing_live() {
    let s = RpcStreamer::<u32>::new(Rpc::default().rpc()).unwrap();
    assert!(
        s.start_live(bounds(), ignore)
            .await
            .unwrap_err()
            .is(RPC_017)
    );
    assert!(!s.is_running())
}

#[tokio::test(start_paused = true)]
async fn unhealthy_live() {
    let s = standard(&Rpc::new([json!({"status":"unhealthy"})]));
    assert!(
        s.start_live(bounds(), ignore)
            .await
            .unwrap_err()
            .is(RPC_013)
    )
}

#[tokio::test(start_paused = true)]
async fn missing_window() {
    let s = standard(&Rpc::new([json!({"status":"healthy"})]));
    assert!(
        s.start_live(bounds(), ignore)
            .await
            .unwrap_err()
            .is(RPC_003)
    )
}

#[tokio::test(start_paused = true)]
async fn reversed_window() {
    let s = standard(&Rpc::new([window(10, 9)]));
    assert!(
        s.start_live(bounds(), ignore)
            .await
            .unwrap_err()
            .is(RPC_003)
    )
}

#[tokio::test(start_paused = true)]
async fn live_reserves_two_oldest() {
    let s = standard(&Rpc::new([health()]));
    let e = s
        .start_live(StartOptions::range(11, 11), ignore)
        .await
        .unwrap_err();
    assert!(e.is(RPC_014));
    assert_eq!(e.data().unwrap()["oldest"], 12);
    assert_eq!(s.next_ledger(), Some(11))
}

#[tokio::test(start_paused = true)]
async fn aged_out_during_live() {
    let s =
        custom(config(&Rpc::new([health(), window(99, 107)])).with_archive(Rpc::default().rpc()));
    assert!(s.start_live(once(), ignore).await.unwrap_err().is(RPC_014))
}

#[tokio::test(start_paused = true)]
async fn live_too_high() {
    let s = standard(&Rpc::new([health()]));
    assert!(
        s.start_live(StartOptions::from_ledger(105), ignore)
            .await
            .unwrap_err()
            .is(RPC_015)
    )
}

#[tokio::test(start_paused = true)]
async fn deliver_live() {
    let s = standard(&Rpc::new([health(), health(), health()]));
    let mut got = Collect::default();
    s.start_with(Mode::Live, bounds(), &mut got).await.unwrap();
    assert_eq!(got.0, [99, 100]);
    assert_eq!(s.next_ledger(), Some(101))
}

#[tokio::test(start_paused = true)]
async fn live_starts_at_tip() {
    let s = standard(&Rpc::new([health(), health()]));
    let mut got = Vec::new();
    s.start_live(Default::default(), |n| {
        got.push(n);
        s.stop();
        async { Ok(()) }
    })
    .await
    .unwrap();
    assert_eq!(got, [104])
}

#[tokio::test(start_paused = true)]
async fn network_identity_preserved() {
    let rpc = Rpc::default();
    rpc.push(Err(RPC_004.error("disconnected")));
    let s = standard(&rpc);
    let e = s.start_live(bounds(), ignore).await.unwrap_err();
    assert_eq!(e.message, "disconnected");
    assert!(!s.is_running())
}
fn waiting(rpc: &Rpc, skip: bool) -> RpcStreamer<u32> {
    let cfg = config(rpc).with_options(StreamOptions {
        skip_ledger_wait_if_behind: skip,
        wait_ledger_interval: Duration::from_secs(1),
        ..fast()
    });
    RpcStreamer::new(cfg)
        .unwrap()
        .with_live_ingestor(Numbers { wait: true })
}

#[tokio::test(start_paused = true)]
async fn wait_for_live() {
    let s = waiting(&Rpc::new([health(), health(), health()]), true);
    let t = Instant::now();
    s.start_live(bounds(), ignore).await.unwrap();
    assert_eq!(t.elapsed(), Duration::from_secs(1))
}

#[tokio::test(start_paused = true)]
async fn skip_final_wait() {
    let s = waiting(&Rpc::new([health(), health()]), true);
    let t = Instant::now();
    s.start_live(once(), ignore).await.unwrap();
    assert!(t.elapsed().is_zero())
}

#[tokio::test(start_paused = true)]
async fn explicit_limit() {
    let s = standard(&Rpc::new([health(), health()]))
        .with_live_ingestor(Jump(LiveIngestion::stop(103)));
    s.start_live(bounds().on_checkpoint(1, fail), fail)
        .await
        .unwrap();
    assert_eq!(s.next_ledger(), Some(103));
    assert!(!s.is_running())
}

#[tokio::test(start_paused = true)]
async fn reject_backwards() {
    let s = standard(&Rpc::new([health(), health()]))
        .with_live_ingestor(Jump(LiveIngestion::resume(90, false)));
    assert!(
        s.start_live(bounds(), ignore)
            .await
            .unwrap_err()
            .is(RPC_007)
    );
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn concurrent_archive() {
    let s = custom(archive_config(&Rpc::default()));
    s.start_archive(once(), |_| async {
        assert!(
            s.start_archive(once(), ignore)
                .await
                .unwrap_err()
                .is(RPC_008)
        );
        Ok(())
    })
    .await
    .unwrap()
}

#[tokio::test(start_paused = true)]
async fn missing_archive_ingestor() {
    let s = RpcStreamer::<u32>::new(archive_config(&Rpc::default())).unwrap();
    assert!(
        s.start_archive(bounds(), ignore)
            .await
            .unwrap_err()
            .is(RPC_018)
    )
}

#[tokio::test(start_paused = true)]
async fn missing_archive_rpc() {
    assert!(
        standard(&Rpc::default())
            .start_archive(bounds(), ignore)
            .await
            .unwrap_err()
            .is(RPC_016)
    )
}

#[tokio::test(start_paused = true)]
async fn invalid_archive_range() {
    let s = custom(archive_config(&Rpc::default()));
    assert!(
        s.start_archive(StartOptions::range(6, 5), ignore)
            .await
            .unwrap_err()
            .is(RPC_007)
    )
}

#[tokio::test(start_paused = true)]
async fn unbounded_archive() {
    let s = custom(archive_config(&Rpc::default()));
    assert!(
        s.start_archive(StartOptions::from_ledger(6), ignore)
            .await
            .unwrap_err()
            .is(RPC_007)
    )
}

#[tokio::test(start_paused = true)]
async fn deliver_archive() {
    let s = custom(archive_config(&Rpc::default()));
    let mut got = Collect::default();
    s.start_with(Mode::Archive, bounds(), &mut got)
        .await
        .unwrap();
    assert_eq!(got.0, [99, 100]);
    assert_eq!(s.next_ledger(), Some(101))
}

#[tokio::test(start_paused = true)]
async fn archive_failure() {
    let s = custom(archive_config(&Rpc::default()));
    let e = s.start_archive(bounds(), fail).await.unwrap_err();
    assert_eq!(e.message, "consumer rejected");
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn archive_stop() {
    let s = custom(archive_config(&Rpc::default()));
    let mut received = vec![];
    s.start_archive(bounds(), |n| {
        received.push(n);
        s.stop();
        async { Ok(()) }
    })
    .await
    .unwrap();
    assert_eq!(received, [99]);
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn archive_empty() {
    let s = custom(archive_config(&Rpc::default()))
        .with_archive_ingestor(Jump(LiveIngestion::stop(101)));
    s.start_archive(bounds(), fail).await.unwrap();
    assert_eq!(s.next_ledger(), Some(101))
}

#[tokio::test(start_paused = true)]
async fn archive_no_progress() {
    let s = custom(archive_config(&Rpc::default()))
        .with_archive_ingestor(Jump(LiveIngestion::stop(99)));
    assert!(
        s.start_archive(bounds(), ignore)
            .await
            .unwrap_err()
            .is(RPC_007)
    )
}

#[tokio::test(start_paused = true)]
async fn archive_regression() {
    let s = custom(archive_config(&Rpc::default()))
        .with_archive_ingestor(Jump(LiveIngestion::stop(98)));
    assert!(
        s.start_archive(bounds(), ignore)
            .await
            .unwrap_err()
            .is(RPC_007)
    )
}

#[tokio::test(start_paused = true)]
async fn cancelled_before_archive() {
    let s = custom(archive_config(&Rpc::default()));
    let opts = bounds();
    opts.signal.cancel();
    s.start_archive(opts, fail).await.unwrap();
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn concurrent_automatic() {
    let s = standard(&Rpc::new([health(), health()]));
    s.start(once(), |_| async {
        assert!(s.start(once(), ignore).await.unwrap_err().is(RPC_008));
        Ok(())
    })
    .await
    .unwrap()
}

#[tokio::test(start_paused = true)]
async fn auto_health() {
    let s = standard(&Rpc::new([json!({"status":"unhealthy"})]));
    assert!(s.start(bounds(), ignore).await.unwrap_err().is(RPC_013))
}

#[tokio::test(start_paused = true)]
async fn auto_missing_live() {
    let s = RpcStreamer::<u32>::new(Rpc::new([health(), health()]).rpc()).unwrap();
    assert!(s.start(bounds(), ignore).await.unwrap_err().is(RPC_017))
}

#[tokio::test(start_paused = true)]
async fn auto_missing_archive() {
    let s = RpcStreamer::<u32>::new(
        config(&Rpc::new([health(), health()])).with_archive(Rpc::default().rpc()),
    )
    .unwrap();
    assert!(
        s.start(StartOptions::range(1, 2), ignore)
            .await
            .unwrap_err()
            .is(RPC_018)
    )
}

#[tokio::test(start_paused = true)]
async fn auto_live() {
    let s = standard(&Rpc::new([health(), health(), health()]));
    let mut items = Collect::default();
    s.start_with(Mode::Auto, bounds(), &mut items)
        .await
        .unwrap();
    assert_eq!(items.0, [99, 100])
}

#[tokio::test(start_paused = true)]
async fn auto_requires_archive_for_old() {
    let s = standard(&Rpc::new([health(), health()]));
    assert!(
        s.start(StartOptions::range(11, 12), ignore)
            .await
            .unwrap_err()
            .is(RPC_014)
    )
}

#[tokio::test(start_paused = true)]
async fn auto_too_high() {
    let s = standard(&Rpc::new([health()]));
    assert!(
        s.start(StartOptions::from_ledger(105), ignore)
            .await
            .unwrap_err()
            .is(RPC_015)
    )
}

#[tokio::test(start_paused = true)]
async fn auto_tip() {
    let s = standard(&Rpc::new([health(), health()]));
    let mut got = vec![];
    s.start(Default::default(), |n| {
        got.push(n);
        s.stop();
        async { Ok(()) }
    })
    .await
    .unwrap();
    assert_eq!(got, [104])
}

#[tokio::test(start_paused = true)]
async fn auto_connection() {
    let r = Rpc::new([health()]);
    r.push(Err(RPC_002.error("lost connection")));
    let s = standard(&r);
    assert_eq!(
        s.start(once(), ignore).await.unwrap_err().message,
        "lost connection"
    );
    assert!(!s.is_running())
}

#[tokio::test(start_paused = true)]
async fn auto_skips_if_behind() {
    let r = Rpc::new([health(), health(), health(), health()]);
    let s = waiting(&r, true);
    let t = Instant::now();
    s.start(bounds(), ignore).await.unwrap();
    assert!(t.elapsed().is_zero());
    assert_eq!(r.called().len(), 4)
}

#[tokio::test(start_paused = true)]
async fn auto_wait_without_lookahead() {
    let r = Rpc::new([health(), health(), health()]);
    let s = waiting(&r, false);
    let t = Instant::now();
    s.start(bounds(), ignore).await.unwrap();
    assert_eq!(t.elapsed(), Duration::from_secs(1));
    assert_eq!(r.called().len(), 3)
}

#[tokio::test(start_paused = true)]
async fn auto_wait_when_caught_up() {
    let r = Rpc::new([health(), health(), health(), health()]);
    let s = waiting(&r, true);
    let t = Instant::now();
    s.start(StartOptions::range(103, 104), ignore)
        .await
        .unwrap();
    assert_eq!(t.elapsed(), Duration::from_secs(1));
    assert_eq!(r.called().len(), 4)
}

#[tokio::test(start_paused = true)]
async fn pace_window_loss_preserves_next() {
    let r = Rpc::new([health(), health()]);
    r.push(Err(RPC_003.failure()));
    let s = waiting(&r, true);
    assert!(s.start(bounds(), ignore).await.unwrap_err().is(RPC_003));
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn waiting_for_tip() {
    let r = Rpc::new([window(1, 99), window(1, 99), window(1, 99), health()]);
    let s = standard(&r);
    let t = Instant::now();
    s.start(bounds(), ignore).await.unwrap();
    assert_eq!(r.called().len(), 4);
    assert!(t.elapsed() >= Duration::from_millis(1))
}

#[tokio::test(start_paused = true)]
async fn auto_only_archive() {
    let r = Rpc::new([health(), health()]);
    let s = RpcStreamer::new(config(&r).with_archive(Rpc::default().rpc()))
        .unwrap()
        .with_archive_ingestor(Numbers { wait: false });
    let mut got = Collect::default();
    s.start_with(Mode::Auto, StartOptions::range(8, 11), &mut got)
        .await
        .unwrap();
    assert_eq!(got.0, [8, 9, 10, 11]);
    assert_eq!(r.called().len(), 2)
}

#[tokio::test(start_paused = true)]
async fn auto_transition() {
    let r = Rpc::new([health(), health(), health()]);
    let s = custom(config(&r).with_archive(Rpc::default().rpc()));
    let mut got = Collect::default();
    s.start_with(Mode::Auto, StartOptions::range(10, 12), &mut got)
        .await
        .unwrap();
    assert_eq!(got.0, [10, 11, 12]);
    assert_eq!(r.called().len(), 3)
}

#[tokio::test(start_paused = true)]
async fn follows_moving_retention() {
    let r = Rpc::new([health(), health(), window(12, 108), window(12, 108)]);
    let s = custom(config(&r).with_archive(Rpc::default().rpc()));
    let mut got = Collect::default();
    s.start_with(Mode::Auto, StartOptions::range(10, 14), &mut got)
        .await
        .unwrap();
    assert_eq!(got.0, [10, 11, 12, 13, 14]);
    assert_eq!(r.called().len(), 4)
}

#[tokio::test(start_paused = true)]
async fn stops_before_retention() {
    let r = Rpc::new([health(), health()]);
    let s = custom(config(&r).with_archive(Rpc::default().rpc()));
    let mut got = Collect::default();
    s.start_with(Mode::Auto, StartOptions::range(7, 9), &mut got)
        .await
        .unwrap();
    assert_eq!(got.0, [7, 8, 9])
}

#[tokio::test(start_paused = true)]
async fn live_past_end() {
    let r = Rpc::new([health()]);
    let s = standard(&r);
    s.start_live(StartOptions::range(99, 98), fail)
        .await
        .unwrap();
    assert_eq!(s.next_ledger(), Some(99))
}

#[tokio::test(start_paused = true)]
async fn auto_past_end() {
    let r = Rpc::new([health(), health()]);
    let s = standard(&r);
    s.start(once(), ignore).await.unwrap();
    assert_eq!(s.next_ledger(), Some(100))
}

#[tokio::test(start_paused = true)]
async fn stop_auto_archive_mid_range() {
    let r = Rpc::new([health(), health()]);
    let s = custom(config(&r).with_archive(Rpc::default().rpc()));
    s.start(StartOptions::from_ledger(2), |_| {
        s.stop();
        async { Ok(()) }
    })
    .await
    .unwrap();
    assert_eq!(s.next_ledger(), Some(3))
}

#[tokio::test(start_paused = true)]
async fn pending_ledger_without_progress() {
    let r = Rpc::new([health(), health()]);
    r.push(Err(RPC_003.failure()));
    let s = standard(&r).with_live_ingestor(Jump(LiveIngestion::resume(99, true)));
    let log = Log::default();
    let t = Instant::now();
    let e = s
        .start(once().on_checkpoint(1, checkpoint(&log)), ignore)
        .await
        .unwrap_err();
    assert!(e.is(RPC_003));
    assert!(log.lock().unwrap().is_empty());
    assert_eq!(s.next_ledger(), Some(99));
    assert!(t.elapsed() >= Duration::from_millis(1))
}
struct Boundary(CancellationToken, std::sync::atomic::AtomicBool);
#[async_trait]
impl stellar_colibri::rpc::RpcTransport for Boundary {
    async fn request(&self, method: &str, _: Value) -> Result<Value> {
        assert_eq!(method, "getHealth");
        if self.1.swap(true, std::sync::atomic::Ordering::Relaxed) {
            self.0.cancel()
        }
        Ok(health())
    }
}

#[tokio::test]
async fn stop_at_health_boundary() {
    let c = CancellationToken::new();
    let s = custom(RpcClient::with_transport(Boundary(c.clone(), false.into())));
    s.start_live(once().with_signal(c), fail).await.unwrap();
    assert_eq!(s.next_ledger(), Some(99));
    assert!(!s.is_running())
}

#[tokio::test]
async fn preserves_client_network() {
    let r = Rpc::new([health(), health(), page(99)]);
    let s = RpcStreamer::ledger(&r.client()).unwrap();
    s.start_live(once(), ignore).await.unwrap();
    assert_eq!(r.called(), ["getHealth", "getHealth", "getLedgers"])
}
struct Partial;
#[async_trait]
impl ArchiveIngestor<u32> for Partial {
    async fn ingest_archive(
        &self,
        ctx: &mut IngestContext<'_, u32>,
        first: u32,
        _: u32,
    ) -> Result<u32> {
        ctx.emit(first).await?;
        ctx.signal().cancel();
        Ok(first)
    }
}

#[tokio::test]
async fn interrupted_custom_archive_without_progress() {
    let stream = custom(archive_config(&Rpc::default())).with_archive_ingestor(Partial);
    let log = Log::default();
    stream
        .start_archive(bounds().on_checkpoint(1, checkpoint(&log)), ignore)
        .await
        .unwrap();
    assert_eq!(stream.next_ledger(), Some(99));
    assert!(log.lock().unwrap().is_empty())
}
