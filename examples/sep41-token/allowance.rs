use colibri_examples::{ExampleResult, funded_account, network};
use serde_json::json;
use stellar_colibri::{Client, DeployOptions, TransactionConfig};

#[tokio::main]
async fn main() -> ExampleResult {
    // Owner, approved spender and payment recipient play three different roles.
    let client = Client::new(network()?)?;
    let owner = funded_account(&client).await?;
    let spender = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;
    let owner_config = TransactionConfig::signed_by(&owner).timeout(120);
    let spender_config = TransactionConfig::signed_by(&spender).timeout(120);

    // The example token's constructor credits the owner with 100 tokens. Only use this guest for testing.
    let mut deployment = client.wasm(include_bytes!("contract/token.wasm"));
    deployment.load_spec_from_wasm()?;
    let options =
        DeployOptions::default().constructor(json!({"recipient": owner.public_key().to_string()}));
    println!("Uploading and deploying the example token…");
    deployment.upload_wasm(owner_config.clone()).await?;
    deployment.deploy(owner_config.clone(), options).await?;

    // Once deployed, the standard SEP-41 client can call the token by ID.
    let token = client.token(deployment.id()?.clone());
    println!("Token {} at {}", token.name().await?, token.id());
    println!("Decimals {}", token.decimals().await?);

    // Allow spending ten tokens for the next 100 ledgers. Approval transfers no funds by itself.
    let latest = client.rpc().latest_ledger().await?;
    let expires = latest
        .sequence
        .checked_add(100)
        .ok_or("Ledger number overflow")?;
    let unit = 10_000_000;
    token
        .approve(
            &owner.address(),
            &spender.address(),
            10 * unit,
            expires,
            owner_config,
        )
        .await?;
    let before = token
        .allowance(&owner.address(), &spender.address())
        .await?;
    println!("Allowance before spending {before}");

    // The spender signs this call using the allowance granted by the owner.
    token
        .transfer_from(
            &spender.address(),
            &owner.address(),
            &recipient.address(),
            3 * unit,
            spender_config,
        )
        .await?;

    // A successful transfer decreases the allowance and credits the recipient by the same amount.
    let after = token
        .allowance(&owner.address(), &spender.address())
        .await?;
    let received = token.balance(&recipient.address()).await?;
    println!("Allowance after spending {after}");
    println!("Recipient balance {received} smallest units");
    assert_eq!(after, 7 * unit);
    assert_eq!(received, 3 * unit);
    Ok(())
}
