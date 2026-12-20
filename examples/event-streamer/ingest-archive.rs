use colibri_examples::ExampleResult;
use std::time::Duration;
use stellar_colibri::{
    EventFilter, EventType, RpcStreamer,
    event::sac::MintEvent,
    network::MAINNET,
    streamer::{StartOptions, StreamConfig, StreamOptions},
};

#[tokio::main]
async fn main() -> ExampleResult {
    // Match the Mainnet KALE Stellar Asset Contract and its mint topic layout.
    let kale = "CB23WRDQWGSP6YPMY4UV5C4OW5CBTXKYN3XEATG7KJEZCXMJBYEHOUOV".parse()?;
    let mint = EventFilter::new()
        .contract(kale)
        .of_type(EventType::Contract)
        .topic(MintEvent::to_topic_filter(&[])?);

    // Live RPC supplies the retention window. The archive holds the historical ledger and its transaction metadata.
    let config = StreamConfig {
        passphrase: Some(MAINNET.into()),
        archive_rpc_url: Some("https://archive-rpc.lightsail.network/".into()),
        options: StreamOptions {
            wait_ledger_interval: Duration::from_secs(5),
            paging_interval: Duration::from_millis(500),
            ..Default::default()
        },
        ..StreamConfig::from("https://rpc.lightsail.network/")
    };
    let events = RpcStreamer::event(config, vec![mint])?;

    // Both bounds are inclusive. This fixed ledger contains nine matching mints.
    let ledger = 59_895_694;
    let mut count = 0;
    println!("Reading KALE mints from Mainnet ledger {ledger}…");
    events
        .start(StartOptions::range(ledger, ledger), |event| {
            count += 1;
            async move {
                // A matching topic selects candidates. Decode the payload before using the amount.
                let mint = MintEvent::from_event(&event)?;
                println!(
                    "Event {} in ledger {} from transaction {}",
                    event.id, event.ledger, event.tx_hash
                );
                println!(
                    "Minted {} units of {} to {}",
                    mint.amount, mint.asset_name, mint.to
                );
                Ok(())
            }
        })
        .await?;
    println!("Processed {count} KALE mints");
    assert_eq!(count, 9);
    Ok(())
}
