mod deploy;
use colibri_examples::{ExampleResult, funded_account, network};
use serde_json::json;
use stellar_colibri::{
    Client, TransactionConfig, TransactionFee, TransactionResources,
    resources::ResourceChange::Override, transaction,
};

#[tokio::main]
async fn main() -> ExampleResult {
    // An inclusion bid sets only the portion of the fee that competes for a ledger slot.
    let client = Client::new(network()?)?;
    let deployer = funded_account(&client).await?;
    let config = TransactionConfig::signed_by(&deployer)
        .fee(TransactionFee::Inclusion(100))
        .timeout(120);
    let counter = deploy::counter(&client, &config).await?;

    // Override fixes absolute values. Colibri refuses a limit below the simulated requirement.
    let limits = TransactionResources {
        instructions: Override(12_000_000),
        resource_fee: Override(100_000),
        ..Default::default()
    };
    println!("Submitting the increment with fixed limits…");
    let receipt = counter
        .invoke("increment", &json!({"by": 1}), config.resources(limits))
        .await?;

    // The total bid combines the inclusion bid with the custom resource fee.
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

    // Verify the write in a separate simulation.
    let count = counter.read_as::<u32>("count", vec![]).await?;
    println!("Counter after confirmation {count}");
    assert_eq!(count, 1);
    Ok(())
}
