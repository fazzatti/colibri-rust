//! Real Stellar Core and RPC integration. Start with the testkit's test-network example.
use stellar_colibri::{
    Client, LocalSigner, TransactionConfig, TransactionFee, error::codes::*, ledger::keys,
    transaction as tx, xdr::*,
};
use stellar_colibri_testkit::{NetworkDetails, NetworkEnv};
type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;
fn client() -> Client {
    let data = std::env::var("COLIBRI_QUICKSTART_NETWORK")
        .expect("Use the test-network example to supply a standalone network");
    let details: NetworkDetails = serde_json::from_str(&data).unwrap();
    assert_eq!(
        details.network_passphrase,
        NetworkEnv::Local.passphrase(),
        "integration tests require standalone mode"
    );
    Client::new(details).unwrap()
}
async fn funded(c: &Client) -> stellar_colibri::Result<LocalSigner> {
    let signer = LocalSigner::generate_random();
    c.fund(&signer.public_key()).await?;
    Ok(signer)
}
fn op(body: OperationBody) -> Operation {
    Operation {
        body,
        source_account: None,
    }
}
fn data(name: &str) -> Operation {
    op(OperationBody::ManageData(ManageDataOp {
        data_name: String64(name.try_into().unwrap()),
        data_value: Some(DataValue(b"confirmed".as_slice().try_into().unwrap())),
    }))
}
mod classic;
mod ledger;
const HARNESS: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/types_harness.wasm");
const ERRORS: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/errors_contract.wasm");
const TOKEN: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/fungible_token_contract.wasm");

async fn deploy(
    c: &Client,
    signer: &LocalSigner,
    bytes: &[u8],
    options: stellar_colibri::DeployOptions,
) -> stellar_colibri::Result<stellar_colibri::Contract> {
    let config = TransactionConfig::signed_by(signer).timeout(120);
    let mut contract = c.wasm(bytes);
    contract.load_spec_from_wasm()?;
    contract.upload_wasm(config.clone()).await?;
    contract.deploy(config, options).await?;
    Ok(contract)
}
mod contract;
mod diagnostics;
mod signers;
mod snapshot;
use stellar_colibri::StellarAssetContract;
async fn native(c: &Client) -> stellar_colibri::Result<StellarAssetContract> {
    static XLM: tokio::sync::OnceCell<()> = tokio::sync::OnceCell::const_new();
    let token = StellarAssetContract::native_xlm(c.clone())?;
    XLM.get_or_try_init(|| async {
        let signer = funded(c).await?;
        token.deploy(TransactionConfig::signed_by(&signer)).await
    })
    .await?;
    Ok(token)
}
mod delegated;
mod pipeline;
use stellar_colibri::{Amount, Signers, StellarAsset, asset::issued_asset};
fn signed(signer: &LocalSigner) -> TransactionConfig {
    TransactionConfig::signed_by(signer).timeout(120)
}
fn jointly(payer: &LocalSigner, signer: &LocalSigner) -> TransactionConfig {
    signed(payer).with_signers(Signers::from(payer.clone()).with_keypair(signer.clone()))
}
fn issued(c: &Client, issuer: &LocalSigner) -> StellarAsset {
    c.asset(issued_asset("CLB", issuer.public_key()).unwrap())
}
async fn set_flags(c: &Client, signer: &LocalSigner, flags: u32) -> TestResult {
    let options = SetOptionsOp {
        set_flags: Some(flags),
        ..Default::default()
    };
    c.classic(signed(signer).operation(op(OperationBody::SetOptions(options))))
        .await?;
    Ok(())
}
type SetupResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;
mod assets;
mod auth_flow;
mod channels;
mod confirmed;
mod market;
mod recorder;
mod sac;
mod sep29;
mod sep41;
mod sponsorship;
mod streaming;
#[rustfmt::skip]#[path="../../../verification/generated/demo/mod.rs"]pub mod counter_client;
#[rustfmt::skip]#[path="../../../verification/generated/types/mod.rs"]pub mod types_client;
#[rustfmt::skip]#[path="../../../verification/generated/errors/mod.rs"]pub mod errors_client;
#[rustfmt::skip]#[path="../../../verification/generated/protocol28/mod.rs"]pub mod protocol_client;
#[rustfmt::skip]#[path="../../../verification/generated/token/mod.rs"]pub mod token_client;
mod bindings;
