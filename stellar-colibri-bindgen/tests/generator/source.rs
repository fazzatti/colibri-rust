use super::*;
use std::error::Error;

#[test]
fn distinct_public_codes_preserve_context() {
    let err = CBG_003
        .error("wasm")
        .with_cause(CBG_002.failure())
        .with_data(serde_json::json!({"source":"file"}));
    assert!(err.is(CBG_003));
    assert_eq!(err.data().unwrap()["source"], "file");
    assert!(
        err.source()
            .unwrap()
            .downcast_ref::<BindingError>()
            .unwrap()
            .is(CBG_002)
    );
    assert_eq!(
        BINDING_ERRORS.map(|c| c.failure().code.to_string()),
        ["CBG_001", "CBG_002", "CBG_003", "CBG_004", "CBG_005"]
    );
}

#[tokio::test]
async fn loads_an_immutable_abi_without_rpc() {
    let original = demo();
    let loaded = load_binding_source(BindingSource::Spec(original.clone()))
        .await
        .unwrap();
    assert_eq!(loaded.spec, original);
    assert_eq!(loaded.provenance.kind, SourceKind::Spec);
    assert!(loaded.provenance.snapshot.is_none());
}

#[tokio::test]
async fn local_wasm_hash_matches_stellar_cli_fixture() {
    let path = Path::new("../verification/fixtures/contracts/bindings_demo_contract.wasm");
    let loaded = load_binding_source(BindingSource::file(path).unwrap())
        .await
        .unwrap();
    assert_eq!(loaded.spec, demo());
    assert_eq!(
        loaded.provenance.wasm_hash.as_deref(),
        Some("13a4c2de0e52b07130a95f1562a9a67e9263b519de4c908cd6bcc738e23992a6")
    );
    assert_eq!(loaded.provenance.kind, SourceKind::Wasm);
}

#[tokio::test]
async fn malformed_local_source_wraps_core_error() {
    let err = load_binding_source(BindingSource::Wasm(vec![0, 9]))
        .await
        .unwrap_err();
    assert!(err.is(CBG_003));
    assert!(err.source().is_some());
}

#[test]
fn missing_local_wasm_is_a_source_error() {
    assert!(
        BindingSource::file(Path::new("missing-file.wasm"))
            .err()
            .unwrap()
            .is(CBG_003)
    );
}

#[tokio::test]
async fn loads_deployed_contract_and_keeps_ledger_provenance() {
    let rpc = Rpc::new([
        batch([instance(&id(), ContractExecutable::Wasm(wasm_hash()))]),
        batch([code(wasm_hash().0, DEMO)]),
    ]);
    let loaded = load_binding_source(BindingSource::Contract {
        client: rpc.client(),
        id: id(),
    })
    .await
    .unwrap();
    assert_eq!(loaded.spec, demo());
    assert_eq!(loaded.provenance.kind, SourceKind::Contract);
    assert_eq!(loaded.provenance.contract_id, Some(id()));
    assert_eq!(
        loaded.provenance.wasm_hash,
        Some(hex::encode(wasm_hash().0))
    );
    let snapshot = loaded.provenance.snapshot.unwrap();
    assert_eq!(snapshot.observed_at_ledger, 23);
    assert_eq!(
        snapshot.instance.unwrap().last_modified_ledger_seq,
        Some(11)
    );
    assert_eq!(rpc.called(), ["getLedgerEntries", "getLedgerEntries"]);
}

#[tokio::test]
async fn fetch_by_hash_without_contract_instance() {
    let rpc = Rpc::new([batch([code(wasm_hash().0, DEMO)])]);
    let loaded = load_binding_source(BindingSource::Hash {
        client: rpc.client(),
        hash: wasm_hash(),
    })
    .await
    .unwrap();
    assert_eq!(loaded.spec, demo());
    assert_eq!(loaded.provenance.kind, SourceKind::Hash);
    assert_eq!(loaded.provenance.contract_id, None);
    assert_eq!(loaded.provenance.snapshot.unwrap().wasm_hash, wasm_hash());
    assert_eq!(rpc.called(), ["getLedgerEntries"]);
}

#[tokio::test]
async fn network_cannot_substitute_different_wasm() {
    let rpc = Rpc::new([batch([code(wasm_hash().0, b"replaced")])]);
    let err = load_binding_source(BindingSource::Hash {
        client: rpc.client(),
        hash: wasm_hash(),
    })
    .await
    .unwrap_err();
    assert!(err.is(CBG_003));
    assert!(
        err.source()
            .unwrap()
            .downcast_ref::<BindingError>()
            .unwrap()
            .is(stellar_colibri::error::codes::CONTR_010)
    );
}
