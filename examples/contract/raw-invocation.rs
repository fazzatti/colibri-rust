use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{Client, DeployOptions, ScVal, SorobanValue, TransactionConfig};

#[tokio::main]
async fn main() -> ExampleResult {
    // Each run deploys independent storage, even if the bytecode is already on the network.
    let client = Client::new(network()?)?;
    let deployer = funded_account(&client).await?;
    let config = TransactionConfig::signed_by(&deployer).timeout(120);
    let mut counter = client.wasm(include_bytes!("contract/counter.wasm"));
    counter.load_spec_from_wasm()?;
    println!("Uploading and deploying the counter…");
    counter.upload_wasm(config.clone()).await?;
    counter
        .deploy(config.clone(), DeployOptions::default())
        .await?;
    println!("Deployed counter {}", counter.id()?);

    // Use a new client with only the deployed ID. Raw calls supply exact XDR types in argument order.
    let raw = client.contract(counter.id()?.clone());
    let receipt = raw
        .invoke_raw("increment", vec![ScVal::U32(2)], config)
        .await?;
    println!("Increment transaction {}", receipt.hash);

    // A raw read preserves the return type. Decode it into the expected Rust width.
    let value = raw.read_raw("count", vec![]).await?;
    let count = u32::from_scval(&value)?;
    println!("Decoded raw count {count}");
    assert_eq!(count, 2);
    Ok(())
}
