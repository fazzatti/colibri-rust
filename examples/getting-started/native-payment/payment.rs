use colibri_examples::{ExampleResult, network};
use stellar_colibri::{
    Amount, Asset, Client, LocalSigner, TransactionConfig, TransactionFee,
    xdr::{Operation, OperationBody, OperationResultTr, PaymentOp},
};

#[tokio::main]
async fn main() -> ExampleResult {
    // Friendbot creates both accounts on Testnet. A payment can only reach an existing account.
    let client = Client::new(network()?)?;
    let sender = LocalSigner::generate_random();
    let recipient = LocalSigner::generate_random();
    println!("Funding the sender and recipient with test XLM…");
    client.fund(&sender.public_key()).await?;
    client.fund(&recipient.public_key()).await?;

    // The source pays a per-operation fee and signs before the transaction expires.
    let config = TransactionConfig::signed_by(&sender)
        .fee(TransactionFee::Base(100))
        .timeout(60);

    // XDR stores integer stroops. Parsing a decimal string avoids floating-point rounding.
    let one_xlm: Amount = "1".parse()?;
    let payment = Operation {
        source_account: None,
        body: OperationBody::Payment(PaymentOp {
            destination: recipient.public_key().into(),
            asset: Asset::Native,
            amount: one_xlm.stroops(),
        }),
    };

    // The classic pipeline looks up the sequence, builds, signs and waits for confirmation.
    println!("Sending one XLM to {}…", recipient.public_key());
    let receipt = client.classic(config.operation(payment)).await?;

    // The fee charged by the ledger can be lower than the bid.
    println!("Confirmed payment {}", receipt.submission.hash);
    println!("Ledger {}", receipt.submission.ledger);
    println!("Actual fee charged in stroops {}", receipt.fee_charged);
    let OperationResultTr::Payment(result) = &receipt.operations[0].result else {
        return Err("Expected a payment outcome".into());
    };
    println!("Payment result {result:?}");
    Ok(())
}
