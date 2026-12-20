use super::*;
use serde_json::json;
use stellar_colibri::{
    Contract, ContractSource, DeployOptions, Spec, calculate_contract_id, hash, values,
};
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn upload_wasm() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let mut contract = c.wasm(HARNESS);
    let upload = contract
        .upload_wasm(TransactionConfig::signed_by(&user))
        .await
        .inspect_err(report)?;
    assert_eq!(contract.wasm_hash()?, &Hash(hash(HARNESS)));
    assert_eq!(upload.wasm_hash()?, hex::encode(hash(HARNESS)));
    Ok(())
}
fn report(e: &stellar_colibri::ColibriError) {
    use std::error::Error;
    let mut current = e.source();
    while let Some(err) = current {
        eprintln!("  source {err:?}");
        current = err.source()
    }
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn deploy_from_hash() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let config = TransactionConfig::signed_by(&user);
    let mut upload = c.wasm(HARNESS);
    upload
        .upload_wasm(config.clone())
        .await
        .inspect_err(report)?;
    let mut instance = Contract::new(
        c.clone(),
        ContractSource::WasmHash(upload.wasm_hash()?.clone()),
    );
    let result = instance
        .deploy(config, DeployOptions::default())
        .await
        .inspect_err(report)?;
    assert_eq!(instance.id()?, &result.contract_id()?);
    let entry = instance.instance().await?;
    assert_eq!(
        entry.instance()?.executable,
        ContractExecutable::Wasm(upload.wasm_hash()?.clone())
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn constructor_arguments() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let owner = user.public_key().to_string();
    let options = DeployOptions::default().constructor(json!({"recipient":owner,"owner":owner}));
    let contract = deploy(&c, &user, TOKEN, options)
        .await
        .inspect_err(report)?;
    assert!(contract.id().is_ok());
    assert!(contract.instance().await?.instance().is_ok());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn read_typed_contract() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let instance = deploy(&c, &user, HARNESS, DeployOptions::default())
        .await
        .inspect_err(report)?;
    let bound = c
        .contract(instance.id()?.clone())
        .with_spec(Spec::from_wasm(HARNESS)?);
    assert_eq!(
        bound
            .read("bool", &json!({"v":true}))
            .await
            .inspect_err(report)?,
        json!(true)
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn invoke_typed_contract() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let contract = deploy(&c, &user, HARNESS, DeployOptions::default())
        .await
        .inspect_err(report)?;
    let submission = contract
        .invoke(
            "string",
            &json!({"v":"test"}),
            TransactionConfig::signed_by(&user),
        )
        .await
        .inspect_err(report)?;
    assert_eq!(submission.return_value, Some(values::string("test")?));
    let result = contract.decode_invocation_result("string", submission)?;
    assert_eq!(result.value, Some(json!("test")));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn invoke_without_arguments() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let contract = deploy(&c, &user, HARNESS, DeployOptions::default())
        .await
        .inspect_err(report)?;
    let result = contract
        .invoke("void", &json!({}), TransactionConfig::signed_by(&user))
        .await?;
    assert_eq!(result.return_value, Some(ScVal::Void));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn load_by_hash() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    c.wasm(HARNESS)
        .upload_wasm(TransactionConfig::signed_by(&user))
        .await
        .inspect_err(report)?;
    let mut instance = Contract::new(c, ContractSource::WasmHash(Hash(hash(HARNESS))));
    assert_eq!(
        instance.load_spec_from_network().await?,
        &Spec::from_wasm(HARNESS)?
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn refresh_from_id() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let deployed = deploy(&c, &user, HARNESS, DeployOptions::default())
        .await
        .inspect_err(report)?;
    let mut fresh = c.contract(deployed.id()?.clone());
    assert!(fresh.spec().is_err());
    assert!(fresh.wasm_hash().is_err());
    fresh.load_spec_from_network().await?;
    assert_eq!(fresh.wasm_hash()?, deployed.wasm_hash()?);
    assert_eq!(fresh.wasm()?, HARNESS);
    assert_eq!(fresh.read("u32", &json!({"v":30})).await?, json!(30));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn rejected_upload() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let err = c
        .wasm(b"invalid wasm")
        .upload_wasm(TransactionConfig::signed_by(&user))
        .await
        .unwrap_err();
    assert!(err.is(CONTR_004));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn unknown_hash() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let mut contract = Contract::new(c, ContractSource::WasmHash(Hash([15; 32])));
    let err = contract
        .deploy(TransactionConfig::signed_by(&user), Default::default())
        .await
        .unwrap_err();
    assert!(err.is(CONTR_008));
    assert!(contract.id().is_err());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn salt_a() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let contract = deploy(&c, &user, HARNESS, DeployOptions::default().salt([0; 32])).await?;
    assert_eq!(
        contract.id()?,
        &calculate_contract_id(c.passphrase(), &user.address(), [0; 32])?
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn salt_b() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let contract = deploy(&c, &user, HARNESS, DeployOptions::default().salt([1; 32])).await?;
    assert_eq!(
        contract.id()?,
        &calculate_contract_id(c.passphrase(), &user.address(), [1; 32])?
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn salt_c() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let contract = deploy(&c, &user, HARNESS, DeployOptions::default().salt([255; 32])).await?;
    assert_eq!(
        contract.id()?,
        &calculate_contract_id(c.passphrase(), &user.address(), [255; 32])?
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn explicit_salts_change_id() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let mut contract = deploy(&c, &user, HARNESS, DeployOptions::default().salt([0; 32])).await?;
    let first = contract.id()?.clone();
    contract
        .deploy(
            TransactionConfig::signed_by(&user),
            DeployOptions::default().salt([1; 32]),
        )
        .await?;
    assert_ne!(contract.id()?, &first);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn random_salt() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let mut contract = deploy(&c, &user, HARNESS, Default::default()).await?;
    let first = contract.id()?.clone();
    contract
        .deploy(TransactionConfig::signed_by(&user), Default::default())
        .await?;
    assert_ne!(contract.id()?, &first);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn random_and_predefined_salt() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let contract = deploy(&c, &user, HARNESS, Default::default()).await?;
    assert_ne!(
        contract.id()?,
        &calculate_contract_id(c.passphrase(), &user.address(), [0; 32])?
    );
    Ok(())
}
