use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{Client, TransactionConfig, TransactionFee, transaction};

#[tokio::main]
async fn main() -> ExampleResult {
    // A Soroban transfer has both an inclusion bid and a simulated resource fee.
    let client = Client::new(network()?)?;
    let sender = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;
    let xlm = client.native_xlm().to_contract()?;
    let config = TransactionConfig::signed_by(&sender).timeout(120);
    xlm.deploy(config.clone()).await?;

    // Max lets the contract pipeline budget for both costs inside one total limit.
    let capped = config.fee(TransactionFee::Max(1_000_000));
    println!("Submitting a one-XLM contract transfer with a cap…");
    let receipt = xlm
        .transfer(&sender.address(), &recipient.address(), 10_000_000, capped)
        .await?;

    // A resource refund or a lower inclusion price can reduce the charge.
    let envelope = &receipt.response.envelope_xdr;
    let bid = transaction::total_fee(envelope);
    println!("Confirmed total fee bid {bid} stroops");
    println!(
        "Resource fee {} stroops",
        transaction::resource_fee(envelope)
    );
    println!(
        "Actual charge {} stroops",
        receipt.response.result_xdr.fee_charged
    );
    println!("Transfer {}", receipt.hash);
    assert_eq!(bid, 1_000_000);
    Ok(())
}
