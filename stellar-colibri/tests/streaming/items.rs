use super::*;
use stellar_colibri::rpc::RpcTransport;
const N: u32 = 30_000_000;
fn one() -> StartOptions {
    StartOptions::range(N, N)
}
fn ready() -> Value {
    window(N - 100, N + 1)
}
fn live(mock: &Rpc) -> StreamConfig {
    StreamConfig {
        passphrase: Some(MAINNET.into()),
        ..config(mock)
    }
}

#[tokio::test]
async fn all_legacy_envelopes() -> Result<()> {
    let mock = Rpc::new([captured(V0)]);
    let s = RpcStreamer::transaction(archive_config(&mock))?;
    let mut got = Collect::default();
    s.start_with(Mode::Archive, one(), &mut got).await?;
    let ledger = Ledger::from_json(raw(V0), Some(MAINNET))?;
    let expected = ledger.transactions()?;
    assert_eq!(got.0.len(), 51);
    assert_eq!(got.0.len(), expected.len());
    assert!(
        got.0
            .iter()
            .zip(&expected)
            .all(|(r, tx)| r.transaction_index() == tx.index
                && r.transaction_hash() == tx.hash()
                && r.ledger_sequence() == N
                && r.ledger_hash() == ledger.hash()
                && r.ledger_close_time() == ledger.ledger_close_time()
                && r.ledger().sequence() == N
                && r.transaction().result == tx.result
                && r.transaction_status()
                    == if tx.successful() {
                        TransactionStatus::Success
                    } else {
                        TransactionStatus::Failed
                    })
    );
    Ok(())
}

#[tokio::test]
async fn all_v1_operations() -> Result<()> {
    let mock = Rpc::new([captured(V1)]);
    let s = RpcStreamer::operation(archive_config(&mock))?;
    let mut got = Collect::default();
    s.start_with(
        Mode::Archive,
        StartOptions::range(55_000_000, 55_000_000),
        &mut got,
    )
    .await?;
    let ledger = Ledger::from_json(raw(V1), Some(MAINNET))?;
    let ops = ledger
        .transactions()?
        .into_iter()
        .flat_map(|t| t.operations().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(got.0.len(), ops.len());
    assert!(
        got.0
            .iter()
            .zip(ops)
            .all(|(row, op)| row.operation_index() == op.index
                && row.transaction_index() == op.parent_transaction().index
                && row.operation() == op.to_operation()
                && row.parsed_operation().operation_type() == op.operation_type())
    );
    Ok(())
}

#[tokio::test]
async fn all_v2_records() -> Result<()> {
    let ledger = Ledger::from_json(raw(V2), Some(MAINNET))?;
    let txs = transaction_records(&ledger)?;
    let ops = operation_records(&ledger)?;
    assert_eq!(txs.len(), ledger.transaction_count()?);
    assert_eq!(
        ops.len(),
        ledger
            .transactions()?
            .into_iter()
            .map(|t| t.operation_count().unwrap())
            .sum::<usize>()
    );
    assert!(
        txs.iter()
            .all(|t| t.transaction_hash() == t.transaction().hash())
    );
    Ok(())
}

#[test]
fn missing_envelope() {
    let l = Ledger::from_json(raw(V0), None).unwrap();
    assert!(operation_records(&l).is_err());
    assert_eq!(transaction_records(&l).unwrap().len(), 51)
}

#[test]
fn corrupt_metadata() {
    let l = Ledger::from_json(entry(2), None).unwrap();
    assert!(operation_records(&l).unwrap_err().is(LDP_003))
}

#[tokio::test]
async fn ack_after_final_transaction() -> Result<()> {
    let mock = Rpc::new([captured(V0)]);
    let s = RpcStreamer::transaction(archive_config(&mock))?;
    let log = Log::default();
    s.start_archive(one().on_checkpoint(1, checkpoint(&log)), |tx| {
        if tx.transaction_index() == 50 {
            s.stop()
        }
        ignore(tx)
    })
    .await?;
    assert_eq!(&*log.lock().unwrap(), &[N]);
    assert_eq!(s.next_ledger(), Some(N + 1));
    Ok(())
}
struct Cancel {
    mock: Rpc,
    signal: CancellationToken,
    at: &'static str,
}
#[async_trait]
impl RpcTransport for Cancel {
    async fn request(&self, name: &str, params: Value) -> Result<Value> {
        let data = self.mock.request(name, params).await?;
        if name == self.at {
            self.signal.cancel()
        }
        Ok(data)
    }
}
fn interrupted(mock: &Rpc, token: &CancellationToken, at: &'static str) -> RpcClient {
    RpcClient::with_transport(Cancel {
        mock: mock.clone(),
        signal: token.clone(),
        at,
    })
}

#[tokio::test]
async fn cancelled_while_fetching_live() -> Result<()> {
    let r = Rpc::new([ready(), ready(), captured(V0)]);
    let opts = one();
    let s = RpcStreamer::transaction(interrupted(&r, &opts.signal, "getLedgers"))?;
    s.start_live(opts, fail).await?;
    assert_eq!(s.next_ledger(), Some(N));
    assert_eq!(r.called().len(), 3);
    Ok(())
}

#[tokio::test]
async fn cancelled_while_discovering_live() -> Result<()> {
    let r = Rpc::new([
        ready(),
        ready(),
        captured(V0),
        json!({"passphrase":MAINNET}),
    ]);
    let opts = one();
    let s = RpcStreamer::transaction(interrupted(&r, &opts.signal, "getNetwork"))?;
    s.start_live(opts, fail).await?;
    assert_eq!(s.next_ledger(), Some(N));
    assert_eq!(r.called().last().unwrap(), "getNetwork");
    Ok(())
}

#[tokio::test]
async fn cancelled_while_discovering_archive() -> Result<()> {
    let r = Rpc::new([captured(V0), json!({"passphrase":MAINNET})]);
    let opts = one();
    let s = RpcStreamer::operation(config(&Rpc::default()).with_archive(interrupted(
        &r,
        &opts.signal,
        "getNetwork",
    )))?;
    s.start_archive(opts, fail).await?;
    assert_eq!(s.next_ledger(), Some(N));
    Ok(())
}

#[tokio::test]
async fn automatic_transactions() -> Result<()> {
    let rpc = Rpc::new([ready(), ready(), captured(V0)]);
    let s = RpcStreamer::transaction(live(&rpc))?;
    let log = Log::default();
    let mut items = Collect::default();
    s.start_with(
        Mode::Auto,
        one().on_checkpoint(1, checkpoint(&log)),
        &mut items,
    )
    .await?;
    assert_eq!(items.0.len(), 51);
    assert_eq!(&*log.lock().unwrap(), &[N]);
    Ok(())
}

#[tokio::test]
async fn live_transactions() -> Result<()> {
    let rpc = Rpc::new([ready(), ready(), captured(V0)]);
    let s = RpcStreamer::transaction(live(&rpc))?;
    let log = Log::default();
    let mut items = Collect::default();
    s.start_with(
        Mode::Live,
        one().on_checkpoint(1, checkpoint(&log)),
        &mut items,
    )
    .await?;
    assert_eq!(items.0.len(), 51);
    assert_eq!(&*log.lock().unwrap(), &[N]);
    Ok(())
}

#[tokio::test]
async fn archive_replay() -> Result<()> {
    let rpc = Rpc::new([captured(V0), captured(V0)]);
    let s = RpcStreamer::transaction(archive_config(&rpc))?;
    let mut first = None;
    s.start_archive(one().on_checkpoint(1, fail), |tx| {
        first = Some(tx.transaction_hash().to_owned());
        s.stop();
        ignore(tx)
    })
    .await?;
    assert_eq!(s.next_ledger(), Some(N));
    let mut got = Collect::default();
    s.start_with(
        Mode::Archive,
        StartOptions::range(s.next_ledger().unwrap(), N),
        &mut got,
    )
    .await?;
    assert_eq!(got.0.len(), 51);
    assert_eq!(got.0[0].transaction_hash(), first.unwrap());
    Ok(())
}

#[tokio::test]
async fn abort_during_partial_live() -> Result<()> {
    let rpc = Rpc::new([ready(), ready(), captured(V0)]);
    let s = RpcStreamer::transaction(live(&rpc))?;
    let opts = one().on_checkpoint(1, fail);
    let signal = opts.signal.clone();
    let mut count = 0;
    s.start_live(opts, |tx| {
        count += 1;
        signal.cancel();
        ignore(tx)
    })
    .await?;
    assert_eq!(s.next_ledger(), Some(N));
    assert_eq!(count, 1);
    Ok(())
}

#[tokio::test]
async fn stop_after_first_operation() -> Result<()> {
    let s = RpcStreamer::operation(archive_config(&Rpc::new([captured(V0)])))?;
    let mut count = 0;
    s.start_archive(one().on_checkpoint(1, fail), |op| {
        count += 1;
        s.stop();
        ignore(op)
    })
    .await?;
    assert_eq!(s.next_ledger(), Some(N));
    assert_eq!(count, 1);
    Ok(())
}

#[tokio::test]
async fn stop_at_final_operation() -> Result<()> {
    let expected = operation_records(&Ledger::from_json(raw(V0), Some(MAINNET))?)?.len();
    let s = RpcStreamer::operation(archive_config(&Rpc::new([captured(V0)])))?;
    let mut count = 0;
    let log = Log::default();
    s.start_archive(one().on_checkpoint(1, checkpoint(&log)), |op| {
        count += 1;
        if count == expected {
            s.stop()
        }
        ignore(op)
    })
    .await?;
    assert_eq!(s.next_ledger(), Some(N + 1));
    assert_eq!(count, expected);
    assert_eq!(&*log.lock().unwrap(), &[N]);
    Ok(())
}

#[tokio::test]
async fn preserve_archive_handler_error() {
    let s = RpcStreamer::operation(archive_config(&Rpc::new([captured(V0)]))).unwrap();
    let e = s.start_archive(one(), fail).await.unwrap_err();
    assert_eq!(e.message, "consumer rejected");
    assert_eq!(s.next_ledger(), Some(N))
}

#[tokio::test]
async fn archive_explicit_skip() -> Result<()> {
    let s = RpcStreamer::transaction(archive_config(&Rpc::new([captured(V0)])))?;
    s.start_archive(
        one()
            .on_checkpoint(1, fail)
            .on_error(|e, n| e.is(RPC_006) && n == N),
        fail,
    )
    .await?;
    assert_eq!(s.next_ledger(), Some(N + 1));
    Ok(())
}

#[tokio::test]
async fn preserve_live_failure() {
    let s = RpcStreamer::transaction(live(&Rpc::new([ready(), ready(), captured(V0)]))).unwrap();
    let e = s.start_live(one(), fail).await.unwrap_err();
    assert_eq!(e.message, "consumer rejected");
    assert_eq!(s.next_ledger(), Some(N))
}

#[tokio::test]
async fn no_delivery_after_stop() -> Result<()> {
    let rpc = Rpc::new([ready(), ready(), page(N + 1)]);
    let s = RpcStreamer::operation(live(&rpc))?;
    s.start_live(one(), fail).await?;
    assert_eq!(s.next_ledger(), Some(N + 1));
    Ok(())
}

#[tokio::test]
async fn empty_archive() -> Result<()> {
    let s = RpcStreamer::operation(archive_config(&Rpc::new([json!({"ledgers":[]})])))?;
    s.start_archive(once(), fail).await?;
    assert_eq!(s.next_ledger(), Some(100));
    Ok(())
}

#[tokio::test]
async fn cancelled_archive_fetch() -> Result<()> {
    let r = Rpc::new([page(99)]);
    let opts = once();
    let s = RpcStreamer::operation(config(&Rpc::default()).with_archive(interrupted(
        &r,
        &opts.signal,
        "getLedgers",
    )))?;
    s.start_archive(opts, fail).await?;
    assert_eq!(s.next_ledger(), Some(99));
    Ok(())
}

#[tokio::test]
async fn malformed_records_live() {
    let rpc = Rpc::new([ready(), ready(), page(N)]);
    let s = RpcStreamer::operation(live(&rpc)).unwrap();
    assert!(s.start_live(one(), ignore).await.unwrap_err().is(LDP_003))
}

#[tokio::test]
async fn malformed_records_archive() {
    let s = RpcStreamer::transaction(archive_config(&Rpc::new([page(N)]))).unwrap();
    assert!(
        s.start_archive(one(), ignore)
            .await
            .unwrap_err()
            .is(LDP_003)
    )
}

#[tokio::test]
async fn events_cancel_in_flight() -> Result<()> {
    let m = Rpc::new([page(99)]);
    let o = once();
    let rpc = interrupted(&m, &o.signal, "getLedgers");
    let s = RpcStreamer::event(config(&Rpc::default()).with_archive(rpc), vec![])?;
    s.start_archive(o, fail).await?;
    assert_eq!(s.next_ledger(), Some(99));
    Ok(())
}

#[tokio::test]
async fn events_cancel_after_one() -> Result<()> {
    let s = RpcStreamer::event(archive_config(&Rpc::new([captured(V2)])), vec![])?;
    let mut count = 0;
    s.start_archive(
        StartOptions::range(60661500, 60661500).on_checkpoint(1, fail),
        |event| {
            count += 1;
            s.stop();
            ignore(event)
        },
    )
    .await?;
    assert_eq!(count, 1);
    assert_eq!(s.next_ledger(), Some(60661500));
    Ok(())
}

#[tokio::test]
async fn event_legacy_meta_fails() {
    use stellar_colibri::{wire, xdr::*};
    let meta = LedgerCloseMeta::V1(LedgerCloseMetaV1 {
        tx_processing: vec![TransactionResultMeta::default()].try_into().unwrap(),
        ..Default::default()
    });
    let mut reply = page(55_000_000);
    reply["ledgers"][0]["metadataXdr"] = json!(wire::base64(&meta).unwrap());
    let s = RpcStreamer::event(archive_config(&Rpc::new([reply])), vec![]).unwrap();
    let e = s
        .start_archive(StartOptions::range(55000000, 55000000), ignore)
        .await
        .unwrap_err();
    assert!(e.is(EVP_003))
}

#[tokio::test]
async fn event_archive_cancellation_on_empty_response_keeps_the_requested_ledger() -> Result<()> {
    let rpc = Rpc::new([json!({"ledgers":[]})]);
    let opts = one().on_checkpoint(1, fail);
    let config =
        config(&Rpc::default()).with_archive(interrupted(&rpc, &opts.signal, "getLedgers"));
    let stream = RpcStreamer::event(config, vec![])?;
    stream.start_archive(opts, fail).await?;
    assert_eq!(stream.next_ledger(), Some(N));
    assert_eq!(rpc.called(), ["getLedgers"]);
    Ok(())
}
