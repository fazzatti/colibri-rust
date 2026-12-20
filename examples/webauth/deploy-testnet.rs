//! Deploy a WebAuth verifier and the passkey account on the selected test network.
use colibri_examples::{ExampleResult, funded_account};
use colibri_examples_webauth::LocalAnchor;
use serde_json::json;
use stellar_colibri::{
    Client, ContractId, DeployOptions, NativeAccount, TransactionConfig, TransactionFee,
};

pub async fn deploy(
    client: &Client,
    public_key: &[u8],
) -> ExampleResult<(ContractId, LocalAnchor)> {
    // Use separate accounts for deploying code and signing server challenges.
    let admin = NativeAccount::from(funded_account(client).await?);
    let server = funded_account(client).await?;
    let config = TransactionConfig::from_account(&admin)?
        .fee(TransactionFee::Base(10_000_000))
        .timeout(30);

    // Load the embedded interface before deployment.
    println!("Deploying web_auth_verify…");
    let mut verifier = client.wasm(include_bytes!("contracts/artifacts/web_auth_contract.wasm"));
    verifier.load_spec_from_wasm()?;
    verifier.upload_wasm(config.clone()).await?;
    verifier.deploy(config.clone(), Default::default()).await?;

    // The account constructor binds the public key to this new account.
    println!("Deploying the passkey account…");
    let mut account = client.wasm(include_bytes!(
        "contracts/artifacts/passkey_account_contract.wasm"
    ));
    account.load_spec_from_wasm()?;
    account.upload_wasm(config.clone()).await?;
    let init = DeployOptions::default().constructor(json!({"public_key":public_key}));
    account.deploy(config, init).await?;

    // Only the loopback anchor uses plain HTTP. RPC calls use the selected network.
    let id = account.id()?.clone();
    let anchor =
        LocalAnchor::contract(client.clone(), server, verifier.id()?.clone(), id.clone()).await?;
    Ok((id, anchor))
}
