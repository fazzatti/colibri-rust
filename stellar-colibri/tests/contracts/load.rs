use super::*;
use stellar_colibri::processes::Issuer;

#[tokio::test]
async fn direct_resolution_preserves_observations() {
    let rpc = Rpc::new([direct(asset_hash()), stored(HARNESS)]);
    let mut c = rpc.client().contract(id());
    c.load_spec_from_network().await.unwrap();
    assert_eq!(c.wasm_hash().unwrap(), &asset_hash());
    assert_eq!(c.wasm().unwrap(), HARNESS);
    let snapshot = c.loaded_snapshot().unwrap();
    assert_eq!(snapshot.contract_id.as_ref(), Some(&id()));
    assert_eq!(snapshot.observed_at_ledger, 23);
    assert_eq!(snapshot.instance.unwrap().live_until_ledger_seq, Some(211));
    assert!(snapshot.reference.is_none());
    assert_eq!(snapshot.executable, ContractExecutable::Wasm(asset_hash()))
}

#[tokio::test]
async fn external_contract_resolves_owner_and_tag() {
    let rpc = Rpc::new([
        batch([instance(
            &id(),
            ContractExecutable::ExternalRef(reference()),
        )]),
        reference_data(asset_hash()),
        stored(HARNESS),
    ]);
    let mut c = rpc.client().contract(id());
    c.load_spec_from_network().await.unwrap();
    assert_eq!(c.wasm().unwrap(), HARNESS);
    let snapshot = c.loaded_snapshot().unwrap();
    assert_eq!(
        snapshot.executable,
        ContractExecutable::ExternalRef(reference())
    );
    assert_eq!(snapshot.reference.unwrap().observed_at_ledger, 23);
    assert_eq!(snapshot.instance.unwrap().observed_at_ledger, 23);
    assert_eq!(snapshot.contract_id, Some(id()))
}

#[tokio::test]
async fn resolves_reference_without_binding_new_id() {
    let rpc = Rpc::new([reference_data(asset_hash()), stored(HARNESS)]);
    let mut c = Contract::new(rpc.client(), ContractSource::ExternalRef(reference()));
    assert_eq!(c.ensure_spec().await.unwrap(), &spec());
    assert!(c.id().is_err());
    let snapshot = c.loaded_snapshot().unwrap();
    assert!(snapshot.contract_id.is_none());
    assert!(snapshot.instance.is_none());
    assert!(snapshot.reference.is_some());
}

#[tokio::test]
async fn native_asset_no_code() {
    let rpc = Rpc::new([batch([instance(&id(), ContractExecutable::StellarAsset)])]);
    let err = rpc
        .client()
        .contract(id())
        .load_spec_from_network()
        .await
        .unwrap_err();
    assert!(err.is(CONTR_014))
}

#[tokio::test]
async fn deployment_source_unavailable() {
    let mut c = client().wasm(HARNESS);
    assert!(c.load_spec_from_network().await.unwrap_err().is(CONTR_015))
}

#[tokio::test]
async fn missing_instance() {
    let rpc = Rpc::new([batch([])]);
    assert!(
        rpc.client()
            .contract(id())
            .load_spec_from_network()
            .await
            .unwrap_err()
            .is(CONTR_009)
    )
}

#[tokio::test]
async fn missing_code_entry() {
    let rpc = Rpc::new([direct(asset_hash()), batch([])]);
    assert!(
        rpc.client()
            .contract(id())
            .code()
            .await
            .unwrap_err()
            .is(CONTR_010)
    )
}

#[tokio::test]
async fn instance_rpc_failure_keeps_cause() {
    let rpc = Rpc::default();
    rpc.push(Err(GEN_000.error("unavailable")));
    let err = rpc.client().contract(id()).instance().await.unwrap_err();
    assert_eq!(err.message, "unavailable")
}

#[tokio::test]
async fn instance_without_contract_id() {
    assert!(
        client()
            .wasm(HARNESS)
            .instance()
            .await
            .unwrap_err()
            .is(CONTR_005)
    )
}

#[tokio::test]
async fn failed_code_read() {
    let rpc = Rpc::new([direct(asset_hash())]);
    rpc.push(Err(GEN_000.error("code read")));
    assert_eq!(
        rpc.client()
            .contract(id())
            .load_spec_from_network()
            .await
            .unwrap_err()
            .message,
        "code read"
    )
}

#[tokio::test]
async fn refuses_code_with_wrong_digest() {
    let rpc = Rpc::new([direct(asset_hash()), batch([code(asset_hash().0, ERRORS)])]);
    let mut c = rpc.client().contract(id());
    assert!(c.load_spec_from_network().await.unwrap_err().is(CONTR_010));
    assert!(c.loaded_snapshot().is_none())
}

#[tokio::test]
async fn refresh_is_atomic_on_abi_failure() {
    let rpc = Rpc::new([
        direct(asset_hash()),
        stored(HARNESS),
        direct(Hash(hash(b"bad"))),
        stored(b"bad"),
    ]);
    let mut c = rpc.client().contract(id());
    c.load_spec_from_network().await.unwrap();
    let old = c.loaded_snapshot().unwrap().clone();
    assert!(c.load_spec_from_network().await.unwrap_err().is(CONTR_019));
    assert_eq!(c.loaded_snapshot().unwrap(), &old);
    assert_eq!(c.wasm().unwrap(), HARNESS);
    assert_eq!(c.spec().unwrap(), &spec())
}

#[tokio::test]
async fn uses_installed_spec() {
    let mut c = client()
        .contract(id())
        .with_spec(Spec::from_wasm(ERRORS).unwrap());
    let errors = c.load_contract_errors(MatchStrategy::Any).await.unwrap();
    assert!(errors.contains_key(&265));
    assert_eq!(
        c.read_pipe.plugins().next().unwrap().id(),
        CONTRACT_ERROR_MATCHER_PLUGIN_ID
    );
    assert_eq!(
        c.invoke_pipe.plugins().next().unwrap().id(),
        CONTRACT_ERROR_MATCHER_PLUGIN_ID
    )
}

#[tokio::test]
async fn loads_from_bytes() {
    let mut c = client().wasm(ERRORS);
    let errors = c.load_contract_errors(MatchStrategy::Any).await.unwrap();
    assert!(errors.contains_key(&65535));
    assert!(c.spec().is_ok());
}

#[tokio::test]
async fn loads_deployed_errors() {
    let rpc = Rpc::new([direct(Hash(hash(ERRORS))), stored(ERRORS)]);
    let mut c = rpc.client().contract(id());
    let errors = c.load_contract_errors(MatchStrategy::Any).await.unwrap();
    assert!(errors.contains_key(&265));
    assert_eq!(c.wasm().unwrap(), ERRORS)
}

#[tokio::test]
async fn uses_bound_id() {
    let mut c = client()
        .contract(id())
        .with_spec(Spec::from_wasm(ERRORS).unwrap());
    let errors = c
        .load_contract_errors(ErrorScope::ThisContract)
        .await
        .unwrap();
    assert!(errors.contains_key(&265));
    assert_eq!(c.read_pipe.plugins().count(), 1)
}

#[tokio::test]
async fn no_id_for_bound_matching() {
    let mut c = client().wasm(ERRORS);
    assert!(
        c.load_contract_errors(ErrorScope::ThisContract)
            .await
            .unwrap_err()
            .is(CONTR_005)
    )
}

#[tokio::test]
async fn explicit_id() {
    let mut c = client().wasm(ERRORS);
    assert!(
        c.load_contract_errors(MatchStrategy::Contract(id()))
            .await
            .unwrap()
            .contains_key(&1)
    )
}

#[tokio::test]
async fn issued_from() {
    let mut c = client().wasm(ERRORS);
    assert!(
        c.load_contract_errors(MatchStrategy::IssuedFrom(Issuer::RootInvocation))
            .await
            .unwrap()
            .contains_key(&1)
    )
}

#[tokio::test]
async fn no_errors_no_matchers() {
    let mut c = client().contract(id()).with_spec(Spec::default());
    assert!(
        c.load_contract_errors(ErrorScope::ThisContract)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(c.read_pipe.plugins().count(), 0);
    assert_eq!(c.invoke_pipe.plugins().count(), 0)
}

#[tokio::test]
async fn rejects_second_invoke_error_matcher() {
    let mut c = bound();
    c.invoke_pipe = c
        .invoke_pipe
        .with_plugin(ContractErrorMatcher::new(Default::default()));
    assert!(
        c.load_contract_errors(MatchStrategy::Any)
            .await
            .unwrap_err()
            .is(CONTR_012)
    );
    assert_eq!(c.read_pipe.plugins().count(), 0)
}

#[tokio::test]
async fn rejects_second_read_error_matcher() {
    let mut c = bound();
    c.read_pipe = c
        .read_pipe
        .with_plugin(ContractErrorMatcher::new(Default::default()));
    assert!(
        c.load_contract_errors(MatchStrategy::Any)
            .await
            .unwrap_err()
            .is(CONTR_012)
    );
    assert_eq!(c.invoke_pipe.plugins().count(), 0)
}

#[tokio::test]
async fn no_spec_on_invalid_local_wasm() {
    let mut c = client().wasm([4, 3, 2]);
    assert!(
        c.load_contract_errors(MatchStrategy::Any)
            .await
            .unwrap_err()
            .is(CONTR_019)
    );
    assert_eq!(c.invoke_pipe.plugins().count(), 0)
}

#[tokio::test]
async fn conflicting_error_definitions() {
    let s = Spec::from_wasm(ERRORS).unwrap();
    let mut entries = s.entries().to_vec();
    entries.extend_from_slice(s.entries());
    let mut c = client().contract(id()).with_spec(Spec::new(entries));
    assert!(
        c.load_contract_errors(MatchStrategy::Any)
            .await
            .unwrap_err()
            .is(PLG_SIM_CEM_002)
    )
}

#[tokio::test]
async fn preserves_contract_durability_and_metadata() {
    let key = ScVal::U32(123);
    let mut data = support::contract_data(&id(), key.clone(), ScVal::I32(99));
    let LedgerEntryData::ContractData(d) = &mut data else {
        panic!()
    };
    d.durability = ContractDataDurability::Temporary;
    let rpc = Rpc::new([batch([data])]);
    let entry = rpc
        .client()
        .contract(id())
        .ledger_entry(key.clone(), ContractDataDurability::Temporary)
        .await
        .unwrap();
    assert_eq!(
        entry.key,
        LedgerKey::ContractData(keys::contract_data(
            &id(),
            key,
            ContractDataDurability::Temporary
        ))
    );
    assert_eq!(entry.val, ScVal::I32(99));
    assert_eq!(entry.observation.live_until_ledger_seq, Some(211));
}

#[tokio::test]
async fn missing_data() {
    let rpc = Rpc::new([batch([])]);
    assert!(
        rpc.client()
            .contract(id())
            .ledger_entry(ScVal::U64(2), ContractDataDurability::Persistent)
            .await
            .unwrap_err()
            .is(LDE_009)
    )
}

#[tokio::test]
async fn data_transport_error() {
    let rpc = Rpc::default();
    rpc.push(Err(GEN_000.error("transport")));
    assert_eq!(
        rpc.client()
            .contract(id())
            .ledger_entry(ScVal::Void, ContractDataDurability::Persistent)
            .await
            .unwrap_err()
            .message,
        "transport"
    )
}

#[tokio::test]
async fn unbound_data_request() {
    let c = client().wasm(HARNESS);
    let err = c
        .ledger_entry(ScVal::Void, ContractDataDurability::Persistent)
        .await
        .unwrap_err();
    assert!(err.is(CONTR_005));
}
#[tokio::test]
async fn loads_network_wasm_with_only_hash() {
    let rpc = Rpc::new([stored(HARNESS)]);
    let mut c = Contract::new(rpc.client(), ContractSource::WasmHash(asset_hash()));
    c.ensure_spec().await.unwrap();
    assert_eq!(c.spec().unwrap(), &spec());
    assert_eq!(c.wasm().unwrap(), HARNESS);
    let observation = c.loaded_snapshot().unwrap();
    assert!(observation.instance.is_none());
    assert!(observation.reference.is_none());
    assert_eq!(
        observation.executable,
        ContractExecutable::Wasm(asset_hash())
    );
}

#[tokio::test]
async fn loads_bound_errors_by_hash() {
    let rpc = Rpc::new([stored(ERRORS)]);
    let mut c = Contract::new(rpc.client(), ContractSource::WasmHash(Hash(hash(ERRORS))));
    let errors = c
        .load_contract_errors(ErrorScope::Match(MatchStrategy::Any))
        .await
        .unwrap();
    assert!(!errors.is_empty());
    assert_eq!(c.invoke_pipe.plugins().count(), 1);
    assert_eq!(c.read_pipe.plugins().count(), 1);
}
