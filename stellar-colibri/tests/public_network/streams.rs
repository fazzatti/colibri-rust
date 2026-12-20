use stellar_colibri::{
    ContractId, EventFilter, EventType, Result, network::MAINNET, rpc::with_archive_read_retries,
    streamer::*,
};
const RPC: &str = "https://rpc.lightsail.network/";
fn config() -> Result<StreamConfig> {
    let client = StreamConfig::from(RPC).resolve_live()?;
    Ok(StreamConfig {
        passphrase: Some(MAINNET.into()),
        options: StreamOptions {
            limit: 1000,
            ..Default::default()
        },
        ..with_archive_read_retries(client).into()
    })
}
async fn at_tip<T>(stream: &RpcStreamer<T>) -> Result<StartOptions> {
    let n = stream
        .rpc()
        .health()
        .await?
        .latest_ledger
        .unwrap()
        .saturating_sub(2);
    Ok(StartOptions::range(n, n))
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn live_events() -> Result<()> {
    let s = RpcStreamer::event(config()?, vec![])?;
    let opts = at_tip(&s).await?;
    let ledger = opts.start_ledger.unwrap();
    s.start_live(opts, |event| async move {
        assert_eq!(event.ledger, ledger);
        Ok(())
    })
    .await?;
    assert_eq!(s.next_ledger(), Some(ledger + 1));
    Ok(())
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn live_event_type() -> Result<()> {
    let s = RpcStreamer::event(
        config()?,
        vec![EventFilter::new().of_type(EventType::Contract)],
    )?;
    s.start_live(at_tip(&s).await?, |event| async move {
        assert_eq!(event.event_type, EventType::Contract);
        Ok(())
    })
    .await
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn live_contract_id() -> Result<()> {
    let xlm: ContractId = "CAS3J7GYLGXMF6TDJBBYYSE3HQ6BBSMLNUQ34T6TZMYMW2EVH34XOWMA"
        .parse()
        .unwrap();
    let s = RpcStreamer::event(config()?, vec![EventFilter::new().contract(xlm.clone())])?;
    s.start_live(at_tip(&s).await?, |event| {
        assert_eq!(event.contract_id.as_ref(), Some(&xlm));
        async { Ok(()) }
    })
    .await
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn live_ledger() -> Result<()> {
    let s = RpcStreamer::ledger(config()?)?;
    let opts = at_tip(&s).await?;
    let n = opts.start_ledger.unwrap();
    s.start_live(opts, |ledger| async move {
        assert_eq!(ledger.sequence(), n);
        assert!(ledger.protocol_version()? > 0);
        Ok(())
    })
    .await?;
    assert_eq!(s.next_ledger(), Some(n + 1));
    Ok(())
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn live_ledger_hash() -> Result<()> {
    let s = RpcStreamer::ledger(config()?)?;
    s.start_live(at_tip(&s).await?, |ledger| async move {
        assert_eq!(hex::decode(ledger.hash()).unwrap().len(), 32);
        assert_eq!(ledger.hash(), hex::encode(ledger.header_entry()?.hash.0));
        Ok(())
    })
    .await
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn live_transactions() -> Result<()> {
    let s = RpcStreamer::ledger(config()?)?;
    s.start_live(at_tip(&s).await?, |ledger| async move {
        assert_eq!(ledger.transactions()?.len(), ledger.transaction_count()?);
        Ok(())
    })
    .await
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn auto_live() -> Result<()> {
    let s = RpcStreamer::ledger(config()?)?;
    let opts = at_tip(&s).await?;
    let n = opts.start_ledger.unwrap();
    s.start(opts, |row| async move {
        assert_eq!(row.sequence(), n);
        Ok(())
    })
    .await?;
    assert_eq!(s.next_ledger(), Some(n + 1));
    Ok(())
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn live_checkpoint() -> Result<()> {
    let s = RpcStreamer::ledger(config()?)?;
    let opts = at_tip(&s).await?;
    let n = opts.start_ledger.unwrap();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    s.start_live(
        opts.on_checkpoint(1, move |n| {
            tx.send(n).unwrap();
            async { Ok(()) }
        }),
        |_| async { Ok(()) },
    )
    .await?;
    assert_eq!(rx.try_recv().unwrap(), n);
    Ok(())
}
