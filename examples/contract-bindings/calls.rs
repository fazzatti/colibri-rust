use colibri_examples::{ExampleResult, funded_account, network};
use example_counter::{
    Counter,
    colibri::{Client, DeployOptions, TransactionConfig, values::AbiResult},
    methods,
};
use serde_json::json;

#[tokio::main]
async fn main() -> ExampleResult {
    // The generated package knows the counter's ABI. Supply its Wasm to deploy a new instance.
    let client = Client::new(network()?)?;
    let deployer = funded_account(&client).await?;
    let config = TransactionConfig::signed_by(&deployer).timeout(120);
    let mut counter = Counter::from_wasm(client, include_bytes!("contract/counter.wasm"))?;
    println!("Uploading and deploying the generated client's contract…");
    counter.upload_wasm(config.clone()).await?;
    counter
        .deploy(config.clone(), DeployOptions::default())
        .await?;
    println!("Counter contract {}", counter.id()?);

    // A simulated increment returns the predicted result without changing contract storage.
    let initial = counter.get_count().read().await?;
    let preview = counter.increment(3).read().await?;
    let unchanged = counter.get_count().read().await?;
    println!("Initial {initial}, preview {preview:?}, stored after preview {unchanged}");
    assert_eq!(preview, AbiResult::Ok(3));
    assert_eq!(unchanged, initial);

    // Invoke persists the change. The receipt keeps the transaction identity alongside the decoded guest result.
    let invocation = counter.increment(3).invoke(config).await?;
    let receipt = &invocation.submission;
    println!(
        "Confirmed transaction {} in ledger {}",
        receipt.hash, receipt.ledger
    );
    let Some(AbiResult::Ok(count)) = invocation.value else {
        return Err(format!(
            "No decoded success for confirmed transaction {}",
            receipt.hash
        )
        .into());
    };
    println!("Confirmed count {count}");

    // The low-level read API remains available through the generated client.
    let stored = counter.read(methods::GET_COUNT, &json!({})).await?;
    let summary = counter.summary().read().await?;
    println!("Stored count {stored} with summary {summary:?}");

    // The generated record works as both an input and an output.
    let echoed = counter.echo_summary(summary.clone()).read().await?;
    println!("Echoed summary {echoed:?}");
    assert_eq!(initial, 0);
    assert_eq!(stored, 3);
    assert_eq!(echoed, summary);
    Ok(())
}
