use super::*;
const WASM: &[u8] = include_bytes!("../../../verification/fixtures/contracts/errors_contract.wasm");
fn known(code: u32, message: &str) -> ContractErrorMap {
    [(code, KnownContractError::new(message))].into()
}
fn case(name: &str, code: u32) -> ScSpecEntry {
    ScSpecEntry::UdtErrorEnumV0(ScSpecUdtErrorEnumV0 {
        name: name.try_into().unwrap(),
        cases: vec![ScSpecUdtErrorEnumCaseV0 {
            name: "NotAllowed".try_into().unwrap(),
            value: code,
            ..Default::default()
        }]
        .try_into()
        .unwrap(),
        ..Default::default()
    })
}

#[test]
fn from_spec() {
    let map = extract_contract_error_map(&Spec::from_wasm(WASM).unwrap()).unwrap();
    assert_eq!(
        map[&265].details.as_deref(),
        Some(
            "The requested operation cannot continue because the test contract emitted error code 265."
        )
    );
    assert!(map[&65535].details.is_none());
}

#[test]
fn from_wasm() {
    let map = extract_contract_error_map_from_wasm(WASM).unwrap();
    assert_eq!(
        map[&3477].details.as_deref(),
        Some("Cross-contract diagnostic path used when verifying larger contract error codes.")
    );
    assert!(map[&700001].details.is_none());
}

#[test]
fn duplicate_code() {
    let spec = Spec::new(vec![case("Access", 1), case("Token", 1)]);
    assert!(
        extract_contract_error_map(&spec)
            .unwrap_err()
            .is(PLG_SIM_CEM_002)
    );
}

#[test]
fn declaration_identity() {
    let spec = Spec::new(vec![case("access_error", 10), case("TokenError", 20)]);
    let map = extract_contract_error_map(&spec).unwrap();
    assert_eq!(map[&10].category.as_deref(), Some("access_error"));
    assert_eq!(map[&20].message, "NotAllowed");
}

#[test]
fn wasm_metadata_propagates() {
    let map = extract_contract_error_map_from_wasm(WASM).unwrap();
    let result = ContractErrorMatcher::new(map.clone())
        .find(&failed())
        .unwrap();
    assert_eq!(result.definition, map[&265]);
}

#[test]
fn stable_plugin_target() {
    assert_eq!(CONTRACT_ERROR_MATCHER_PLUGIN_ID, "contract-error-matcher");
    assert_eq!(CONTRACT_ERROR_MATCHER_PLUGIN_TARGET, "simulate-transaction");
}

#[test]
fn wraps_matching_failure() {
    let plugin = ContractErrorMatcher::new(known(265, "denied"));
    let err = plugin.map_error(failed().into_error());
    assert!(err.is(PLG_SIM_CEM_001));
    assert_eq!(err.meta.as_ref().unwrap()["data"]["match"]["code"], 265);
    assert_eq!(err.message, "Contract error: denied");
    assert!(std::error::Error::source(&err).is_some());
}

#[test]
fn unknown_code_unchanged() {
    let plugin = ContractErrorMatcher::new(known(345, "invalid"));
    assert!(plugin.map_error(failed().into_error()).is(SIM_004));
}

#[test]
fn prefers_surfaced_error() {
    let mut map = known(265, "root");
    map.insert(1, KnownContractError::new("inner"));
    let found = ContractErrorMatcher::new(map).find(&failed()).unwrap();
    assert_eq!(found.code, 265);
    assert_eq!(found.event_index, 2);
}

#[test]
fn old_inner_code_ignored() {
    assert!(
        ContractErrorMatcher::new(known(1, "inner"))
            .find(&failed())
            .is_none()
    );
}

#[test]
fn first_rule_wins() {
    let plugin = ContractErrorMatcher::ordered([
        ErrorMatcher {
            strategy: MatchStrategy::Any,
            errors: known(265, "general"),
        },
        ErrorMatcher {
            strategy: MatchStrategy::Contract(id(1)),
            errors: known(265, "specific"),
        },
    ]);
    let found = plugin.find(&failed()).unwrap();
    assert_eq!(found.definition.message, "general");
    assert_eq!(found.matcher_index, 0);
}

#[test]
fn contract_id_filters_same_code() {
    let f =
        FailedSimulation::from_events("Error(Contract, #1)", &[root(), error(2, 1), error(1, 1)]);
    let plugin = ContractErrorMatcher::ordered([ErrorMatcher {
        strategy: MatchStrategy::Contract(id(1)),
        errors: known(1, "root"),
    }]);
    let found = plugin.find(&f).unwrap();
    assert_eq!(found.contract_id, id(1));
    assert_eq!(found.event_index, 2);
    assert_eq!(found.strategy.name(), "contract-id");
}

#[test]
fn wrong_contract_retains_original() {
    let plugin = ContractErrorMatcher::ordered([ErrorMatcher {
        strategy: MatchStrategy::Contract(id(2)),
        errors: known(265, "inner"),
    }]);
    assert!(plugin.map_error(failed().into_error()).is(SIM_004));
}

#[test]
fn issuer_strategy() {
    let plugin = ContractErrorMatcher::ordered([
        ErrorMatcher {
            strategy: MatchStrategy::IssuedFrom(Issuer::SubInvocation),
            errors: known(265, "inner"),
        },
        ErrorMatcher {
            strategy: MatchStrategy::IssuedFrom(Issuer::RootInvocation),
            errors: known(265, "outer"),
        },
    ]);
    let found = plugin.find(&failed()).unwrap();
    assert_eq!(found.matcher_index, 1);
    assert_eq!(found.strategy.name(), "issued-from");
}

#[test]
fn non_contract_failure() {
    let f = FailedSimulation::from_events("panic", &[]);
    let m = ContractErrorMatcher::new(known(4, "x"));
    assert!(m.find(&f).is_none());
    assert!(m.map_error(f.into_error()).is(SIM_001));
}

#[test]
fn typed_code_without_cause() {
    let mapped = ContractErrorMatcher::new(known(4, "x")).map_error(SIM_004.failure());
    assert!(mapped.is(SIM_004));
}
