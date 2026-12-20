use colibri_examples::{ExampleResult, funded_account, network};
use serde_json::json;
use stellar_colibri::{Client, DeployOptions, TransactionConfig, TransactionFee};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let deployer = funded_account(&client).await?;
    let config = TransactionConfig::signed_by(&deployer)
        .fee(TransactionFee::Base(100))
        .timeout(120);

    // Each contract carries a specification. It tells Colibri how to encode named arguments.
    let wasm = include_bytes!("contract/counter.wasm");
    let mut counter = client.wasm(wasm);
    counter.load_spec_from_wasm()?;

    // Uploading stores the executable. Deploying creates an instance with its own address and storage.
    println!("Uploading the counter Wasm and deploying a fresh instance…");
    counter.upload_wasm(config.clone()).await?;
    counter
        .deploy(config.clone(), DeployOptions::default())
        .await?;
    println!("Deployed counter {}", counter.id()?);

    // A read simulates the call. No signature or fee is required.
    let before = counter.read("count", &json!({})).await?;
    println!("Count before increment {before}");

    // Persisting the increment requires simulation, assembly, signing and ledger confirmation.
    let receipt = counter
        .invoke("increment", &json!({"by": 3}), config)
        .await?;
    println!("Increment transaction {}", receipt.hash);

    // A second read sees the value stored by the confirmed invocation.
    let after = counter.read("count", &json!({})).await?;
    println!("Count after increment {after}");
    assert_eq!(after, 3);
    Ok(())
}
