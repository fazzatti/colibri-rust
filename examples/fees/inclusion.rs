use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{Client, TransactionConfig, TransactionFee, transaction};

#[tokio::main]
async fn main() -> ExampleResult {
    // Both payments are included together. Each payment uses the transaction source by default.
    let client = Client::new(network()?)?;
    let sender = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;
    let xlm = client.native_xlm();
    let first = xlm.transfer_operation(recipient.public_key(), "1", None)?;
    let second = xlm.transfer_operation(recipient.public_key(), "2", None)?;

    // The exact inclusion bid applies once. Its odd value shows that no per-operation rounding occurs.
    let config = TransactionConfig::signed_by(&sender)
        .fee(TransactionFee::Inclusion(205))
        .timeout(120);
    println!("Sending two payments with a total inclusion bid…");
    let receipt = client.classic(config.operations([first, second])).await?;

    // A lightly loaded network may charge less than the bid.
    let envelope = &receipt.submission.response.envelope_xdr;
    let bid = transaction::total_fee(envelope);
    println!("Confirmed envelope fee bid {bid} stroops");
    println!("Actually charged {} stroops", receipt.fee_charged);
    println!("Transaction {}", receipt.submission.hash);
    assert_eq!(bid, 205);
    Ok(())
}
