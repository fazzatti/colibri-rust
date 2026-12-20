use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{Client, TransactionConfig, TransactionFee, transaction};

#[tokio::main]
async fn main() -> ExampleResult {
    // Two payments in a single envelope share one sequence number and succeed or fail together.
    let client = Client::new(network()?)?;
    let sender = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;
    let xlm = client.native_xlm();
    let first = xlm.transfer_operation(recipient.public_key(), "1", None)?;
    let second = xlm.transfer_operation(recipient.public_key(), "2", None)?;

    // A base bid applies to each operation. Two operations at 100 stroops imply a bid of 200.
    let config = TransactionConfig::signed_by(&sender)
        .fee(TransactionFee::Base(100))
        .timeout(120);
    println!("Sending two payments with a per-operation fee bid…");
    let receipt = client.classic(config.operations([first, second])).await?;

    // Read the bid from the confirmed envelope, then compare it with the ledger's charge.
    let envelope = &receipt.submission.response.envelope_xdr;
    let bid = transaction::total_fee(envelope);
    println!("Confirmed envelope fee bid {bid} stroops");
    println!("Actually charged {} stroops", receipt.fee_charged);
    println!("Transaction {}", receipt.submission.hash);
    assert_eq!(bid, 200);
    Ok(())
}
