use super::*;
use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
    time::Duration,
};
use stellar_colibri::{
    Event, Ledger, Result as SdkResult, RpcClient, async_trait,
    event::{EventFilter, EventType, Segment},
    rpc::RpcTransport,
    streamer::*,
    values,
};
use tokio::{
    sync::OnceCell,
    time::{sleep, timeout},
};

/// Use fresh participant addresses to isolate transfers from every other
/// transaction sharing the same container.
struct Payments {
    from: AccountId,
    to: AccountId,
    first: u32,
    last: u32,
    hashes: [String; 2],
}
impl Payments {
    fn options(&self) -> StartOptions {
        StartOptions::range(self.first, self.last)
    }
    fn filter(&self) -> EventFilter {
        EventFilter::new().of_type(EventType::Contract).topic(vec![
            Segment::Exact(values::symbol("transfer").unwrap()),
            Segment::Exact(ScVal::Address(ScAddress::Account(self.from.clone()))),
            Segment::Exact(ScVal::Address(ScAddress::Account(self.to.clone()))),
            Segment::Rest,
        ])
    }
    fn events(&self, c: &Client, limit: u32) -> RpcStreamer<Event> {
        RpcStreamer::event(settings(c, limit), vec![self.filter()]).unwrap()
    }
    fn checkpoints(&self) -> Vec<u32> {
        (self.first..=self.last).collect()
    }
}
fn settings(c: &Client, limit: u32) -> StreamConfig {
    StreamConfig::from(c)
        .with_archive(c.rpc().clone())
        .with_options(StreamOptions {
            limit,
            wait_ledger_interval: Duration::from_millis(100),
            paging_interval: Duration::ZERO,
            archival_interval: Duration::ZERO,
            skip_ledger_wait_if_behind: true,
        })
}
async fn send_payments(c: &Client, count: usize, amount: i64) -> SdkResult<Payments> {
    let sender = funded(c).await?;
    let recipient = funded(c).await?;
    let payment = op(OperationBody::Payment(PaymentOp {
        asset: Asset::Native,
        destination: recipient.public_key().into(),
        amount,
    }));
    let first = c
        .classic(signed(&sender).operations(vec![payment.clone(); count]))
        .await?
        .submission;
    let last = c
        .classic(signed(&sender).operations(vec![payment; count]))
        .await?
        .submission;
    assert!(first.ledger < last.ledger);
    Ok(Payments {
        from: sender.public_key(),
        to: recipient.public_key(),
        first: first.ledger,
        last: last.ledger,
        hashes: [first.hash, last.hash],
    })
}
async fn transfers(c: &Client) -> SdkResult<&'static Payments> {
    static BULK: OnceCell<Payments> = OnceCell::const_new();
    BULK.get_or_try_init(|| send_payments(c, 40, 100_000)).await
}
async fn decimal_payments(c: &Client) -> SdkResult<&'static Payments> {
    static SMALL: OnceCell<Payments> = OnceCell::const_new();
    SMALL
        .get_or_try_init(|| send_payments(c, 3, 1_234_567))
        .await
}
type Log = Arc<Mutex<Vec<u32>>>;
fn persist(log: &Log) -> impl Fn(u32) -> std::future::Ready<SdkResult<()>> + Send + Sync + use<> {
    let log = log.clone();
    move |seq| {
        log.lock().unwrap().push(seq);
        std::future::ready(Ok(()))
    }
}
async fn ignore<T>(_: T) -> SdkResult<()> {
    Ok(())
}
async fn reject<T>(_: T) -> SdkResult<()> {
    Err(RPC_005.error("rejected by storage"))
}

#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn eighty_live_events_twice() -> TestResult {
    let c = client();
    let payments = transfers(&c).await?;
    let s = payments.events(&c, 7);
    let mut batch = vec![];
    let log = Log::default();
    s.start_live(payments.options().on_checkpoint(1, persist(&log)), |e| {
        batch.push(e);
        async { Ok(()) }
    })
    .await?;
    assert_eq!(batch.len(), 80);
    assert_eq!(batch.iter().map(|e| e.id).collect::<HashSet<_>>().len(), 80);
    assert!(batch.iter().all(|e| payments.hashes.contains(&e.tx_hash)));
    assert_eq!(*log.lock().unwrap(), payments.checkpoints());
    let mut replay = vec![];
    s.start_live(payments.options(), |e| {
        replay.push(e);
        async { Ok(()) }
    })
    .await?;
    assert_eq!(replay, batch);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn eighty_auto_events_twice() -> TestResult {
    let c = client();
    let payments = transfers(&c).await?;
    let s = payments.events(&c, 7);
    let mut first = vec![];
    let log = Log::default();
    s.start(payments.options().on_checkpoint(1, persist(&log)), |e| {
        first.push(e.id);
        ignore(e)
    })
    .await?;
    assert_eq!(first.len(), 80);
    assert_eq!(first.iter().collect::<HashSet<_>>().len(), 80);
    assert_eq!(*log.lock().unwrap(), payments.checkpoints());
    let mut replay = vec![];
    s.start(payments.options(), |e| {
        replay.push(e.id);
        ignore(e)
    })
    .await?;
    assert_eq!(replay, first);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn eighty_archived_transfers() -> TestResult {
    let c = client();
    let payments = transfers(&c).await?;
    let s = payments.events(&c, 7);
    let log = Log::default();
    let mut batch = vec![];
    s.start_archive(payments.options().on_checkpoint(1, persist(&log)), |e| {
        batch.push(e);
        async { Ok(()) }
    })
    .await?;
    assert_eq!(batch.len(), 80);
    assert_eq!(batch.iter().map(|e| e.id).collect::<HashSet<_>>().len(), 80);
    assert!(batch.iter().all(
        |e| e.in_successful_contract_call == Some(true) && payments.hashes.contains(&e.tx_hash)
    ));
    assert_eq!(*log.lock().unwrap(), payments.checkpoints());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn native_transactions_and_decimal_operations() -> TestResult {
    let c = client();
    let p = decimal_payments(&c).await?;
    let txs = RpcStreamer::transaction(settings(&c, 10))?;
    let mut hashes = Vec::new();
    txs.start_live(p.options(), |item| {
        if p.hashes.iter().any(|h| h == item.transaction_hash()) {
            assert_eq!(item.transaction_status(), TransactionStatus::Success);
            assert!(item.transaction().successful());
            hashes.push(item.transaction_hash().to_owned());
        }
        ignore(item)
    })
    .await?;
    assert_eq!(hashes, p.hashes);
    let ops = RpcStreamer::operation(settings(&c, 10))?;
    let mut positions = vec![];
    ops.start_archive(p.options(), |item| {
        if p.hashes.iter().any(|h| h == item.transaction_hash()) {
            let OperationBody::Payment(payment) = &item.operation().body else {
                panic!("expected payment")
            };
            assert_eq!(payment.asset, Asset::Native);
            assert_eq!(payment.destination, p.to.clone().into());
            let body = item.parsed_operation().decimal_body().unwrap();
            assert_eq!(body["amount"], "0.1234567");
            assert_eq!(body["destination"], p.to.to_string());
            positions.push(item.operation_index())
        }
        ignore(item)
    })
    .await?;
    assert_eq!(positions, [0, 1, 2, 0, 1, 2]);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn replay_confirmed_operations() -> TestResult {
    let c = client();
    let p = decimal_payments(&c).await?;
    let s = RpcStreamer::operation(settings(&c, 10))?;
    let opts = StartOptions::range(p.first, p.first);
    let mut partial = vec![];
    s.start_live(opts.clone().on_checkpoint(1, reject), |item| {
        if item.transaction_hash() == p.hashes[0] {
            partial.push(item.operation_index());
            s.stop()
        }
        ignore(item)
    })
    .await?;
    assert_eq!(partial, [0]);
    assert_eq!(s.next_ledger(), Some(p.first));
    let mut got = vec![];
    let log = Log::default();
    s.start_live(opts.on_checkpoint(1, persist(&log)), |item| {
        if item.transaction_hash() == p.hashes[0] {
            got.push(item.operation_index())
        }
        ignore(item)
    })
    .await?;
    assert_eq!(got, [0, 1, 2]);
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn live_stop_page_one() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 1);
    let mut count = 0;
    s.start_live(p.options().on_checkpoint(1, reject), |e| {
        count += 1;
        s.stop();
        ignore(e)
    })
    .await?;
    assert_eq!(count, 1);
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn live_stop_page_seven() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 7);
    let mut count = 0;
    s.start_live(p.options().on_checkpoint(1, reject), |e| {
        count += 1;
        s.stop();
        ignore(e)
    })
    .await?;
    assert_eq!(count, 1);
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn auto_stop_page_one() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 1);
    let mut count = 0;
    s.start(p.options().on_checkpoint(1, reject), |e| {
        count += 1;
        s.stop();
        ignore(e)
    })
    .await?;
    assert_eq!(count, 1);
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn auto_stop_page_seven() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 7);
    let mut count = 0;
    s.start(p.options().on_checkpoint(1, reject), |e| {
        count += 1;
        s.stop();
        ignore(e)
    })
    .await?;
    assert_eq!(count, 1);
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
fn no_events(c: &Client) -> SdkResult<RpcStreamer<Event>> {
    RpcStreamer::event(
        settings(c, 7),
        vec![
            EventFilter::new().topic(vec![Segment::Exact(values::symbol("not_a_colibri_event")?)]),
        ],
    )
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn live_waits_for_tip() -> TestResult {
    let c = client();
    let s = no_events(&c)?;
    let latest = c.rpc().latest_ledger().await?.sequence;
    timeout(
        Duration::from_secs(35),
        s.start_live(StartOptions::range(latest, latest + 1), reject),
    )
    .await??;
    assert_eq!(s.next_ledger(), Some(latest + 2));
    assert!(c.rpc().latest_ledger().await?.sequence > latest);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn auto_waits_for_tip() -> TestResult {
    let c = client();
    let s = no_events(&c)?;
    let latest = c.rpc().latest_ledger().await?.sequence;
    timeout(
        Duration::from_secs(35),
        s.start(StartOptions::range(latest, latest + 1), reject),
    )
    .await??;
    assert_eq!(s.next_ledger(), Some(latest + 2));
    assert!(c.rpc().latest_ledger().await?.sequence > latest);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn explicit_future_ledger() -> TestResult {
    let c = client();
    let s = no_events(&c)?;
    let latest = c.rpc().latest_ledger().await?.sequence;
    let e = s
        .start(StartOptions::from_ledger(latest + 100), reject)
        .await
        .unwrap_err();
    assert!(e.is(RPC_015));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn live_checkpoint_at_final_page() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 7);
    let mut count = 0;
    let log = Log::default();
    s.start_live(
        StartOptions::range(p.first, p.first).on_checkpoint(1, persist(&log)),
        |event| {
            count += 1;
            ignore(event)
        },
    )
    .await?;
    assert_eq!(count, 40);
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn auto_checkpoint_at_final_page() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 7);
    let mut count = 0;
    let log = Log::default();
    s.start(
        StartOptions::range(p.first, p.first).on_checkpoint(1, persist(&log)),
        |event| {
            count += 1;
            ignore(event)
        },
    )
    .await?;
    assert_eq!(count, 40);
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    Ok(())
}
fn slow_pages(c: &Client, p: &Payments) -> SdkResult<RpcStreamer<Event>> {
    let mut cfg = settings(c, 1);
    cfg.options.wait_ledger_interval = Duration::from_secs(60);
    cfg.options.paging_interval = Duration::from_secs(60);
    RpcStreamer::event(cfg, vec![p.filter()])
}
fn cancel_soon(signal: CancellationToken) {
    tokio::spawn(async move {
        sleep(Duration::from_millis(20)).await;
        signal.cancel()
    });
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn live_interrupt_pending_page() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = slow_pages(&c, p)?;
    let cancel = CancellationToken::new();
    let mut count = 0;
    timeout(
        Duration::from_secs(10),
        s.start_live(p.options().with_signal(cancel.clone()), |e| {
            count += 1;
            cancel_soon(cancel.clone());
            ignore(e)
        }),
    )
    .await??;
    assert_eq!(count, 1);
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn auto_interrupt_pending_page() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = slow_pages(&c, p)?;
    let cancel = CancellationToken::new();
    let mut count = 0;
    timeout(
        Duration::from_secs(10),
        s.start(p.options().with_signal(cancel.clone()), |e| {
            count += 1;
            cancel_soon(cancel.clone());
            ignore(e)
        }),
    )
    .await??;
    assert_eq!(count, 1);
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn live_detaches_previous_signal() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 10);
    let old = CancellationToken::new();
    s.start_live(p.options().with_signal(old.clone()), ignore)
        .await?;
    let mut count = 0;
    s.start_live(p.options(), |e| {
        old.cancel();
        count += 1;
        ignore(e)
    })
    .await?;
    assert_eq!(count, 80);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn auto_detaches_previous_signal() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 10);
    let old = CancellationToken::new();
    s.start(p.options().with_signal(old.clone()), ignore)
        .await?;
    let mut count = 0;
    s.start(p.options(), |e| {
        old.cancel();
        count += 1;
        ignore(e)
    })
    .await?;
    assert_eq!(count, 80);
    Ok(())
}
fn later(
    log: &Log,
) -> impl Fn(u32) -> std::pin::Pin<Box<dyn Future<Output = SdkResult<()>> + Send>> + Send + Sync + use<>
{
    let log = log.clone();
    move |n| {
        let log = log.clone();
        Box::pin(async move {
            sleep(Duration::from_millis(5)).await;
            log.lock().unwrap().push(n);
            Ok(())
        })
    }
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn stop_in_live_ledger() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let log = Log::default();
    let mut delivered = vec![];
    s.start_live(p.options().on_checkpoint(1, later(&log)), |l| {
        delivered.push(l.sequence());
        s.stop();
        ignore(l)
    })
    .await?;
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    s.start_live(StartOptions::range(s.next_ledger().unwrap(), p.last), |l| {
        delivered.push(l.sequence());
        ignore(l)
    })
    .await?;
    assert_eq!(delivered, p.checkpoints());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn stop_in_auto_ledger() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let log = Log::default();
    let mut delivered = vec![];
    s.start(p.options().on_checkpoint(1, later(&log)), |l| {
        delivered.push(l.sequence());
        s.stop();
        ignore(l)
    })
    .await?;
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    s.start(StartOptions::range(s.next_ledger().unwrap(), p.last), |l| {
        delivered.push(l.sequence());
        ignore(l)
    })
    .await?;
    assert_eq!(delivered, p.checkpoints());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn stop_in_archive_ledger() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let log = Log::default();
    let mut delivered = vec![];
    s.start_archive(p.options().on_checkpoint(1, later(&log)), |l| {
        delivered.push(l.sequence());
        s.stop();
        ignore(l)
    })
    .await?;
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    s.start_archive(StartOptions::range(s.next_ledger().unwrap(), p.last), |l| {
        delivered.push(l.sequence());
        ignore(l)
    })
    .await?;
    assert_eq!(delivered, p.checkpoints());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn stopped_live_callback_rejected() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let e = s
        .start_live(p.options().on_checkpoint(1, reject), |l| {
            s.stop();
            reject(l)
        })
        .await
        .unwrap_err();
    assert!(e.is(RPC_005));
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn stopped_auto_callback_rejected() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let e = s
        .start(p.options().on_checkpoint(1, reject), |l| {
            s.stop();
            reject(l)
        })
        .await
        .unwrap_err();
    assert!(e.is(RPC_005));
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn stopped_archive_callback_rejected() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let e = s
        .start_archive(p.options().on_checkpoint(1, reject), |l| {
            s.stop();
            reject(l)
        })
        .await
        .unwrap_err();
    assert!(e.is(RPC_005));
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn stopped_live_checkpoint_rejected() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let e = s
        .start_live(p.options().on_checkpoint(1, reject), |l| {
            s.stop();
            ignore(l)
        })
        .await
        .unwrap_err();
    assert!(e.is(RPC_023));
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn stopped_auto_checkpoint_rejected() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let e = s
        .start(p.options().on_checkpoint(1, reject), |l| {
            s.stop();
            ignore(l)
        })
        .await
        .unwrap_err();
    assert!(e.is(RPC_023));
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn stopped_archive_checkpoint_rejected() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let e = s
        .start_archive(p.options().on_checkpoint(1, reject), |l| {
            s.stop();
            ignore(l)
        })
        .await
        .unwrap_err();
    assert!(e.is(RPC_023));
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn aborted_completed_live_ledger() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let log = Log::default();
    let opts = p.options().on_checkpoint(1, later(&log));
    let signal = opts.signal.clone();
    s.start_live(opts, |l| {
        signal.cancel();
        ignore(l)
    })
    .await?;
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn aborted_completed_auto_ledger() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let log = Log::default();
    let opts = p.options().on_checkpoint(1, later(&log));
    let signal = opts.signal.clone();
    s.start(opts, |l| {
        signal.cancel();
        ignore(l)
    })
    .await?;
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn aborted_completed_archive_ledger() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let log = Log::default();
    let opts = p.options().on_checkpoint(1, later(&log));
    let signal = opts.signal.clone();
    s.start_archive(opts, |l| {
        signal.cancel();
        ignore(l)
    })
    .await?;
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn interrupt_archive_pacing() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let mut cfg = settings(&c, 10);
    cfg.options.archival_interval = Duration::from_secs(60);
    let s = RpcStreamer::ledger(cfg)?;
    let log = Log::default();
    let opts = p.options().on_checkpoint(1, later(&log));
    let signal = opts.signal.clone();
    timeout(
        Duration::from_secs(10),
        s.start_archive(opts, |l| {
            cancel_soon(signal.clone());
            ignore(l)
        }),
    )
    .await??;
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn live_persistence_before_following_event() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 10);
    let log = Log::default();
    s.start_live(p.options().on_checkpoint(1, later(&log)), |e| {
        assert!(e.ledger <= log.lock().unwrap().last().copied().unwrap_or(p.first - 1) + 1);
        ignore(e)
    })
    .await?;
    assert_eq!(*log.lock().unwrap(), p.checkpoints());
    assert_eq!(s.next_ledger(), Some(p.last + 1));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn auto_persistence_before_following_event() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 10);
    let log = Log::default();
    s.start(p.options().on_checkpoint(1, later(&log)), |e| {
        assert!(e.ledger <= log.lock().unwrap().last().copied().unwrap_or(p.first - 1) + 1);
        ignore(e)
    })
    .await?;
    assert_eq!(*log.lock().unwrap(), p.checkpoints());
    assert_eq!(s.next_ledger(), Some(p.last + 1));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn archive_persistence_before_following_event() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 10);
    let log = Log::default();
    s.start_archive(p.options().on_checkpoint(1, later(&log)), |e| {
        assert!(e.ledger <= log.lock().unwrap().last().copied().unwrap_or(p.first - 1) + 1);
        ignore(e)
    })
    .await?;
    assert_eq!(*log.lock().unwrap(), p.checkpoints());
    assert_eq!(s.next_ledger(), Some(p.last + 1));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn live_checkpoint_recovery_is_forbidden() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 10);
    let e = s
        .start_live(
            p.options()
                .on_checkpoint(1, reject)
                .on_error(|_, _| panic!("unexpected recovery")),
            ignore,
        )
        .await
        .unwrap_err();
    assert!(e.is(RPC_023));
    assert_eq!(s.next_ledger(), Some(p.first));
    assert!(
        std::error::Error::source(&e)
            .unwrap()
            .to_string()
            .contains("rejected by storage")
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn auto_checkpoint_recovery_is_forbidden() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 10);
    let e = s
        .start(
            p.options()
                .on_checkpoint(1, reject)
                .on_error(|_, _| panic!("unexpected recovery")),
            ignore,
        )
        .await
        .unwrap_err();
    assert!(e.is(RPC_023));
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn archive_checkpoint_recovery_is_forbidden() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 10);
    let e = s
        .start_archive(
            p.options()
                .on_checkpoint(1, reject)
                .on_error(|_, _| panic!("unexpected recovery")),
            ignore,
        )
        .await
        .unwrap_err();
    assert!(e.is(RPC_023));
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn live_partial_event_replay() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 10);
    let mut count = 0;
    let opts = p.options().on_checkpoint(1, reject);
    let signal = opts.signal.clone();
    s.start_live(opts, |e| {
        count += 1;
        signal.cancel();
        ignore(e)
    })
    .await?;
    assert_eq!(count, 1);
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn auto_partial_event_replay() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 10);
    let mut count = 0;
    let opts = p.options().on_checkpoint(1, reject);
    let signal = opts.signal.clone();
    s.start(opts, |e| {
        count += 1;
        signal.cancel();
        ignore(e)
    })
    .await?;
    assert_eq!(count, 1);
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn archive_partial_event_replay() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = p.events(&c, 10);
    let mut count = 0;
    let opts = p.options().on_checkpoint(1, reject);
    let signal = opts.signal.clone();
    s.start_archive(opts, |e| {
        count += 1;
        signal.cancel();
        ignore(e)
    })
    .await?;
    assert_eq!(count, 1);
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
struct Observed {
    rpc: RpcClient,
    method: &'static str,
    ordinal: usize,
    seen: std::sync::atomic::AtomicUsize,
    signal: CancellationToken,
}
#[async_trait]
impl RpcTransport for Observed {
    async fn request(
        &self,
        method: &str,
        params: serde_json::Value,
    ) -> SdkResult<serde_json::Value> {
        let response = self.rpc.request(method, params).await?;
        if self.method == method
            && self.seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1 == self.ordinal
        {
            self.signal.cancel()
        }
        Ok(response)
    }
}
fn observe(c: &Client, method: &'static str, ordinal: usize, opts: &StartOptions) -> RpcClient {
    RpcClient::with_transport(Observed {
        rpc: c.rpc().clone(),
        method,
        ordinal,
        seen: 0.into(),
        signal: opts.signal.clone(),
    })
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn cancel_during_live_health() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let opts = p.options().on_checkpoint(1, reject);
    let signal = opts.signal.clone();
    let s = RpcStreamer::ledger(observe(&c, "getHealth", 2, &opts))?;
    s.start_live(opts, reject).await?;
    assert!(signal.is_cancelled());
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn cancel_during_auto_health() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let opts = p.options().on_checkpoint(1, reject);
    let signal = opts.signal.clone();
    let s = RpcStreamer::ledger(observe(&c, "getHealth", 2, &opts))?;
    s.start(opts, reject).await?;
    assert!(signal.is_cancelled());
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn cancel_during_real_fetch() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let opts = p.options().on_checkpoint(1, reject);
    let signal = opts.signal.clone();
    let s = RpcStreamer::ledger(observe(&c, "getLedgers", 1, &opts))?;
    s.start_live(opts, reject).await?;
    assert!(signal.is_cancelled());
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn cancel_during_real_archive_event_fetch() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let opts = p.options().on_checkpoint(1, reject);
    let signal = opts.signal.clone();
    let s = RpcStreamer::event(
        StreamConfig::from(&c).with_archive(observe(&c, "getLedgers", 1, &opts)),
        vec![p.filter()],
    )?;
    s.start_archive(opts, reject).await?;
    assert!(signal.is_cancelled());
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn cancel_during_real_archive_ledger_fetch() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let opts = p.options().on_checkpoint(1, reject);
    let signal = opts.signal.clone();
    let s = RpcStreamer::ledger(StreamConfig::from(&c).with_archive(observe(
        &c,
        "getLedgers",
        1,
        &opts,
    )))?;
    s.start_archive(opts, reject).await?;
    assert!(signal.is_cancelled());
    assert_eq!(s.next_ledger(), Some(p.first));
    Ok(())
}
struct Barrier {
    started: tokio::sync::Notify,
    finish: tokio::sync::Notify,
}
impl Barrier {
    fn new() -> Self {
        Self {
            started: Default::default(),
            finish: Default::default(),
        }
    }
    async fn hold(&self, s: &RpcStreamer<Ledger>) -> SdkResult<()> {
        s.stop();
        self.started.notify_one();
        self.finish.notified().await;
        Ok(())
    }
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn live_stays_exclusive_after_stop() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let barrier = Barrier::new();
    let log = Log::default();
    let run = s.start_live(p.options().on_checkpoint(1, later(&log)), |_| {
        barrier.hold(&s)
    });
    let (result, ()) = tokio::join!(run, async {
        timeout(Duration::from_secs(15), barrier.started.notified())
            .await
            .unwrap();
        assert!(!s.is_running());
        assert!(
            s.start_live(p.options(), ignore)
                .await
                .unwrap_err()
                .is(RPC_008)
        );
        assert!(log.lock().unwrap().is_empty());
        barrier.finish.notify_one()
    });
    result?;
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn auto_stays_exclusive_after_stop() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let barrier = Barrier::new();
    let log = Log::default();
    let run = s.start(p.options().on_checkpoint(1, later(&log)), |_| {
        barrier.hold(&s)
    });
    let (result, ()) = tokio::join!(run, async {
        timeout(Duration::from_secs(15), barrier.started.notified())
            .await
            .unwrap();
        assert!(!s.is_running());
        assert!(s.start(p.options(), ignore).await.unwrap_err().is(RPC_008));
        assert!(log.lock().unwrap().is_empty());
        barrier.finish.notify_one()
    });
    result?;
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn archive_stays_exclusive_after_stop() -> TestResult {
    let c = client();
    let p = transfers(&c).await?;
    let s = RpcStreamer::ledger(settings(&c, 10))?;
    let barrier = Barrier::new();
    let log = Log::default();
    let run = s.start_archive(p.options().on_checkpoint(1, later(&log)), |_| {
        barrier.hold(&s)
    });
    let (result, ()) = tokio::join!(run, async {
        timeout(Duration::from_secs(15), barrier.started.notified())
            .await
            .unwrap();
        assert!(!s.is_running());
        assert!(
            s.start_archive(p.options(), ignore)
                .await
                .unwrap_err()
                .is(RPC_008)
        );
        assert!(log.lock().unwrap().is_empty());
        barrier.finish.notify_one()
    });
    result?;
    assert_eq!(&*log.lock().unwrap(), &[p.first]);
    assert_eq!(s.next_ledger(), Some(p.first + 1));
    Ok(())
}
