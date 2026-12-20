use super::*;
fn by_hash() -> Contract {
    Contract::new(client(), ContractSource::WasmHash(asset_hash()))
}
fn creation(op: &Operation) -> &CreateContractArgsV2 {
    let HostFunction::CreateContractV2(create) = host(op) else {
        panic!()
    };
    create
}

#[test]
fn upload_operation_keeps_bytes() {
    let op = upload_operation(HARNESS).unwrap();
    assert_eq!(
        host(&op),
        &HostFunction::UploadContractWasm(HARNESS.try_into().unwrap())
    );
    assert!(op.source_account.is_none());
}

#[tokio::test]
async fn missing_wasm() {
    let mut c = by_hash();
    assert!(c.upload_wasm(config()).await.unwrap_err().is(CONTR_005));
}

#[tokio::test]
async fn upload_rejected() {
    let mut c = Rpc::new([json!({"error":"trap"})]).client().wasm(HARNESS);
    assert!(c.upload_wasm(config()).await.unwrap_err().is(CONTR_004));
    assert!(c.wasm_hash().is_err());
}

#[tokio::test]
async fn wrong_wasm_hash() {
    let mut c = invoke_rpc(ScVal::Bool(false)).client().wasm(HARNESS);
    assert!(c.upload_wasm(config()).await.unwrap_err().is(CONTR_004));
    assert!(c.wasm_hash().is_err());
}

#[tokio::test]
async fn successful_upload() {
    let rpc = invoke_rpc(values::bytes(hash(HARNESS)).unwrap());
    let mut c = rpc.client().wasm(HARNESS);
    let result = c.upload_wasm(config()).await.unwrap();
    assert_eq!(c.wasm_hash().unwrap(), &asset_hash());
    assert_eq!(result.wasm_hash().unwrap(), hex::encode(hash(HARNESS)));
}

#[test]
fn muxed_deployer() {
    let source = MuxedAccount::MuxedEd25519(MuxedAccountMed25519 {
        id: 55,
        ed25519: Uint256([3; 32]),
    });
    assert_eq!(
        deployment_source(&source),
        ScAddress::MuxedAccount(MuxedEd25519Account {
            id: 55,
            ed25519: Uint256([3; 32])
        })
    );
}

#[test]
fn named_constructor_matches_xdr() {
    let c = by_hash().with_spec(Spec::from_wasm(TOKEN).unwrap());
    let named = c
        .deploy_operation(
            &config().source,
            DeployOptions::default()
                .constructor(constructor())
                .salt([5; 32]),
        )
        .unwrap();
    let address = ScVal::Address(signer().address());
    let raw = c
        .deploy_operation(
            &config().source,
            DeployOptions::default()
                .raw_constructor(vec![address.clone(), address])
                .salt([5; 32]),
        )
        .unwrap();
    assert_eq!(named, raw);
    assert_eq!(
        creation(&named).executable,
        ContractExecutable::Wasm(asset_hash())
    );
    assert_eq!(
        creation(&named).contract_id_preimage,
        ContractIdPreimage::Address(ContractIdPreimageFromAddress {
            address: signer().address(),
            salt: Uint256([5; 32])
        })
    );
}

#[test]
fn named_constructor_missing_abi() {
    assert!(
        by_hash()
            .deploy_operation(
                &config().source,
                DeployOptions::default().constructor(constructor())
            )
            .unwrap_err()
            .is(CONTR_005)
    );
}

#[test]
fn missing_constructor_argument() {
    let c = by_hash().with_spec(Spec::from_wasm(TOKEN).unwrap());
    assert!(
        c.deploy_operation(
            &config().source,
            DeployOptions::default().constructor(json!({}))
        )
        .is_err()
    );
}

#[test]
fn no_constructor_uses_empty_argument_list() {
    let op = by_hash()
        .deploy_operation(&config().source, Default::default())
        .unwrap();
    assert!(creation(&op).constructor_args.is_empty());
}

#[test]
fn invalid_executable_owner() {
    let mut r = reference();
    r.executable_owner = signer().address();
    let c = Contract::new(client(), ContractSource::ExternalRef(r));
    assert!(
        c.deploy_operation(&config().source, Default::default())
            .unwrap_err()
            .is(LDE_016)
    );
}

#[tokio::test]
async fn deploy_reference_via_invoke() {
    let rpc = invoke_rpc(ScVal::Address(ScAddress::Contract(id())));
    let mut c = Contract::new(rpc.client(), ContractSource::ExternalRef(reference()));
    let response = c.deploy(config(), Default::default()).await.unwrap();
    assert_eq!(response.contract_id().unwrap(), id());
    assert_eq!(c.id().unwrap(), &id());
    let tx = envelope(&rpc, 0);
    let op = &tx::operations(&tx)[0];
    assert_eq!(
        creation(op).executable,
        ContractExecutable::ExternalRef(reference())
    );
}

#[tokio::test]
async fn deploy_before_upload() {
    let mut c = client().wasm(HARNESS);
    assert!(
        c.deploy(config(), Default::default())
            .await
            .unwrap_err()
            .is(CONTR_008)
    );
}

#[tokio::test]
async fn rejected_deployment() {
    let mut c = Contract::new(
        Rpc::new([json!({"error":"trap"})]).client(),
        ContractSource::WasmHash(asset_hash()),
    );
    assert!(
        c.deploy(config(), Default::default())
            .await
            .unwrap_err()
            .is(CONTR_008)
    );
    assert!(c.id().is_err());
}

#[tokio::test]
async fn missing_contract_id_in_return() {
    let mut c = Contract::new(
        invoke_rpc(ScVal::Void).client(),
        ContractSource::WasmHash(asset_hash()),
    );
    assert!(
        c.deploy(config(), Default::default())
            .await
            .unwrap_err()
            .is(CONTR_008)
    );
    assert!(c.id().is_err());
}
