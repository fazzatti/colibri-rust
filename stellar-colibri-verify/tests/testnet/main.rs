//! Explicit public Testnet conformance. Never selected by the standalone test harness.
#[path = "../deployment/mod.rs"]
mod deployment;
use deployment::*;
use stellar_colibri::{Client, NetworkConfig};
use stellar_colibri_verify::*;

#[ignore = "publishes ephemeral fixtures to public Stellar Testnet and runs two Docker builds"]
#[tokio::test]
async fn testnet_ephemeral_fixture_contract_id_and_hash_rebuilds() -> TestResult {
    assert_eq!(
        std::env::var("COLIBRI_PUBLIC_TESTNET").as_deref(),
        Ok("deploy"),
        "Set COLIBRI_PUBLIC_TESTNET=deploy to opt into public Testnet transactions"
    );
    let source = source()?;
    let c = Client::new(NetworkConfig::testnet())?;
    let signer = fund(&c).await?;
    let contract = deploy(&c, &signer, V1).await?;
    assert_eq!(hex::encode(contract.wasm_hash()?.0), V1_HASH);
    let target = VerificationTarget::contract(contract.id()?.clone());
    let input = ContractBuildVerificationInput::strict(target).with_source(source.clone());
    let by_contract = verifier(c.network().clone().into())?.verify(input).await?;
    assert_eq!(by_contract.status(), VerificationStatus::Verified);
    assert_eq!(
        by_contract.evidence().network.as_ref().unwrap().input,
        NetworkInput::NetworkConfig
    );
    assert_eq!(
        by_contract
            .evidence()
            .target
            .as_ref()
            .unwrap()
            .wasm_hash
            .as_deref(),
        Some(V1_HASH)
    );
    assert!(
        by_contract
            .evidence()
            .execution
            .as_ref()
            .unwrap()
            .network_enabled
    );

    let target = VerificationTarget::hash(contract.wasm_hash()?.clone());
    let input = ContractBuildVerificationInput::strict(target).with_source(source);
    let by_hash = verifier(rpc_url(&c))?.verify(input).await?;
    assert_eq!(by_hash.status(), VerificationStatus::Verified);
    assert_eq!(
        by_hash.evidence().network.as_ref().unwrap().input,
        NetworkInput::RpcUrl
    );
    assert_eq!(
        by_hash.evidence().target.as_ref().unwrap().kind,
        TargetKind::WasmHash
    );
    assert_eq!(
        by_hash.evidence().artifact.as_ref().unwrap().sha256,
        V1_HASH
    );
    Ok(())
}
