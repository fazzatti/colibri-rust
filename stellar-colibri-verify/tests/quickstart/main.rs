#[path = "../deployment/mod.rs"]
mod deployment;
use deployment::*;
use serde_json::json;
use stellar_colibri::{Client, Contract, ContractSource, asset::issued_asset, hash, ledger::keys};
use stellar_colibri_testkit::{NetworkDetails, NetworkEnv};
use stellar_colibri_verify::*;
const V2: &[u8] = include_bytes!("../../../verification/fixtures/build/upgradeable-v2.wasm");
const V2_HASH: &str = "bb32277027fa9a4370b907cd33fbd6aea48ed8864e6e87ca3643c8f5e4c1c136";
const MANAGER: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/executable_ref_manager_contract.wasm");
fn client() -> TestResult<Client> {
    let details: NetworkDetails =
        serde_json::from_str(&std::env::var("COLIBRI_QUICKSTART_NETWORK")?)?;
    assert_eq!(details.network_passphrase, NetworkEnv::Local.passphrase());
    Ok(Client::new(details)?)
}
#[ignore = "requires a standalone network, pinned build fixtures and Docker"]
#[tokio::test]
async fn direct_hash_and_instance_match_the_first_reproducible_build() -> TestResult {
    let source = source()?;
    let c = client()?;
    let account = fund(&c).await?;
    let first = deploy(&c, &account, V1).await?;
    assert_eq!(hex::encode(first.wasm_hash()?.0), V1_HASH);
    let direct = DefaultVerificationTargetResolver::default()
        .resolve(&VerificationTarget::wasm(V1))
        .await?;
    assert_eq!(direct.evidence().kind, TargetKind::Wasm);
    assert_eq!(direct.evidence().wasm_hash.as_deref(), Some(V1_HASH));
    let resolver = DefaultVerificationTargetResolver::new(Some(normalize_verification_network(
        c.network().clone(),
    )?));
    let by_hash = resolver
        .resolve(&VerificationTarget::hash(first.wasm_hash()?.clone()))
        .await?;
    assert_eq!(by_hash.evidence().kind, TargetKind::WasmHash);
    assert!(by_hash.evidence().last_modified_ledger_seq.is_some());
    assert_eq!(by_hash.wasm(), Some(V1));
    let granular =
        DefaultVerificationTargetResolver::new(Some(normalize_verification_network(rpc_url(&c))?));
    let target = VerificationTarget::contract(first.id()?.clone());
    let by_id = granular.resolve(&target).await?;
    assert_eq!(by_id.evidence().wasm_hash.as_deref(), Some(V1_HASH));
    assert_eq!(by_id.wasm(), Some(V1));
    let input = ContractBuildVerificationInput::strict(target).with_source(source);
    let result = verifier(c.network().clone().into())?.verify(input).await?;
    assert_eq!(result.status(), VerificationStatus::Verified);
    assert_eq!(
        result
            .evidence()
            .target
            .as_ref()
            .unwrap()
            .wasm_hash
            .as_deref(),
        Some(V1_HASH)
    );
    assert_eq!(
        result.evidence().network.as_ref().unwrap().input,
        NetworkInput::NetworkConfig
    );
    assert!(
        result
            .evidence()
            .execution
            .as_ref()
            .unwrap()
            .network_enabled
    );
    Ok(())
}
#[ignore = "requires a standalone network, pinned build fixtures and Docker"]
#[tokio::test]
async fn standalone_rebuild_of_ephemeral_wasm_by_hash_with_granular_rpc() -> TestResult {
    let source = source()?;
    let c = client()?;
    let signer = fund(&c).await?;
    let contract = deploy(&c, &signer, V1).await?;
    let target = VerificationTarget::hash(contract.wasm_hash()?.clone());
    let input = ContractBuildVerificationInput::strict(target).with_source(source);
    let result = verifier(rpc_url(&c))?.verify(input).await?;
    assert_eq!(result.status(), VerificationStatus::Verified);
    assert_eq!(
        result.evidence().network.as_ref().unwrap().input,
        NetworkInput::RpcUrl
    );
    assert_eq!(
        result.evidence().target.as_ref().unwrap().kind,
        TargetKind::WasmHash
    );
    assert_eq!(result.evidence().artifact.as_ref().unwrap().sha256, V1_HASH);
    Ok(())
}
#[ignore = "requires a standalone network, pinned build fixtures and Docker"]
#[tokio::test]
async fn upgraded_instance_rebuilds_v2_while_the_old_hash_still_resolves() -> TestResult {
    let source = source()?;
    let c = client()?;
    let signer = fund(&c).await?;
    let first = deploy(&c, &signer, V1).await?;
    let mut second = c.wasm(V2);
    second.upload_wasm(signed(&signer)).await?;
    assert_eq!(hex::encode(second.wasm_hash()?.0), V2_HASH);
    let mut deployed = c.contract(first.id()?.clone());
    deployed.load_spec_from_network().await?;
    assert_eq!(deployed.read("version", &json!({})).await?, json!(1));
    deployed
        .invoke(
            "upgrade",
            &json!({"new_wasm_hash":hash(V2)}),
            signed(&signer),
        )
        .await?;
    assert_eq!(deployed.read("version", &json!({})).await?, json!(2));
    let target = VerificationTarget::contract(first.id()?.clone());
    let input = ContractBuildVerificationInput::strict(target).with_source(source);
    let result = verifier(rpc_url(&c))?.verify(input).await?;
    assert_eq!(result.status(), VerificationStatus::Verified);
    assert_eq!(
        result
            .evidence()
            .target
            .as_ref()
            .unwrap()
            .wasm_hash
            .as_deref(),
        Some(V2_HASH)
    );
    let resolver = DefaultVerificationTargetResolver::new(Some(normalize_verification_network(
        c.network().clone(),
    )?));
    let old = resolver
        .resolve(&VerificationTarget::hash(first.wasm_hash()?.clone()))
        .await?;
    assert_eq!(old.evidence().wasm_hash.as_deref(), Some(V1_HASH));
    assert_eq!(old.wasm(), Some(V1));
    Ok(())
}
#[ignore = "requires a standalone network, pinned build fixtures and Docker"]
#[tokio::test]
async fn external_reference_and_instance_follow_a_tag_upgrade() -> TestResult {
    let c = client()?;
    let signer = fund(&c).await?;
    c.wasm(V1).upload_wasm(signed(&signer)).await?;
    c.wasm(V2).upload_wasm(signed(&signer)).await?;
    let owner = deploy(&c, &signer, MANAGER).await?;
    owner
        .invoke(
            "set",
            &json!({"tag":"stable","wasm_hash":hash(V1)}),
            signed(&signer),
        )
        .await?;
    let reference = keys::external_reference(&owner.id()?.to_string(), b"stable")?;
    let mut contract = Contract::new(c.clone(), ContractSource::ExternalRef(reference.clone()));
    contract.load_spec_from_network().await?;
    contract.deploy(signed(&signer), Default::default()).await?;
    assert_eq!(contract.read("version", &json!({})).await?, json!(1));
    let resolver = DefaultVerificationTargetResolver::new(Some(normalize_verification_network(
        c.network().clone(),
    )?));
    let by_contract = resolver
        .resolve(&VerificationTarget::contract(contract.id()?.clone()))
        .await?;
    assert_eq!(by_contract.evidence().wasm_hash.as_deref(), Some(V1_HASH));
    assert_eq!(by_contract.wasm(), Some(V1));
    let link = by_contract.evidence().external_reference.as_ref().unwrap();
    assert_eq!(link.executable_owner, owner.id()?.to_string());
    assert_eq!(link.tag.value, "c3RhYmxl");
    assert_eq!(link.tag.encoding, "base64");
    assert!(link.instance.is_some());
    assert!(link.reference.observed_at_ledger > 0);
    owner
        .invoke(
            "set",
            &json!({"tag":"stable","wasm_hash":hash(V2)}),
            signed(&signer),
        )
        .await?;
    contract.load_spec_from_network().await?;
    assert_eq!(contract.read("version", &json!({})).await?, json!(2));
    let by_ref = resolver
        .resolve(&VerificationTarget::external(reference))
        .await?;
    assert_eq!(by_ref.evidence().kind, TargetKind::ExternalRef);
    assert_eq!(by_ref.evidence().wasm_hash.as_deref(), Some(V2_HASH));
    assert_eq!(by_ref.wasm(), Some(V2));
    let link = by_ref.evidence().external_reference.as_ref().unwrap();
    assert!(link.instance.is_none());
    assert!(link.reference.observed_at_ledger > 0);
    Ok(())
}
#[ignore = "requires a standalone network, pinned build fixtures and Docker"]
#[tokio::test]
async fn skips_sac_without_extracting_or_starting_a_build() -> TestResult {
    let c = client()?;
    let signer = fund(&c).await?;
    let asset = c
        .asset(issued_asset("BLDVERIFY", signer.public_key())?)
        .to_contract()?;
    asset.deploy(signed(&signer)).await?;
    let target = VerificationTarget::contract(asset.id().clone());
    let input = ContractBuildVerificationInput::strict(target);
    let verifier = verifier(c.network().clone().into())?;
    let result =
        tokio::time::timeout(std::time::Duration::from_secs(30), verifier.verify(input)).await??;
    assert!(matches!(
        result,
        ContractBuildVerificationResult::NotApplicable {
            reason: NotApplicableReason::StellarAssetContract,
            ..
        }
    ));
    assert!(result.evidence().execution.is_none());
    Ok(())
}
