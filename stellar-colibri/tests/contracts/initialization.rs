use super::*;

#[test]
fn from_network() {
    let c = Contract::from_network(NetworkConfig::testnet(), ContractSource::Id(id())).unwrap();
    assert_eq!(c.client().passphrase(), stellar_colibri::network::TESTNET);
    assert_eq!(c.id().unwrap(), &id())
}

#[test]
fn injected_rpc() {
    let c = Contract::from_address(client(), &id().to_string()).unwrap();
    assert_eq!(c.id().unwrap(), &id());
    assert_eq!(c.footprint().unwrap(), keys::contract_instance(&id()));
}

#[test]
fn byte_views_are_copied_once() {
    let mut bytes = HARNESS.to_vec();
    let mut c = client().wasm(&bytes);
    bytes.fill(0);
    assert_eq!(c.wasm().unwrap(), HARNESS);
    assert_eq!(c.load_spec_from_wasm().unwrap(), &spec());
    assert!(c.loaded_snapshot().is_none())
}

#[test]
fn independent_pipeline_plugins() {
    let mut c = bound();
    c.read_pipe = c
        .read_pipe
        .with_plugin(ContractErrorMatcher::new(Default::default()));
    assert_eq!(c.read_pipe.plugins().count(), 1);
    assert_eq!(c.invoke_pipe.plugins().count(), 0)
}

#[test]
fn external_reference() {
    let config = ContractSources {
        external_ref: Some(reference()),
        ..Default::default()
    };
    let c = Contract::new(client(), config.try_into().unwrap());
    assert_eq!(c.external_ref().unwrap(), &reference())
}

#[test]
fn empty_network_identity() {
    assert!(
        Contract::from_network(NetworkConfig::custom(""), ContractSource::Id(id()))
            .err()
            .unwrap()
            .is(CONTR_001)
    )
}

#[test]
fn no_rpc() {
    assert!(
        Contract::from_network(NetworkConfig::custom("net"), ContractSource::Id(id()))
            .err()
            .unwrap()
            .is(CONTR_002)
    )
}

#[test]
fn missing_source() {
    assert!(
        ContractSource::try_from(ContractSources::default())
            .unwrap_err()
            .is(CONTR_003)
    );
}

#[test]
fn conflicting_sources() {
    let config = ContractSources {
        wasm: Some(vec![]),
        contract_id: Some(id().to_string()),
        ..Default::default()
    };
    assert!(ContractSource::try_from(config).unwrap_err().is(CONTR_013))
}

#[test]
fn needs_local_wasm() {
    assert!(bound().wasm().unwrap_err().is(CONTR_005))
}

#[test]
fn needs_contract_id() {
    assert!(client().wasm(HARNESS).id().unwrap_err().is(CONTR_005))
}

#[test]
fn needs_spec() {
    assert!(client().contract(id()).spec().unwrap_err().is(CONTR_005))
}

#[test]
fn needs_hash() {
    assert!(bound().wasm_hash().unwrap_err().is(CONTR_005))
}

#[test]
fn needs_external_reference() {
    assert!(bound().external_ref().unwrap_err().is(CONTR_005))
}

#[test]
fn bind_contract_once() {
    let mut c = client().wasm(HARNESS);
    c.bind(id()).unwrap();
    assert!(c.bind(ContractId::default()).unwrap_err().is(CONTR_006));
    assert_eq!(c.id().unwrap(), &id())
}

#[test]
fn set_spec_once() {
    let mut c = client().contract(id());
    c.set_spec(spec()).unwrap();
    assert!(c.set_spec(Spec::default()).unwrap_err().is(CONTR_006));
    assert_eq!(c.spec().unwrap(), &spec());
}

#[test]
fn address_parse_error() {
    assert!(
        Contract::from_address(client(), "bad")
            .err()
            .unwrap()
            .is(CONTR_011)
    )
}

#[test]
fn address_in_configuration() {
    let cfg = ContractSources {
        contract_id: Some(id().to_string()),
        ..Default::default()
    };
    assert_eq!(
        ContractSource::try_from(cfg).unwrap(),
        ContractSource::Id(id())
    )
}

#[test]
fn invalid_configured_id() {
    let cfg = ContractSources {
        contract_id: Some("bad".into()),
        ..Default::default()
    };
    assert!(ContractSource::try_from(cfg).unwrap_err().is(CONTR_011))
}

#[test]
fn wasm_in_configuration() {
    let cfg = ContractSources {
        wasm: Some(HARNESS.into()),
        ..Default::default()
    };
    assert_eq!(
        ContractSource::try_from(cfg).unwrap(),
        ContractSource::Wasm(HARNESS.into())
    )
}

#[test]
fn hash_in_configuration() {
    let cfg = ContractSources {
        wasm_hash: Some(hex::encode(hash(HARNESS))),
        ..Default::default()
    };
    assert_eq!(
        ContractSource::try_from(cfg).unwrap(),
        ContractSource::WasmHash(asset_hash())
    )
}

#[test]
fn metadata_exposes_claims() {
    let c = client().wasm(HARNESS);
    assert_eq!(c.sep_claims().unwrap(), c.metadata().unwrap().sep_claims());
    assert!(!c.claims_sep(57).unwrap());
}

#[test]
fn malformed_wasm_not_published_as_new_spec() {
    let mut c = client().wasm([1, 2, 3]).with_spec(spec());
    assert!(c.load_spec_from_wasm().unwrap_err().is(CONTR_019));
    assert_eq!(c.spec().unwrap(), &spec());
}

#[test]
fn no_local_input_for_spec() {
    assert!(
        client()
            .contract(id())
            .load_spec_from_wasm()
            .unwrap_err()
            .is(CONTR_005)
    )
}
