use super::*;
use stellar_colibri::{
    ContractId,
    event::{Segment, sac},
    rpc::{RpcTransport, with_archive_read_retries},
    values,
};
use tokio::sync::OnceCell;

const FIRST: u32 = 59895694;
const LAST: u32 = 59895695;
const KALE: &str = "CB23WRDQWGSP6YPMY4UV5C4OW5CBTXKYN3XEATG7KJEZCXMJBYEHOUOV";
const XLM: &str = "CAS3J7GYLGXMF6TDJBBYYSE3HQ6BBSMLNUQ34T6TZMYMW2EVH34XOWMA";
const ONE: &str = include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v2_59895694.json");
const TWO: &str = include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v2_59895695.json");

const NATIVE_LEDGER: u32 = 60_044_284;
const NATIVE: &str =
    include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v2_60044284.json");

struct Archive {
    provider: Option<RpcClient>,
}
#[async_trait]
impl RpcTransport for Archive {
    async fn request(&self, method: &str, params: Value) -> Result<Value> {
        static CACHE: [OnceCell<Value>; 7] = [const { OnceCell::const_new() }; 7];
        assert_eq!(method, "getLedgers");
        assert_eq!(params["pagination"], json!({"limit":1}));
        let seq = params["startLedger"].as_u64().unwrap() as u32;
        let (index, body) = match seq {
            30000000 => (0, V0),
            55000000 => (1, V1),
            60661500 => (2, V2),
            60661501 => (3, NEXT),
            FIRST => (4, ONE),
            LAST => (5, TWO),
            NATIVE_LEDGER => (6, NATIVE),
            _ => panic!("unexpected ledger {seq}"),
        };
        CACHE[index]
            .get_or_try_init(|| async {
                match &self.provider {
                    Some(rpc) => {
                        let response = rpc.request(method, params).await?;
                        assert_eq!(response["ledgers"][0]["hash"], raw(body)["hash"]);
                        Ok(response)
                    }
                    None => Ok(captured(body)),
                }
            })
            .await
            .cloned()
    }
}
fn live_archive() -> bool {
    std::env::var("COLIBRI_LIVE_ARCHIVE").as_deref() == Ok("1")
}
fn cfg() -> StreamConfig {
    let live = if live_archive() {
        StreamConfig::from("https://rpc.lightsail.network/")
    } else {
        config(&Rpc::new([
            window(62000000, 62000080),
            window(62000000, 62000080),
        ]))
    };
    StreamConfig {
        passphrase: Some(MAINNET.into()),
        ..live.with_options(fast())
    }
}
fn history() -> RpcClient {
    let provider = live_archive().then(|| {
        with_archive_read_retries(
            StreamConfig::from("https://archive-rpc.lightsail.network/")
                .resolve_live()
                .unwrap(),
        )
    });
    RpcClient::with_transport(Archive { provider })
}
fn pair() -> StartOptions {
    StartOptions::range(FIRST, LAST)
}
fn range() -> StartOptions {
    StartOptions::range(60661500, 60661501)
}
fn kale() -> EventFilter {
    EventFilter::new()
        .of_type(EventType::Contract)
        .contract(KALE.parse().unwrap())
}
fn events(filters: Vec<EventFilter>) -> RpcStreamer<Event> {
    RpcStreamer::event(cfg().with_archive(history()), filters).unwrap()
}
fn ledgers() -> RpcStreamer<Ledger> {
    RpcStreamer::ledger(cfg().with_archive(history())).unwrap()
}

#[tokio::test]
async fn creates_event_stream() {
    let s = RpcStreamer::event(cfg(), vec![]).unwrap();
    assert!(s.rpc().health().await.unwrap().latest_ledger.is_some())
}

#[tokio::test]
async fn accepts_event_filters() {
    let s = RpcStreamer::event(cfg(), vec![kale()]).unwrap();
    assert_eq!(s.next_ledger(), None)
}

#[tokio::test]
async fn accepts_event_archive() {
    assert!(events(vec![]).archive_rpc().is_some())
}

#[tokio::test]
async fn sets_event_archive() {
    let mut s = RpcStreamer::event(cfg(), vec![]).unwrap();
    s.set_archive_rpc(history()).unwrap();
    assert!(s.archive_rpc().is_some())
}

#[tokio::test]
async fn all_archive_events() -> Result<()> {
    let mut got = Collect::default();
    events(vec![])
        .start_with(Mode::Archive, pair(), &mut got)
        .await?;
    assert_eq!(got.0.len(), 1098);
    assert!(got.0.first().unwrap().ledger == FIRST && got.0.last().unwrap().ledger == LAST);
    Ok(())
}

#[tokio::test]
async fn contract_type() -> Result<()> {
    let s = events(vec![EventFilter::new().of_type(EventType::Contract)]);
    let mut got = Collect::default();
    s.start_with(Mode::Archive, pair(), &mut got).await?;
    assert!(!got.0.is_empty());
    assert!(got.0.iter().all(|e| e.event_type == EventType::Contract));
    Ok(())
}

#[tokio::test]
async fn nine_kale_mints() -> Result<()> {
    let s = events(vec![kale()]);
    let mut got = Collect::default();
    s.start_with(Mode::Archive, pair(), &mut got).await?;
    let id: ContractId = KALE.parse().unwrap();
    assert_eq!(got.0.len(), 9);
    assert!(
        got.0
            .iter()
            .all(|e| e.contract_id.as_ref() == Some(&id) && sac::MintEvent::is(e))
    );
    Ok(())
}

#[tokio::test]
async fn xlm_only() -> Result<()> {
    let id: ContractId = XLM.parse().unwrap();
    let s = events(vec![
        EventFilter::new()
            .of_type(EventType::Contract)
            .contract(id.clone()),
    ]);
    let mut got = Collect::default();
    s.start_with(Mode::Archive, pair(), &mut got).await?;
    assert!(!got.0.is_empty());
    assert!(got.0.iter().all(|e| e.contract_id.as_ref() == Some(&id)));
    Ok(())
}

#[tokio::test]
async fn mint_topic() -> Result<()> {
    let filter = EventFilter::new()
        .of_type(EventType::Contract)
        .topic(vec![Segment::Exact(values::symbol("mint")?), Segment::Rest]);
    let s = events(vec![filter]);
    let mut got = Collect::default();
    s.start_with(Mode::Archive, pair(), &mut got).await?;
    assert_eq!(got.0.len(), 200);
    Ok(())
}

#[tokio::test]
async fn automatic_archive_events() -> Result<()> {
    let mut got = Collect::default();
    events(vec![])
        .start_with(Mode::Auto, pair(), &mut got)
        .await?;
    assert_eq!(got.0.len(), 1098);
    Ok(())
}

#[tokio::test]
async fn resume_events() -> Result<()> {
    let s = events(vec![kale()]);
    let mut first = Collect::default();
    let mut second = Collect::default();
    s.start_with(Mode::Archive, StartOptions::range(FIRST, FIRST), &mut first)
        .await?;
    let next = s.next_ledger().unwrap();
    assert_eq!(next, LAST);
    s.start_with(Mode::Archive, StartOptions::range(next, LAST), &mut second)
        .await?;
    assert_eq!(first.0.len() + second.0.len(), 9);
    Ok(())
}

#[tokio::test]
async fn event_checkpoints() -> Result<()> {
    let log = Log::default();
    events(vec![])
        .start_archive(pair().on_checkpoint(1, checkpoint(&log)), ignore)
        .await?;
    assert_eq!(&*log.lock().unwrap(), &[FIRST, LAST]);
    Ok(())
}

#[tokio::test]
async fn event_consumer_can_skip() -> Result<()> {
    let log = Log::default();
    let errors = log.clone();
    let s = events(vec![]);
    let opts = pair().on_error(move |e, n| {
        errors.lock().unwrap().push(n);
        e.is(RPC_006)
    });
    s.start_archive(opts, |event| async move {
        if event.ledger == FIRST {
            fail(event).await
        } else {
            Ok(())
        }
    })
    .await?;
    assert_eq!(&*log.lock().unwrap(), &[FIRST]);
    assert_eq!(s.next_ledger(), Some(LAST + 1));
    Ok(())
}

#[tokio::test]
async fn creates_ledger_stream() {
    let s = RpcStreamer::ledger(cfg()).unwrap();
    assert_eq!(s.rpc().health().await.unwrap().status, "healthy")
}

#[tokio::test]
async fn ledger_archive() {
    assert!(ledgers().archive_rpc().is_some())
}

#[tokio::test]
async fn sets_ledger_archive() {
    let mut s = RpcStreamer::ledger(cfg()).unwrap();
    s.set_archive_rpc(history()).unwrap();
    assert!(s.archive_rpc().is_some())
}

#[tokio::test]
async fn v2_pair() -> Result<()> {
    let mut got = Collect::default();
    ledgers()
        .start_with(Mode::Archive, range(), &mut got)
        .await?;
    assert_eq!(
        got.0.iter().map(Ledger::sequence).collect::<Vec<_>>(),
        [60661500, 60661501]
    );
    Ok(())
}

#[tokio::test]
async fn v2_hashes() -> Result<()> {
    let mut got = Collect::default();
    ledgers()
        .start_with(Mode::Archive, range(), &mut got)
        .await?;
    assert_eq!(got.0[0].hash(), raw(V2)["hash"]);
    assert_eq!(got.0[1].hash(), raw(NEXT)["hash"]);
    Ok(())
}

#[tokio::test]
async fn v2_close_times() -> Result<()> {
    let mut got = Collect::default();
    ledgers()
        .start_with(Mode::Archive, range(), &mut got)
        .await?;
    assert_eq!(
        got.0[0].ledger_close_time().to_string(),
        raw(V2)["ledgerCloseTime"]
    );
    assert_eq!(
        got.0[1].ledger_close_time().to_string(),
        raw(NEXT)["ledgerCloseTime"]
    );
    Ok(())
}

#[tokio::test]
async fn v0() -> Result<()> {
    let mut got = Collect::default();
    ledgers()
        .start_with(
            Mode::Archive,
            StartOptions::range(30000000, 30000000),
            &mut got,
        )
        .await?;
    let row = &got.0[0];
    assert_eq!(row.sequence(), 30000000);
    assert_eq!(row.hash(), raw(V0)["hash"]);
    assert_eq!(row.version()?, 0);
    assert_eq!(
        row.ledger_close_time().to_string(),
        raw(V0)["ledgerCloseTime"]
    );
    Ok(())
}

#[tokio::test]
async fn v1() -> Result<()> {
    let mut got = Collect::default();
    ledgers()
        .start_with(
            Mode::Archive,
            StartOptions::range(55000000, 55000000),
            &mut got,
        )
        .await?;
    let row = &got.0[0];
    assert_eq!(row.sequence(), 55000000);
    assert_eq!(row.hash(), raw(V1)["hash"]);
    assert_eq!(row.version()?, 1);
    assert_eq!(
        row.ledger_close_time().to_string(),
        raw(V1)["ledgerCloseTime"]
    );
    Ok(())
}

#[tokio::test]
async fn transaction_structure() -> Result<()> {
    let mut got = Collect::default();
    ledgers()
        .start_with(Mode::Archive, range(), &mut got)
        .await?;
    let txs = got
        .0
        .iter()
        .map(Ledger::transactions)
        .collect::<Result<Vec<_>>>()?;
    assert!(txs.iter().all(|v| !v.is_empty()));
    assert!(
        txs.iter()
            .flatten()
            .all(|t| t.hash().len() == 64 && t.has_envelope())
    );
    Ok(())
}

#[tokio::test]
async fn properties() -> Result<()> {
    let mut got = Collect::default();
    ledgers()
        .start_with(Mode::Archive, range(), &mut got)
        .await?;
    let row = &got.0[0];
    assert!(row.total_coins()? > 0);
    assert!(row.fee_pool()? >= 0);
    assert!(row.protocol_version()? > 0);
    assert_eq!(row.previous_ledger_hash()?.len(), 64);
    Ok(())
}

#[tokio::test]
async fn chain() -> Result<()> {
    let mut got = Collect::default();
    ledgers()
        .start_with(Mode::Archive, range(), &mut got)
        .await?;
    assert_eq!(got.0[1].previous_ledger_hash()?, got.0[0].hash());
    Ok(())
}

#[tokio::test]
async fn all_versions() -> Result<()> {
    let s = ledgers();
    let mut got = Collect::default();
    s.start_with(
        Mode::Archive,
        StartOptions::range(30000000, 30000000),
        &mut got,
    )
    .await?;
    s.start_with(
        Mode::Archive,
        StartOptions::range(55000000, 55000000),
        &mut got,
    )
    .await?;
    s.start_with(Mode::Archive, range(), &mut got).await?;
    assert_eq!(
        got.0
            .iter()
            .map(Ledger::version)
            .collect::<Result<Vec<_>>>()?,
        [0, 1, 2, 2]
    );
    Ok(())
}

#[tokio::test]
async fn auto_archive() -> Result<()> {
    let mut got = Collect::default();
    ledgers().start_with(Mode::Auto, range(), &mut got).await?;
    assert_eq!(got.0.len(), 2);
    assert_eq!(got.0[0].sequence(), 60661500);
    Ok(())
}

#[tokio::test]
async fn stop_and_resume() -> Result<()> {
    let s = ledgers();
    let mut got = vec![];
    s.start_archive(range(), |l| {
        got.push(l.sequence());
        s.stop();
        ignore(l)
    })
    .await?;
    s.start_archive(
        StartOptions::range(s.next_ledger().unwrap(), 60661501),
        |l| {
            got.push(l.sequence());
            ignore(l)
        },
    )
    .await?;
    assert_eq!(got, [60661500, 60661501]);
    Ok(())
}

#[tokio::test]
async fn ledger_checkpoints() -> Result<()> {
    let log = Log::default();
    ledgers()
        .start_archive(range().on_checkpoint(1, checkpoint(&log)), ignore)
        .await?;
    assert_eq!(&*log.lock().unwrap(), &[60661500, 60661501]);
    Ok(())
}

#[tokio::test]
async fn skip_rejected() -> Result<()> {
    let log = Log::default();
    let opts = range()
        .on_checkpoint(1, checkpoint(&log))
        .on_error(|_, _| true);
    ledgers()
        .start_archive(opts, |l| async move {
            if l.sequence() == 60661500 {
                fail(l).await
            } else {
                Ok(())
            }
        })
        .await?;
    assert_eq!(&*log.lock().unwrap(), &[60661501]);
    Ok(())
}
fn xlm_transfer_filter() -> EventFilter {
    EventFilter::new()
        .contract(XLM.parse().unwrap())
        .of_type(EventType::Contract)
        .topic(sac::TransferEvent::to_topic_filter(&[]).unwrap())
}

#[tokio::test]
async fn streams_mainnet_xlm_transfers_with_muxed_recipients() -> Result<()> {
    let s = events(vec![xlm_transfer_filter()]);
    let mut got = Collect::default();
    s.start_with(
        Mode::Archive,
        StartOptions::range(NATIVE_LEDGER, NATIVE_LEDGER),
        &mut got,
    )
    .await?;
    assert_eq!(got.0.len(), 45);
    assert!(got.0.iter().all(|e| e.ledger == NATIVE_LEDGER));
    let mut muxed = Vec::new();
    for event in &got.0 {
        let t = sac::TransferEvent::from_event(event)?;
        if t.to_muxed_id.is_some() {
            muxed.push(t);
        }
    }
    assert!(!muxed.is_empty());
    assert!(muxed.len() < got.0.len());
    Ok(())
}

#[tokio::test]
async fn archived_muxed_payments_have_positive_native_amounts() -> Result<()> {
    let mut transfers = Collect::default();
    let s = events(vec![xlm_transfer_filter()]);
    s.start_with(
        Mode::Archive,
        StartOptions::range(NATIVE_LEDGER, NATIVE_LEDGER),
        &mut transfers,
    )
    .await?;
    let mut matched = false;
    for event in &transfers.0 {
        let transfer = sac::TransferEvent::from_event(event)?;
        if transfer.to_muxed_id.is_some() {
            assert!(transfer.amount > 0);
            assert_eq!(transfer.asset()?, stellar_colibri::xdr::Asset::Native);
            matched = true;
        }
    }
    assert!(matched);
    Ok(())
}

#[tokio::test]
async fn transfer_recognizer_accepts_both_value_layouts_in_archive() -> Result<()> {
    let mut got = Collect::default();
    events(vec![xlm_transfer_filter()])
        .start_with(
            Mode::Archive,
            StartOptions::range(NATIVE_LEDGER, NATIVE_LEDGER),
            &mut got,
        )
        .await?;
    assert!(
        got.0
            .iter()
            .any(|e| matches!(e.scval_value, stellar_colibri::xdr::ScVal::Map(_)))
    );
    assert!(
        got.0
            .iter()
            .any(|e| matches!(e.scval_value, stellar_colibri::xdr::ScVal::I128(_)))
    );
    assert!(got.0.iter().all(|event| sac::TransferEvent::is(event)));
    Ok(())
}
