use colibri_examples::{ExampleResult, funded_account, network};
use serde_json::json;
use stellar_colibri::{
    Client, DeployOptions, TransactionConfig, contract::ErrorScope, error::codes::PLG_SIM_CEM_001,
};

#[tokio::main]
async fn main() -> ExampleResult {
    // The guest contract declares DemonstrationFailure with numeric value 1.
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

    // A contract ID scopes the matcher. A nested contract could assign a different meaning to 1.
    counter
        .load_contract_errors(ErrorScope::ThisContract)
        .await?;

    // Contract rejection surfaces during simulation. Do not convert unrelated RPC errors to success.
    let failed = match counter.invoke("reject", &json!({}), config).await {
        Err(error) if error.is(PLG_SIM_CEM_001) => error,
        Err(other) => return Err(other.into()),
        Ok(_) => return Err("The reject method unexpectedly succeeded".into()),
    };
    let details = failed.data().ok_or("Expected match details")?;
    let matched = &details["match"];
    println!(
        "Matched contract error {}",
        serde_json::to_string_pretty(matched)?
    );
    assert_eq!(matched["code"], 1);
    assert_eq!(matched["contractId"], counter.id()?.to_string());
    Ok(())
}
