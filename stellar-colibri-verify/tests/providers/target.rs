use super::*;
use stellar_colibri::{
    NetworkConfig,
    ledger::keys,
    values,
    xdr::{
        ContractExecutable as Executable, ContractExecutableExternalRef, ContractId, Hash, ScVal,
    },
};
use support::{Rpc, batch, code, contract_data, instance};
fn network(rpc: &Rpc) -> NormalizedVerificationNetwork {
    normalize_verification_network(VerificationNetwork::Rpc {
        rpc: rpc.rpc(),
        network_passphrase: "Sandbox".into(),
    })
    .unwrap()
}
fn resolver(rpc: &Rpc) -> DefaultVerificationTargetResolver {
    DefaultVerificationTargetResolver::new(Some(network(rpc))).with_clock(Arc::new(|| "now".into()))
}
fn contract() -> ContractId {
    ContractId(Hash([1; 32]))
}
fn owner() -> ContractId {
    ContractId(Hash([2; 32]))
}
fn hash() -> Hash {
    Hash(stellar_colibri::hash(WASM))
}
fn reference() -> ContractExecutableExternalRef {
    keys::external_reference(&owner().to_string(), &[0, 255, 3]).unwrap()
}
fn external() -> Value {
    batch([instance(&contract(), Executable::ExternalRef(reference()))])
}
fn reference_value() -> Value {
    let mut value = batch([contract_data(
        &owner(),
        ScVal::ExecutableTag(reference().tag),
        values::bytes(hash().0).unwrap(),
    )]);
    value["latestLedger"] = json!(31);
    value["entries"][0]["lastModifiedLedgerSeq"] = json!(28);
    value
}
fn wasm_entry() -> Value {
    batch([code(hash().0, WASM)])
}
const WASM: &[u8] = b"test bytes";

#[test]
fn normalizes_config() {
    let config = NetworkConfig::testnet();
    let resolved = normalize_verification_network(config.clone()).unwrap();
    assert_eq!(resolved.evidence.input, NetworkInput::NetworkConfig);
    assert_eq!(resolved.evidence.network_passphrase, config.passphrase());
    assert_eq!(
        resolved.evidence.rpc_url,
        config.rpc_url().and_then(redact_url_credentials)
    );
    assert!(!resolved.evidence.allow_http);
}

#[test]
fn normalizes_injected_ledger() {
    let resolved = network(&Rpc::new([]));
    assert_eq!(resolved.evidence.input, NetworkInput::Rpc);
    assert!(resolved.evidence.rpc_url.is_none());
    assert_eq!(resolved.evidence.network_passphrase, "Sandbox");
}

#[test]
fn normalizes_url_and_explicit_http_permission() {
    let resolved = normalize_verification_network(VerificationNetwork::RpcUrl {
        rpc_url: "http://localhost:8000/soroban/rpc?token=sensitive".into(),
        network_passphrase: "local".into(),
        allow_http: true,
    })
    .unwrap();
    assert_eq!(resolved.evidence.input, NetworkInput::RpcUrl);
    assert!(resolved.evidence.allow_http);
    assert!(!resolved.evidence.rpc_url.unwrap().contains("sensitive"));
}

#[test]
fn rejects_missing_network_passphrase() {
    let err = normalize_verification_network(VerificationNetwork::Rpc {
        rpc: Rpc::new([]).rpc(),
        network_passphrase: "".into(),
    })
    .err()
    .unwrap();
    assert!(err.is(BLDV_000));
}

#[test]
fn rejects_forbidden_insecure_endpoint() {
    let err = normalize_verification_network(VerificationNetwork::RpcUrl {
        rpc_url: "http://localhost:8000".into(),
        network_passphrase: "local".into(),
        allow_http: false,
    })
    .err()
    .unwrap();
    assert!(err.is(BLDV_042));
}

#[test]
fn rejects_config_without_rpc() {
    let err = normalize_verification_network(NetworkConfig::custom("no service"))
        .err()
        .unwrap();
    assert!(err.is(BLDV_042));
}

#[tokio::test]
async fn copies_caller_bytes_and_attaches_label() {
    let mut input = VerificationTarget::Wasm {
        wasm: WASM.into(),
        label: Some("disk".into()),
    };
    let resolved = DefaultVerificationTargetResolver::default()
        .resolve(&input)
        .await
        .unwrap();
    if let VerificationTarget::Wasm { wasm, .. } = &mut input {
        wasm.clear();
    }
    assert_eq!(resolved.wasm(), Some(WASM));
    assert_eq!(resolved.evidence().kind, TargetKind::Wasm);
    assert_eq!(resolved.evidence().label.as_deref(), Some("disk"));
    assert_eq!(resolved.evidence().wasm_hash, Some(sha256_hex(WASM)));
    assert!(resolved.evidence().observed_at.ends_with('Z'));
}

#[tokio::test]
async fn stellar_resolver_only_accepts_network_targets() {
    let err = StellarVerificationTargetResolver::new(None)
        .resolve(&VerificationTarget::wasm(WASM))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_052));
}

#[tokio::test]
async fn requires_network_for_ledger_reads() {
    let err = DefaultVerificationTargetResolver::default()
        .resolve(&VerificationTarget::contract(contract()))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_001));
}

#[tokio::test]
async fn wasm_hash_reads_exact_code_and_observation() {
    let rpc = Rpc::new([wasm_entry()]);
    let resolved = resolver(&rpc)
        .resolve(&VerificationTarget::hash(hash()))
        .await
        .unwrap();
    assert_eq!(resolved.wasm(), Some(WASM));
    let ev = resolved.evidence();
    assert_eq!(ev.observed_at, "now");
    assert_eq!(ev.kind, TargetKind::WasmHash);
    assert_eq!(ev.last_modified_ledger_seq, Some(11));
    assert_eq!(ev.wasm_length, Some(WASM.len()));
    assert_eq!(ev.wasm_hash, Some(sha256_hex(WASM)));
}

#[tokio::test]
async fn contract_resolves_instance_then_code() {
    let rpc = Rpc::new([
        batch([instance(&contract(), Executable::Wasm(hash()))]),
        wasm_entry(),
    ]);
    let resolved = resolver(&rpc)
        .resolve(&VerificationTarget::contract(contract()))
        .await
        .unwrap();
    assert_eq!(resolved.wasm(), Some(WASM));
    let ev = resolved.evidence();
    assert_eq!(ev.kind, TargetKind::ContractId);
    assert_eq!(ev.contract_id, Some(contract().to_string()));
    assert_eq!(ev.last_modified_ledger_seq, Some(11));
    assert!(ev.external_reference.is_none());
    assert_eq!(rpc.called(), ["getLedgerEntries", "getLedgerEntries"]);
}

#[tokio::test]
async fn classifies_stellar_asset_before_looking_up_code() {
    let rpc = Rpc::new([batch([instance(&contract(), Executable::StellarAsset)])]);
    let resolved = resolver(&rpc)
        .resolve(&VerificationTarget::contract(contract()))
        .await
        .unwrap();
    assert!(matches!(
        resolved,
        ResolvedVerificationTarget::StellarAssetContract { .. }
    ));
    assert_eq!(resolved.wasm(), None);
    assert_eq!(resolved.evidence().last_modified_ledger_seq, Some(11));
    assert_eq!(rpc.called(), ["getLedgerEntries"]);
}

#[tokio::test]
async fn captures_both_observations_and_binary_tag() {
    let rpc = Rpc::new([external(), reference_value(), wasm_entry()]);
    let resolved = resolver(&rpc)
        .resolve(&VerificationTarget::contract(contract()))
        .await
        .unwrap();
    assert_eq!(resolved.wasm(), Some(WASM));
    let evidence = resolved.evidence().external_reference.as_ref().unwrap();
    assert_eq!(evidence.executable_owner, owner().to_string());
    assert_eq!(evidence.tag.value, "AP8D");
    assert_eq!(evidence.tag.encoding, "base64");
    assert_eq!(evidence.reference.observed_at_ledger, 31);
    assert_eq!(evidence.reference.last_modified_ledger_seq, Some(28));
    assert_eq!(evidence.instance.as_ref().unwrap().observed_at_ledger, 23);
}

#[tokio::test]
async fn direct_tag_records_only_the_reference() {
    let rpc = Rpc::new([reference_value(), wasm_entry()]);
    let resolved = resolver(&rpc)
        .resolve(&VerificationTarget::external(reference()))
        .await
        .unwrap();
    assert_eq!(resolved.evidence().kind, TargetKind::ExternalRef);
    assert!(resolved.evidence().contract_id.is_none());
    let evidence = resolved.evidence().external_reference.as_ref().unwrap();
    assert!(evidence.instance.is_none());
    assert_eq!(evidence.reference.observed_at_ledger, 31);
}

#[tokio::test]
async fn preserves_direct_tag_lookup_error() {
    let rpc = Rpc::new([batch([])]);
    let error = resolver(&rpc)
        .resolve(&VerificationTarget::external(reference()))
        .await
        .unwrap_err();
    assert!(error.is(BLDV_133));
}

#[tokio::test]
async fn preserves_indirect_tag_lookup_error() {
    let rpc = Rpc::new([external(), batch([])]);
    let error = resolver(&rpc)
        .resolve(&VerificationTarget::contract(contract()))
        .await
        .unwrap_err();
    assert!(error.is(BLDV_133));
}

#[tokio::test]
async fn distinguishes_instance_absence() {
    let rpc = Rpc::new([batch([])]);
    let error = resolver(&rpc)
        .resolve(&VerificationTarget::contract(contract()))
        .await
        .unwrap_err();
    assert!(error.is(BLDV_050));
}

#[tokio::test]
async fn distinguishes_code_absence_after_instance_lookup() {
    let rpc = Rpc::new([
        batch([instance(&contract(), Executable::Wasm(hash()))]),
        batch([]),
    ]);
    let error = resolver(&rpc)
        .resolve(&VerificationTarget::contract(contract()))
        .await
        .unwrap_err();
    assert!(error.is(BLDV_051));
    assert_eq!(error.data().unwrap()["contractId"], contract().to_string());
}

#[tokio::test]
async fn distinguishes_missing_code_selected_by_hash() {
    let rpc = Rpc::new([batch([])]);
    let error = resolver(&rpc)
        .resolve(&VerificationTarget::hash(hash()))
        .await
        .unwrap_err();
    assert!(error.is(BLDV_051));
}

#[tokio::test]
async fn rejects_observed_code_under_another_key() {
    let rpc = Rpc::new([batch([code([0; 32], WASM)])]);
    let error = resolver(&rpc)
        .resolve(&VerificationTarget::hash(hash()))
        .await
        .unwrap_err();
    assert!(error.is(BLDV_049));
}

#[tokio::test]
async fn recomputes_contract_code_hash_even_for_matching_ledger_key() {
    let rpc = Rpc::new([
        batch([instance(&contract(), Executable::Wasm(hash()))]),
        batch([code(hash().0, b"modified")]),
    ]);
    let error = resolver(&rpc)
        .resolve(&VerificationTarget::contract(contract()))
        .await
        .unwrap_err();
    assert!(error.is(BLDV_049));
    assert_eq!(error.data().unwrap()["actual"], sha256_hex(b"modified"));
}
