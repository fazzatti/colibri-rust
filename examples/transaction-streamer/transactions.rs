use colibri_examples::{ExampleResult, network};
use stellar_colibri::{RpcStreamer, streamer::StartOptions};

#[tokio::main]
async fn main() -> ExampleResult {
    // The network passphrase lets Colibri associate transaction envelopes with their result hashes.
    let stream = RpcStreamer::transaction(network()?)?;
    let first = stream.rpc().latest_ledger().await?.sequence;
    let last = first.checked_add(4).ok_or("Ledger range overflow")?;
    println!("Listening for transactions from ledger {first} through {last}…");

    // Both successful and failed transactions are useful when following a submission.
    let mut count = 0;
    stream
        .start_live(StartOptions::range(first, last), |record| {
            let ledger = record.ledger_sequence();
            let hash = record.transaction_hash();
            let status = record.transaction_status();
            println!("Ledger {ledger} transaction {hash} {status:?}");
            count += 1;
            async { Ok(()) }
        })
        .await?;
    println!("Finished the bounded range with {count} transactions");
    Ok(())
}
