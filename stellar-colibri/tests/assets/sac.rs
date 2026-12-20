use super::*;
use stellar_colibri::rpc;
fn instance(storage: Option<ScMap>) -> ScContractInstance {
    ScContractInstance {
        executable: ContractExecutable::StellarAsset,
        storage,
    }
}
fn pair(key: ScVal, val: ScVal) -> ScMapEntry {
    ScMapEntry { key, val }
}
fn map(entries: Vec<ScMapEntry>) -> ScMap {
    ScMap(entries.try_into().unwrap())
}
fn metadata(name: ScVal) -> ScVal {
    values::record([("name", name)]).unwrap()
}
fn recorded(id: &ContractId, storage: ScMap) -> Value {
    instance_response(id, instance(Some(storage)))
}
fn instance_response(id: &ContractId, entry: ScContractInstance) -> Value {
    batch([support::contract_data(
        id,
        ScVal::LedgerKeyContractInstance,
        ScVal::ContractInstance(entry),
    )])
}
fn contract_response(id: &ContractId, canonical: &str) -> Value {
    recorded(
        id,
        map(vec![pair(strval("METADATA"), metadata(strval(canonical)))]),
    )
}
fn deployed(id: &ContractId) -> Value {
    let event = DiagnosticEvent {
        event: ContractEvent {
            type_: ContractEventType::Diagnostic,
            body: ContractEventBody::V0(ContractEventV0 {
                topics: Default::default(),
                data: values::vector(vec![
                    strval("contract already exists"),
                    values::bytes(id.0.0).unwrap(),
                ])
                .unwrap(),
            }),
            ..Default::default()
        },
        ..Default::default()
    };
    json!({"error":"already deployed","events":[wire::base64(&event).unwrap()]})
}

#[tokio::test]
async fn issued_id_independent_of_admin() {
    let id = sac().id().clone();
    let storage = map(vec![
        pair(ScVal::I32(5), other_val()),
        pair(
            values::symbol("METADATA").unwrap(),
            metadata(strval(&canonical(&usd()))),
        ),
    ]);
    let rpc = Rpc::new([recorded(&id, storage)]);
    let t = StellarAssetContract::from_contract_id(rpc.client(), &id)
        .await
        .unwrap();
    assert_eq!(t.code(), "USD");
    assert_eq!(t.issuer(), Some(&issuer().public_key()));
    assert_eq!(t.asset(), &usd());
    assert_eq!(t.id(), &id);
    assert!(!t.is_native_xlm());
    assert_eq!(rpc.called(), ["getLedgerEntries"]);
}

#[tokio::test]
async fn long_credit_id() {
    let asset = issued_asset("LONGASSET123", other()).unwrap();
    let id = client()
        .asset(asset.clone())
        .to_contract()
        .unwrap()
        .id()
        .clone();
    let rpc = Rpc::new([contract_response(&id, &canonical(&asset))]);
    let token = StellarAssetContract::from_contract_id(rpc.client(), &id)
        .await
        .unwrap();
    assert_eq!(token.asset(), &asset);
    assert_eq!(token.id(), &id);
    assert_eq!(token.issuer(), Some(&other()));
    assert_eq!(token.code(), "LONGASSET123");
    assert!(!token.is_native_xlm());
    assert_eq!(rpc.called(), ["getLedgerEntries"]);
}

#[tokio::test]
async fn native_string_storage() {
    let id = native().to_contract().unwrap().id().clone();
    let rpc = Rpc::new([contract_response(&id, "native")]);
    let t = StellarAssetContract::from_contract_id(rpc.client(), &id)
        .await
        .unwrap();
    assert!(t.is_native_xlm());
    assert_eq!(t.code(), "XLM");
    assert_eq!(t.issuer(), None);
}

#[tokio::test]
async fn native_mixed_keys() {
    let id = native().to_contract().unwrap().id().clone();
    let storage = map(vec![
        pair(strval("ADMIN"), other_val()),
        pair(
            values::symbol("METADATA").unwrap(),
            metadata(strval("native")),
        ),
    ]);
    let rpc = Rpc::new([recorded(&id, storage)]);
    let t = StellarAssetContract::from_contract_id(rpc.client(), &id)
        .await
        .unwrap();
    assert!(t.is_native_xlm());
}

#[tokio::test]
async fn retained_client_and_options() {
    let id = sac().id().clone();
    let rpc = Rpc::new([
        contract_response(&id, &canonical(&usd())),
        sim(ScVal::U32(7)),
        sim(ScVal::U32(8)),
    ]);
    let t = StellarAssetContract::from_contract_id(rpc.client(), &id)
        .await
        .unwrap()
        .with_cache(MemoizePolicy::disabled());
    assert_eq!(t.decimals().await.unwrap(), 7);
    assert_eq!(t.decimals().await.unwrap(), 8);
    assert_eq!(
        rpc.called(),
        [
            "getLedgerEntries",
            "simulateTransaction",
            "simulateTransaction"
        ]
    );
}

#[test]
fn reject_wasm() {
    let mut entry = instance(Some(map(vec![pair(
        strval("METADATA"),
        metadata(strval("native")),
    )])));
    entry.executable = ContractExecutable::Wasm(Hash([9; 32]));
    assert!(asset_from_instance(&entry).unwrap_err().is(SAC_005));
}

#[test]
fn reject_external_reference() {
    let entry = ScContractInstance {
        executable: ContractExecutable::ExternalRef(
            keys::external_reference(&id().to_string(), b"tag").unwrap(),
        ),
        storage: None,
    };
    assert!(asset_from_instance(&entry).unwrap_err().is(SAC_005));
}

#[test]
fn missing_storage() {
    assert!(
        asset_from_instance(&instance(None))
            .unwrap_err()
            .is(SAC_006)
    )
}

#[test]
fn missing_metadata() {
    assert!(
        asset_from_instance(&instance(Some(ScMap::default())))
            .unwrap_err()
            .is(SAC_006)
    )
}

#[test]
fn malformed_metadata() {
    let m = map(vec![pair(strval("METADATA"), ScVal::Void)]);
    assert!(
        asset_from_instance(&instance(Some(m)))
            .unwrap_err()
            .is(SAC_006)
    )
}

#[test]
fn missing_name() {
    let m = map(vec![pair(
        strval("METADATA"),
        ScVal::Map(Some(ScMap::default())),
    )]);
    assert!(
        asset_from_instance(&instance(Some(m)))
            .unwrap_err()
            .is(SAC_006)
    )
}

#[test]
fn non_string_name() {
    let m = map(vec![pair(strval("METADATA"), metadata(ScVal::U32(12)))]);
    assert!(
        asset_from_instance(&instance(Some(m)))
            .unwrap_err()
            .is(SAC_006)
    )
}

#[test]
fn invalid_canonical() {
    let m = map(vec![pair(
        strval("METADATA"),
        metadata(strval("USD:GARBAGE")),
    )]);
    assert!(
        asset_from_instance(&instance(Some(m)))
            .unwrap_err()
            .is(SAC_006)
    )
}

#[tokio::test]
async fn invalid_storage_no_partial_client() {
    let rpc = Rpc::new([contract_response(&id(), "wrong")]);
    assert!(
        StellarAssetContract::from_contract_id(rpc.client(), &id())
            .await
            .err()
            .unwrap()
            .is(SAC_006)
    )
}

#[tokio::test]
async fn different_asset() {
    let rpc = Rpc::new([contract_response(&id(), "native")]);
    assert!(
        StellarAssetContract::from_contract_id(rpc.client(), &id())
            .await
            .err()
            .unwrap()
            .is(SAC_003)
    )
}

#[tokio::test]
async fn different_network() {
    let id = StellarAssetContract::native_xlm(Client::new(NetworkConfig::mainnet()).unwrap())
        .unwrap()
        .id()
        .clone();
    let rpc = Rpc::new([contract_response(&id, "native")]);
    assert!(
        StellarAssetContract::from_contract_id(rpc.client(), &id)
            .await
            .err()
            .unwrap()
            .is(SAC_003)
    )
}

#[tokio::test]
async fn missing_instance() {
    assert!(
        StellarAssetContract::from_contract_id(Rpc::new([batch([])]).client(), &id())
            .await
            .err()
            .unwrap()
            .is(LDE_009)
    )
}

#[tokio::test]
async fn failed_rpc() {
    let rpc = Rpc::default();
    rpc.push(Err(rpc::SERVER.failure()));
    assert!(
        StellarAssetContract::from_contract_id(rpc.client(), &id())
            .await
            .err()
            .unwrap()
            .is(rpc::SERVER)
    )
}

#[tokio::test]
async fn instance_and_key() {
    let id = sac().id().clone();
    let rpc = Rpc::new([contract_response(&id, &canonical(&usd()))]);
    let t = rpc.client().asset(usd()).to_contract().unwrap();
    assert_eq!(
        t.instance().await.unwrap().key,
        LedgerKey::ContractData(t.footprint())
    );
}

#[test]
fn missing_code() {
    let err = StellarAssetContract::new(client(), "", "native")
        .err()
        .unwrap();
    assert!(err.is(SAC_001));
    assert_eq!(err.message, "Missing required argument: code");
    assert!(err.details.as_deref().unwrap().contains("'code'"));
    assert_eq!(err.data().unwrap(), &json!({"argName":"code"}));
}

#[tokio::test]
async fn non_simulation_error() {
    let rpc = Rpc::new([json!({})]);
    let e = rpc
        .client()
        .asset(usd())
        .to_contract()
        .unwrap()
        .deploy(cfg())
        .await
        .unwrap_err();
    assert!(e.is(SAC_002));
}

#[tokio::test]
async fn mismatch_after_deploy() {
    let rpc = invoke(ScVal::Address(ScAddress::Contract(id())));
    let e = rpc
        .client()
        .asset(usd())
        .to_contract()
        .unwrap()
        .deploy(cfg())
        .await
        .unwrap_err();
    assert!(e.is(SAC_002));
    let mismatch = std::error::Error::source(&e)
        .unwrap()
        .downcast_ref::<stellar_colibri::ColibriError>()
        .unwrap();
    assert!(mismatch.is(SAC_003));
    assert_eq!(mismatch.message, "Unmatched contract ID");
    let expected = sac().id().to_string();
    let found = id().to_string();
    assert_eq!(
        mismatch.data().unwrap(),
        &json!({"expected":expected,"found":found})
    );
    let details = mismatch.details.as_ref().unwrap();
    assert!(details.contains(&expected));
    assert!(details.contains(&found));
}

#[tokio::test]
async fn missing_balance_read() {
    let rpc = Rpc::new([no_return()]);
    let e = rpc
        .client()
        .native_xlm()
        .to_contract()
        .unwrap()
        .balance(&user().address())
        .await
        .unwrap_err();
    assert!(e.is(SAC_004));
    assert_eq!(e.message, "Missing return value");
    assert!(e.details.as_ref().unwrap().contains("'balance'"));
    assert_eq!(e.data().unwrap(), &json!({"functionName":"balance"}));
}

#[test]
fn native_identity() {
    let t = StellarAssetContract::native_xlm(client()).unwrap();
    assert_eq!(t.asset(), &Asset::Native);
    assert_eq!(t.code(), "XLM");
    assert!(t.is_native_xlm())
}

#[test]
fn runtime_options() {
    let mut token = StellarAssetContract::native_xlm(client())
        .unwrap()
        .with_cache(MemoizePolicy::disabled());
    assert_eq!(token.invoke_pipe().id(), "InvokeContractPipeline");
    assert_eq!(token.read_pipe().id(), "ReadFromContractPipeline");
}

#[test]
fn issued_identity() {
    let t = StellarAssetContract::new(client(), "USD", &issuer().public_key().to_string()).unwrap();
    assert_eq!(t.id(), sac().id());
    assert_eq!(t.issuer(), Some(&issuer().public_key()));
    assert!(!t.is_native_xlm());
}

#[test]
fn from_xdr() {
    assert_eq!(
        StellarAssetContract::from_asset(client(), usd())
            .unwrap()
            .asset(),
        &usd()
    )
}

#[test]
fn normalized_native() {
    assert_eq!(
        StellarAssetContract::new(client(), "x", "native")
            .unwrap()
            .code(),
        "XLM"
    )
}

#[test]
fn missing_issuer() {
    assert!(
        StellarAssetContract::new(client(), "USD", "")
            .err()
            .unwrap()
            .is(SAC_001)
    )
}

#[test]
fn malformed_issuer() {
    assert!(
        StellarAssetContract::new(client(), "USD", "bad")
            .err()
            .unwrap()
            .is(STAS_001)
    )
}

#[test]
fn invalid_code() {
    assert!(
        StellarAssetContract::new(client(), "!USD", &other().to_string())
            .err()
            .unwrap()
            .is(STAS_001)
    )
}

#[tokio::test]
async fn deploy_operation_and_id() {
    let rpc = invoke(ScVal::Address(ScAddress::Contract(sac().id().clone())));
    rpc.client()
        .asset(usd())
        .to_contract()
        .unwrap()
        .deploy(cfg())
        .await
        .unwrap();
    assert_eq!(operation(&rpc, 0), create_stellar_asset_contract(usd()));
}

#[tokio::test]
async fn existing_sac_has_same_id() {
    let rpc = Rpc::new([deployed(sac().id())]);
    rpc.client()
        .asset(usd())
        .to_contract()
        .unwrap()
        .deploy(cfg())
        .await
        .unwrap();
    assert_eq!(rpc.called(), ["simulateTransaction"]);
}

#[tokio::test]
async fn existing_sac_wrong_id() {
    let rpc = Rpc::new([deployed(&id())]);
    assert!(
        rpc.client()
            .asset(usd())
            .to_contract()
            .unwrap()
            .deploy(cfg())
            .await
            .unwrap_err()
            .is(SAC_002)
    );
}

#[tokio::test]
async fn other_simulation_failure() {
    let rpc = Rpc::new([json!({"error":"trap"})]);
    assert!(
        rpc.client()
            .asset(usd())
            .to_contract()
            .unwrap()
            .deploy(cfg())
            .await
            .unwrap_err()
            .is(SAC_002)
    )
}

#[tokio::test]
async fn trust_address() {
    let rpc = invoke(ScVal::Void);
    let t = rpc.client().asset(usd()).to_contract().unwrap();
    t.trust(&user().address(), cfg()).await.unwrap();
    assert_eq!(called(&rpc, 0).function_name, "trust".try_into().unwrap());
    assert_eq!(called(&rpc, 0).args.as_slice(), &[user_val()]);
}

#[tokio::test]
async fn mint_arguments() {
    let rpc = invoke(ScVal::Void);
    let t = rpc.client().asset(usd()).to_contract().unwrap();
    t.mint(&user().address(), 10, cfg()).await.unwrap();
    assert_eq!(
        called(&rpc, 0).args.as_slice(),
        &[user_val(), 10i128.into()]
    );
}

#[tokio::test]
async fn clawback_arguments() {
    let rpc = invoke(ScVal::Void);
    let t = rpc.client().asset(usd()).to_contract().unwrap();
    t.clawback(&user().address(), 2, cfg()).await.unwrap();
    assert_eq!(
        called(&rpc, 0).function_name,
        "clawback".try_into().unwrap()
    );
}

#[tokio::test]
async fn auth_arguments() {
    let rpc = invoke(ScVal::Void);
    let t = rpc.client().asset(usd()).to_contract().unwrap();
    t.set_authorized(&user().address(), false, cfg())
        .await
        .unwrap();
    assert_eq!(
        called(&rpc, 0).args.as_slice(),
        &[user_val(), ScVal::Bool(false)]
    );
}

#[tokio::test]
async fn admin_arguments() {
    let rpc = invoke(ScVal::Void);
    let t = rpc.client().asset(usd()).to_contract().unwrap();
    t.set_admin(&user().address(), cfg()).await.unwrap();
    assert_eq!(called(&rpc, 0).args.as_slice(), &[user_val()]);
}

#[tokio::test]
async fn admin_read() {
    let rpc = Rpc::new([sim(user_val())]);
    let t = rpc.client().asset(usd()).to_contract().unwrap();
    assert_eq!(t.admin().await.unwrap(), user().address());
}

#[tokio::test]
async fn invalid_admin() {
    assert!(sac().set_admin(&muxed(), cfg()).await.is_err())
}

#[tokio::test]
async fn auth_read() {
    let rpc = Rpc::new([sim(ScVal::Bool(false))]);
    let t = rpc.client().asset(usd()).to_contract().unwrap();
    assert!(!t.authorized(&user().address()).await.unwrap());
}

#[tokio::test]
async fn invalid_auth() {
    assert!(sac().authorized(&muxed()).await.is_err())
}

#[tokio::test]
async fn failed_deployment_keeps_the_issuer_and_original_error() {
    let rpc = Rpc::default();
    rpc.push(Err(rpc::SERVER.error("unavailable")));
    let failed = rpc
        .client()
        .asset(usd())
        .to_contract()
        .unwrap()
        .deploy(cfg())
        .await
        .unwrap_err();
    assert!(failed.is(SAC_002));
    assert_eq!(failed.message, "Failed to deploy Stellar Asset Contract");
    assert_eq!(
        failed.data().unwrap(),
        &json!({"asset":{"code":"USD","issuer":issuer().public_key().to_string()}})
    );
    assert!(
        std::error::Error::source(&failed)
            .unwrap()
            .downcast_ref::<stellar_colibri::ColibriError>()
            .is_some()
    );
}

#[test]
fn native_xdr_produces_network_bound_id() {
    let t = StellarAssetContract::from_asset(client(), Asset::Native).unwrap();
    assert_eq!(t.id(), native().to_contract().unwrap().id());
    assert!(t.is_native_xlm());
    assert_eq!(t.issuer(), None);
}

#[test]
fn complete_issued_identity_without_rpc() {
    let rpc = Rpc::default();
    let t =
        StellarAssetContract::new(rpc.client(), "USD", &issuer().public_key().to_string()).unwrap();
    assert_eq!(t.code(), "USD");
    assert_eq!(t.issuer(), Some(&issuer().public_key()));
    assert_eq!(t.id(), sac().id());
    assert!(rpc.called().is_empty());
}

#[tokio::test]
async fn rejected_contract_retains_observed_executable_and_id() {
    let rpc = Rpc::new([batch([support::contract_data(
        &id(),
        ScVal::LedgerKeyContractInstance,
        ScVal::ContractInstance(ScContractInstance {
            executable: ContractExecutable::Wasm(Hash([1; 32])),
            storage: None,
        }),
    )])]);
    let err = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(err.is(SAC_005));
    assert_eq!(
        err.data().unwrap(),
        &json!({"executable":"wasm","contractId":id().to_string()})
    );
}

#[tokio::test]
async fn rejected_metadata_keeps_the_bad_name() {
    let rpc = Rpc::new([contract_response(&id(), "USD")]);
    let err = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(err.is(SAC_006));
    assert_eq!(
        err.data().unwrap(),
        &json!({"canonical":"USD","contractId":id().to_string()})
    );
}
#[tokio::test]
async fn issued_xlm_is_distinct_from_native_even_when_the_admin_differs() {
    let asset = issued_asset("XLM", issuer().public_key()).unwrap();
    let expected = client().asset(asset).to_contract().unwrap().id().clone();
    let admin_key = values::vector(vec![values::symbol("Admin").unwrap()]).unwrap();
    let storage = map(vec![
        pair(
            strval("METADATA"),
            metadata(strval(&format!("XLM:{}", issuer().public_key()))),
        ),
        pair(admin_key, other_val()),
    ]);
    let rpc = Rpc::new([recorded(&expected, storage)]);
    let token = StellarAssetContract::from_contract_id(rpc.client(), &expected)
        .await
        .unwrap();
    assert_eq!(token.id(), &expected);
    assert_eq!(token.code(), "XLM");
    assert_eq!(token.issuer(), Some(&issuer().public_key()));
    assert!(!token.is_native_xlm());
    assert_ne!(token.id(), native().to_contract().unwrap().id());
    assert_eq!(rpc.called(), ["getLedgerEntries"]);
}

#[tokio::test]
async fn external_executable_cannot_claim_credit_metadata() {
    let expected = sac().id().clone();
    let record = ScContractInstance {
        executable: ContractExecutable::ExternalRef(
            keys::external_reference(&id().to_string(), b"tag").unwrap(),
        ),
        storage: Some(map(vec![pair(
            strval("METADATA"),
            metadata(strval(&canonical(&usd()))),
        )])),
    };
    let rpc = Rpc::new([instance_response(&expected, record)]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &expected)
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_005));
    assert_eq!(
        error.data().unwrap(),
        &json!({"executable":"externalRef","contractId":expected.to_string()})
    );
}

#[tokio::test]
async fn reject_absent_instance_storage() {
    let rpc = Rpc::new([instance_response(&id(), instance(None))]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_006));
    assert_eq!(error.data().unwrap()["contractId"], id().to_string());
    assert_eq!(rpc.called(), ["getLedgerEntries"]);
}

#[tokio::test]
async fn reject_empty_instance_storage() {
    let rpc = Rpc::new([recorded(&id(), map(vec![]))]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_006));
    assert_eq!(error.data().unwrap()["contractId"], id().to_string());
    assert_eq!(rpc.called(), ["getLedgerEntries"]);
}

#[tokio::test]
async fn reject_null_asset_metadata() {
    let storage = map(vec![pair(strval("METADATA"), ScVal::Void)]);
    let rpc = Rpc::new([recorded(&id(), storage)]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_006));
    assert_eq!(error.data().unwrap()["contractId"], id().to_string());
}

#[tokio::test]
async fn reject_array_asset_metadata() {
    let array = values::vector(vec![strval("native")]).unwrap();
    let rpc = Rpc::new([recorded(&id(), map(vec![pair(strval("METADATA"), array)]))]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_006));
    assert_eq!(error.data().unwrap()["contractId"], id().to_string());
}

#[tokio::test]
async fn reject_metadata_without_a_name() {
    let data = values::record([("symbol", strval("USDC"))]).unwrap();
    let rpc = Rpc::new([recorded(&id(), map(vec![pair(strval("METADATA"), data)]))]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_006));
    assert_eq!(error.data().unwrap()["contractId"], id().to_string());
}

#[tokio::test]
async fn reject_numeric_asset_name_and_preserve_the_input() {
    let storage = map(vec![pair(strval("METADATA"), metadata(ScVal::U32(7)))]);
    let rpc = Rpc::new([recorded(&id(), storage)]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_006));
    assert_eq!(
        error.data().unwrap(),
        &json!({"contractId":id().to_string(),"canonical":7})
    );
}

#[tokio::test]
async fn reject_invalid_issuer_in_metadata() {
    let rpc = Rpc::new([contract_response(&id(), "USDC:GARBAGE")]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_006));
    assert_eq!(
        error.data().unwrap(),
        &json!({"contractId":id().to_string(),"canonical":"USDC:GARBAGE"})
    );
}

#[tokio::test]
async fn reject_invalid_code_in_metadata() {
    let name = format!("TOO_LONG_ASSET:{}", issuer().public_key());
    let rpc = Rpc::new([contract_response(&id(), &name)]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_006));
    assert_eq!(
        error.data().unwrap(),
        &json!({"contractId":id().to_string(),"canonical":name})
    );
}

#[tokio::test]
async fn reject_display_name_in_metadata() {
    let rpc = Rpc::new([contract_response(&id(), "USD Coin")]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_006));
    assert_eq!(
        error.data().unwrap(),
        &json!({"contractId":id().to_string(),"canonical":"USD Coin"})
    );
}

#[tokio::test]
async fn reject_non_record_metadata() {
    let data = ScVal::Map(Some(map(vec![pair(ScVal::U32(1), strval("native"))])));
    let storage = map(vec![pair(values::symbol("METADATA").unwrap(), data)]);
    let rpc = Rpc::new([recorded(&id(), storage)]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &id())
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_006));
    assert_eq!(error.data().unwrap()["contractId"], id().to_string());
}

#[tokio::test]
async fn a_matching_name_does_not_override_non_record_keys() {
    let expected = native().to_contract().unwrap().id().clone();
    let data = ScVal::Map(Some(map(vec![
        pair(ScVal::U32(1), ScVal::Void),
        pair(strval("name"), strval("native")),
    ])));
    let storage = map(vec![pair(values::symbol("METADATA").unwrap(), data)]);
    let rpc = Rpc::new([recorded(&expected, storage)]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &expected)
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_006));
    assert!(error.data().unwrap()["canonical"].is_null());
}

#[tokio::test]
async fn resolve_text_projected_from_a_symbol() {
    let expected = native().to_contract().unwrap().id().clone();
    let storage = map(vec![pair(
        strval("METADATA"),
        metadata(values::symbol("native").unwrap()),
    )]);
    let rpc = Rpc::new([recorded(&expected, storage)]);
    let token = StellarAssetContract::from_contract_id(rpc.client(), &expected)
        .await
        .unwrap();
    assert!(token.is_native_xlm());
}

#[tokio::test]
async fn reject_different_credit_code_with_requested_id_as_expected() {
    let expected = sac().id().clone();
    let wrong = issued_asset("WRONG", issuer().public_key()).unwrap();
    let found = client()
        .asset(wrong.clone())
        .to_contract()
        .unwrap()
        .id()
        .clone();
    let rpc = Rpc::new([contract_response(&expected, &canonical(&wrong))]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &expected)
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_003));
    assert_eq!(
        error.data().unwrap(),
        &json!({"expected":expected.to_string(),"found":found.to_string()})
    );
}

#[tokio::test]
async fn reject_a_different_issuer_for_the_correct_code() {
    let expected = sac().id().clone();
    let asset = issued_asset("USD", other()).unwrap();
    let found = client()
        .asset(asset.clone())
        .to_contract()
        .unwrap()
        .id()
        .clone();
    let rpc = Rpc::new([contract_response(&expected, &canonical(&asset))]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &expected)
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_003));
    assert_eq!(
        error.data().unwrap(),
        &json!({"expected":expected.to_string(),"found":found.to_string()})
    );
}

#[tokio::test]
async fn reject_native_claim_on_issued_contract() {
    let expected = sac().id().clone();
    let found = native().to_contract().unwrap().id().clone();
    let rpc = Rpc::new([contract_response(&expected, "native")]);
    let error = StellarAssetContract::from_contract_id(rpc.client(), &expected)
        .await
        .err()
        .unwrap();
    assert!(error.is(SAC_003));
    assert_eq!(
        error.data().unwrap(),
        &json!({"expected":expected.to_string(),"found":found.to_string()})
    );
}

#[tokio::test]
async fn executable_tag_projects_to_storage_key_text() {
    use stellar_colibri::SorobanValue;
    let expected = native().to_contract().unwrap().id().clone();
    let key = values::ExecutableTag::new("METADATA").to_scval().unwrap();
    let storage = map(vec![pair(key, metadata(strval("native")))]);
    let rpc = Rpc::new([recorded(&expected, storage)]);
    let token = StellarAssetContract::from_contract_id(rpc.client(), &expected)
        .await
        .unwrap();
    assert_eq!(token.id(), &expected);
    assert!(token.is_native_xlm());
    assert_eq!(rpc.called(), ["getLedgerEntries"]);
}
