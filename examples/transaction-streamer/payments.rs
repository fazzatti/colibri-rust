use colibri_examples::{ExampleResult, network};
use std::future::ready;
use stellar_colibri::{
    RpcStreamer,
    asset::canonical,
    streamer::{StartOptions, TransactionStatus},
    to_decimals,
    xdr::OperationBody,
};

#[tokio::main]
async fn main() -> ExampleResult {
    // Payment operations are nested inside transactions. Limit the lesson to five ledgers.
    let stream = RpcStreamer::operation(network()?)?;
    let first = stream.rpc().latest_ledger().await?.sequence;
    let last = first.checked_add(4).ok_or("Ledger range overflow")?;
    println!("Listening for payments from ledger {first} through {last}…");

    // Failed transactions cannot transfer funds. Retain only classic payment operations from successful ones.
    let mut count = 0;
    stream.start_live(StartOptions::range(first, last), |record| {
        if record.transaction_status() != TransactionStatus::Success {
            return ready(Ok(()));
        }
        let OperationBody::Payment(payment) = &record.operation().body else {
            return ready(Ok(()));
        };

        // Seven decimal places apply to native and issued classic assets.
        let ledger = record.ledger_sequence();
        let hash = record.transaction_hash();
        let index = record.operation_index();
        let asset = canonical(&payment.asset);
        let to = &payment.destination;
        ready(to_decimals(payment.amount, 7).map(|amount| {
            println!("Ledger {ledger} transaction {hash} operation {index} paid {amount} {asset} to {to}");
            count += 1;
        }))
    }).await?;
    println!("Successful payment operations in the range {count}");
    Ok(())
}
