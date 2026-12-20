use stellar_colibri::{Client, Contract, DeployOptions, Result, TransactionConfig};

/// Give each resource lesson a new instance of the counter in ../contract.
pub async fn counter(client: &Client, config: &TransactionConfig) -> Result<Contract> {
    let mut counter = client.wasm(include_bytes!("../contract/contract/counter.wasm"));
    counter.load_spec_from_wasm()?;
    println!("Uploading and deploying the counter…");
    counter.upload_wasm(config.clone()).await?;
    counter
        .deploy(config.clone(), DeployOptions::default())
        .await?;
    println!("Deployed counter {}", counter.id()?);
    Ok(counter)
}
