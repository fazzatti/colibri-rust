mod deploy;
use colibri_examples::{ExampleResult, funded_account, network};
use serde_json::json;
use stellar_colibri::{
    Client, TransactionConfig, TransactionFee, TransactionResources,
    resources::{Adjustment, ResourceChange::Pad},
    transaction,
};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let deployer = funded_account(&client).await?;
    let config = TransactionConfig::signed_by(&deployer)
        .fee(TransactionFee::Base(100))
        .timeout(120);
    let counter = deploy::counter(&client, &config).await?;

    // Add headroom relative to simulation. A fixed number of bytes and a percentage use distinct units.
    let padding = TransactionResources {
        instructions: Pad(Adjustment::Percent(10.0)),
        write_bytes: Pad(Adjustment::Amount(10)),
        resource_fee: Pad(Adjustment::Amount(5_000)),
        ..Default::default()
    };
    println!("Submitting the increment with padded resources…");
    let receipt = counter
        .invoke("increment", &json!({"by": 1}), config.resources(padding))
        .await?;

    // The fee bid includes the cushion. Actual execution can refund unused resources.
    let envelope = &receipt.response.envelope_xdr;
    println!("Increment transaction {}", receipt.hash);
    println!(
        "Confirmed total fee bid {} stroops",
        transaction::total_fee(envelope)
    );
    println!(
        "Actual charge {} stroops",
        receipt.response.result_xdr.fee_charged
    );

    // The increment is visible only after the network accepts and closes the transaction.
    let count = counter.read_as::<u32>("count", vec![]).await?;
    println!("Counter after confirmation {count}");
    assert_eq!(count, 1);
    Ok(())
}
