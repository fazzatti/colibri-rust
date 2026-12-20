use colibri_examples::ExampleResult;
use serde_json::json;
use stellar_colibri::{Client, Contract, DeployOptions, TransactionConfig, xdr::ScAddress};

pub const ACCOUNT: &[u8] =
    include_bytes!("contracts/artifacts/delegated_asset_account_contract.wasm");

pub async fn require_delegation(client: &Client) -> ExampleResult {
    let protocol = client.rpc().network().await?.protocol_version;
    println!("Stellar protocol {protocol}");
    if protocol < 27 {
        return Err("Delegated authorization requires protocol 27 or later".into());
    }
    Ok(())
}

/// Extract the ABI directly from the exact Wasm being uploaded.
pub async fn upload(
    client: &Client,
    wasm: &[u8],
    payer: &TransactionConfig,
) -> ExampleResult<Contract> {
    let mut template = client.wasm(wasm);
    template.load_spec_from_wasm()?;
    println!("Uploading the account executable…");
    template.upload_wasm(payer.clone()).await?;
    Ok(template)
}

/// Take a fresh copy of the uploaded template. Each instance stores its own policy.
pub async fn instance(
    template: &Contract,
    addresses: &[ScAddress],
    payer: &TransactionConfig,
) -> ExampleResult<Contract> {
    let delegates = addresses
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    let options = DeployOptions::default().constructor(json!({"nested_delegates": delegates}));
    let mut contract = template.clone();
    contract.deploy(payer.clone(), options).await?;
    println!("Account {} delegates to {delegates:?}", contract.id()?);
    Ok(contract)
}
