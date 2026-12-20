use super::*;
fn reference() -> ContractExecutableExternalRef {
    keys::external_reference(&contract().to_string(), &[0, 255, 3]).unwrap()
}
fn tag() -> ScVal {
    ScVal::ExecutableTag(reference().tag)
}
fn owner_value(value: ScVal) -> Value {
    batch([contract_data(&contract(), tag(), value)])
}
fn indirect() -> Value {
    batch([instance(
        &contract(),
        ContractExecutable::ExternalRef(reference()),
    )])
}

#[test]
fn preserves_non_utf8_tag() {
    let r = reference();
    assert_eq!(r.executable_owner, ScAddress::Contract(contract()));
    assert_eq!(r.tag.0.as_slice(), [0, 255, 3]);
    let wire = wire::encode(&r).unwrap();
    assert_eq!(
        wire::decode::<ContractExecutableExternalRef>(&wire).unwrap(),
        r
    );
}

#[tokio::test]
async fn direct_wasm_from_contract() {
    let entries = read([
        batch([instance(
            &contract(),
            ContractExecutable::Wasm(Hash([2; 32])),
        )]),
        batch([code([2; 32], b"code")]),
    ]);
    let e = entries.contract_code_for(&contract()).await.unwrap();
    assert_eq!(e.code.as_slice(), b"code");
}

#[tokio::test]
async fn records_both_observations() {
    let mut data = owner_value(values::bytes([4; 32]).unwrap());
    data["latestLedger"] = 33.into();
    let rpc = Rpc::new([indirect(), data]);
    let e = rpc
        .client()
        .ledger_entries()
        .resolve_contract_executable(&contract())
        .await
        .unwrap();
    assert_eq!(e.contract_id, Some(contract()));
    assert_eq!(e.executable, ContractExecutable::ExternalRef(reference()));
    assert_eq!(e.resolved_wasm_hash, Some(Hash([4; 32])));
    assert_eq!(e.instance.unwrap().observed_at_ledger, 23);
    assert_eq!(e.reference.unwrap().observed_at_ledger, 33);
    assert_eq!(e.reference.unwrap().last_modified_ledger_seq, Some(11));
    assert_eq!(
        rpc.params(1)["keys"][0],
        encoded(keys::contract_data(
            &contract(),
            tag(),
            ContractDataDurability::Persistent
        ))
    );
}

#[tokio::test]
async fn resolve_standalone_reference() {
    let e = read([owner_value(values::bytes([7; 32]).unwrap())])
        .resolve_external_reference(reference())
        .await
        .unwrap();
    assert!(e.instance.is_none());
    assert!(e.contract_id.is_none());
    assert_eq!(e.resolved_wasm_hash, Some(Hash([7; 32])));
}

#[tokio::test]
async fn stellar_asset_has_no_wasm() {
    let e = read([batch([instance(
        &contract(),
        ContractExecutable::StellarAsset,
    )])])
    .contract_code_for(&contract())
    .await
    .unwrap_err();
    assert!(e.is(LDE_011));
}

#[tokio::test]
async fn owner_tag_to_code() {
    let entries = read([
        indirect(),
        owner_value(values::bytes([4; 32]).unwrap()),
        batch([code([4; 32], b"wasm")]),
    ]);
    assert_eq!(
        entries
            .contract_code_for(&contract())
            .await
            .unwrap()
            .code
            .as_slice(),
        b"wasm"
    );
}

#[tokio::test]
async fn non_contract_owner() {
    let bad = keys::external_reference(&id().to_string(), b"tag").unwrap();
    assert!(
        read([])
            .resolve_external_reference(bad)
            .await
            .unwrap_err()
            .is(LDE_016)
    );
}

#[test]
fn invalid_external_owner_format() {
    assert!(
        keys::external_reference("bad", b"tag")
            .unwrap_err()
            .is(LDE_015)
    );
}

#[tokio::test]
async fn missing_executable_reference() {
    assert!(
        read([indirect(), batch([])])
            .resolve_contract_executable(&contract())
            .await
            .unwrap_err()
            .is(LDE_017)
    );
}

#[tokio::test]
async fn invalid_reference_value() {
    assert!(
        read([owner_value(ScVal::Bool(true))])
            .resolve_external_reference(reference())
            .await
            .unwrap_err()
            .is(LDE_018)
    );
}

#[tokio::test]
async fn invalid_reference_size() {
    assert!(
        read([owner_value(values::bytes([0; 33]).unwrap())])
            .resolve_external_reference(reference())
            .await
            .unwrap_err()
            .is(LDE_018)
    );
}

#[tokio::test]
async fn invalid_reference_response() {
    assert!(
        read([json!({})])
            .resolve_external_reference(reference())
            .await
            .unwrap_err()
            .is(stellar_colibri::rpc::PROTOCOL)
    );
}

#[tokio::test]
async fn malformed_instance() {
    let entries = read([batch([contract_data(
        &contract(),
        ScVal::LedgerKeyContractInstance,
        ScVal::Void,
    )])]);
    assert!(
        entries
            .contract_instance(&contract())
            .await
            .unwrap_err()
            .is(LDE_010)
    );
}

#[tokio::test]
async fn missing_instance() {
    assert!(
        read([batch([])])
            .contract_code_for(&contract())
            .await
            .unwrap_err()
            .is(LDE_009)
    );
}
