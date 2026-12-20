use colibri_examples::ExampleResult;
use std::time::Duration;
use stellar_colibri::{
    EventFilter, EventType, RpcStreamer,
    event::sac::TransferEvent,
    network::MAINNET,
    streamer::{StartOptions, StreamConfig, StreamOptions},
};

#[tokio::main]
async fn main() -> ExampleResult {
    // Contract ID and topic together isolate XLM transfers on Mainnet.
    let xlm = "CAS3J7GYLGXMF6TDJBBYYSE3HQ6BBSMLNUQ34T6TZMYMW2EVH34XOWMA".parse()?;
    let transfer = EventFilter::new()
        .contract(xlm)
        .of_type(EventType::Contract)
        .topic(TransferEvent::to_topic_filter(&[])?);

    // Read pages from the live RPC. A larger page reduces round trips on a busy network.
    let config = StreamConfig {
        passphrase: Some(MAINNET.into()),
        options: StreamOptions {
            limit: 1_000,
            wait_ledger_interval: Duration::from_secs(5),
            paging_interval: Duration::from_millis(500),
            ..Default::default()
        },
        ..StreamConfig::from("https://rpc.lightsail.network/")
    };
    let events = RpcStreamer::event(config, vec![transfer])?;

    // Include the current ledger and four future ledgers. The stream waits for each to close.
    let start = events.rpc().latest_ledger().await?.sequence;
    let stop = start.checked_add(4).ok_or("Ledger range overflow")?;
    println!("Watching XLM transfers from ledger {start} through {stop}…");
    let mut count = 0;
    events
        .start_live(StartOptions::range(start, stop), |event| {
            count += 1;
            async move {
                let payment = TransferEvent::from_event(&event)?;
                println!(
                    "Event {} in ledger {} from transaction {}",
                    event.id, event.ledger, event.tx_hash
                );
                println!(
                    "{} units of {} from {} to {}",
                    payment.amount, payment.asset_name, payment.from, payment.to
                );

                // A muxed destination adds a routing ID without creating a second account.
                if let Some(id) = &payment.to_muxed_id {
                    println!("Destination muxed ID {id:?}");
                }
                Ok(())
            }
        })
        .await?;
    println!("Processed {count} XLM transfers");
    Ok(())
}
