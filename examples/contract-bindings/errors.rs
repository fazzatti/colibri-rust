use colibri_examples::{ExampleResult, funded_account, network};
use example_counter::{
    Counter,
    colibri::{
        Client, DeployOptions, TransactionConfig, contract::ErrorScope,
        error::codes::PLG_SIM_CEM_001,
    },
    constants,
};

#[tokio::main]
async fn main() -> ExampleResult {
    // Start with the generated map and customize the user-facing text without changing error identities.
    let mut errors = constants::error_map()?;
    let invalid = errors.get_mut(&1).ok_or("Missing error number 1")?;
    invalid.message = "Choose a positive increment".into();
    invalid.details =
        Some("This counter accepts increments from 1 up to its remaining capacity.".into());

    // Scope the matcher to this particular deployed ID.
    let client = Client::new(network()?)?;
    let deployer = funded_account(&client).await?;
    let config = TransactionConfig::signed_by(&deployer).timeout(120);
    let mut counter = Counter::from_wasm(client, include_bytes!("contract/counter.wasm"))?;
    println!("Uploading and deploying the counter…");
    counter.upload_wasm(config.clone()).await?;
    counter
        .deploy(config.clone(), DeployOptions::default())
        .await?;
    let counter = counter.with_error_map(ErrorScope::ThisContract, errors)?;

    // Zero is a valid u32, but the guest rejects it. Only handle this specific mapped error.
    let rejection = match counter.increment(0).invoke(config).await {
        Err(error) if error.is(PLG_SIM_CEM_001) => error,
        Err(other) => return Err(other.into()),
        Ok(_) => return Err("increment(0) unexpectedly succeeded".into()),
    };
    let context = rejection.data().ok_or("Expected contract error context")?;
    let matched = &context["match"];
    println!(
        "Matched contract error {}",
        serde_json::to_string_pretty(matched)?
    );
    assert_eq!(matched["code"], 1);
    assert_eq!(matched["message"], "Choose a positive increment");

    // A failed simulation leaves the stored count untouched.
    let count = counter.get_count().read().await?;
    println!("Count after rejection {count}");
    assert_eq!(count, 0);
    Ok(())
}
