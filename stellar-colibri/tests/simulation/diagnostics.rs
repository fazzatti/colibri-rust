use super::*;

#[test]
fn no_events() {
    let f = parse_failed_simulation(json!({"error":"unknown"}));
    assert!(f.contract_error.is_none());
    assert!(f.diagnostic_events.is_empty());
    assert!(f.root_invocation.is_none());
    assert_eq!(f.to_string(), "unknown");
}

#[test]
fn surfaced_contract_code() {
    assert_eq!(
        contract_error_code("HostError: Error(Contract, #265)"),
        Some(265)
    );
    assert_eq!(contract_error_code("Error(Contract,#0)"), Some(0));
}

#[test]
fn fallback_to_last_diagnostic() {
    let f = FailedSimulation::from_events("trap", &[root(), error(2, 1), error(1, 265)]);
    let surfaced = f.contract_error.unwrap();
    assert_eq!(surfaced.code, 265);
    assert_eq!(surfaced.source, ErrorSource::DiagnosticEvent);
    assert_eq!(surfaced.matching_event_indexes, [2]);
}

#[test]
fn diagnostic_without_contract_id() {
    let mut err = error(1, 20);
    err.event.contract_id = None;
    let f = FailedSimulation::from_events("trap", &[root(), err]);
    assert_eq!(f.diagnostic_events.len(), 2);
    assert!(f.contract_error_stack.is_empty());
}

#[test]
fn diagnostic_without_root() {
    let f = FailedSimulation::from_events("trap", &[error(1, 20)]);
    assert!(f.contract_error_stack.is_empty());
    assert!(f.contract_error.is_none());
}

#[test]
fn malformed_events_do_not_shift_indices() {
    let f = parse_failed_simulation(
        json!({"error":"trap","events":[null,"invalid",text(&root()),text(&error(2,3))]}),
    );
    assert_eq!(f.diagnostic_events[0].index, 2);
    assert_eq!(f.contract_error_stack[0].event_index, 3);
}

#[test]
fn generic_diagnostic() {
    let event = diagnostic(
        None,
        vec![
            sym("other"),
            values::bytes([0; 32]).unwrap(),
            sym("function"),
        ],
        ScVal::Void,
    );
    let f = FailedSimulation::from_events("trap", &[event]);
    assert_eq!(f.diagnostic_events[0].kind, DiagnosticKind::Diagnostic);
}

#[test]
fn not_bytes() {
    let event = diagnostic(
        None,
        vec![sym("fn_call"), ScVal::U32(7), sym("function")],
        ScVal::Void,
    );
    let f = FailedSimulation::from_events("trap", &[event]);
    assert_eq!(f.diagnostic_events[0].kind, DiagnosticKind::Diagnostic);
}

#[test]
fn not_text() {
    let event = diagnostic(
        None,
        vec![
            sym("fn_call"),
            values::bytes([0; 32]).unwrap(),
            ScVal::U32(7),
        ],
        ScVal::Void,
    );
    let f = FailedSimulation::from_events("trap", &[event]);
    assert_eq!(f.diagnostic_events[0].kind, DiagnosticKind::Diagnostic);
}

#[test]
fn invalid_contract_length() {
    let event = diagnostic(
        None,
        vec![
            sym("fn_call"),
            values::bytes([0; 31]).unwrap(),
            sym("function"),
        ],
        ScVal::Void,
    );
    let f = FailedSimulation::from_events("trap", &[event]);
    assert_eq!(f.diagnostic_events[0].kind, DiagnosticKind::Diagnostic);
}

#[test]
fn optional_contract_id() {
    let f = FailedSimulation::from_events("", &[root()]);
    assert_eq!(f.diagnostic_events[0].contract_id, None);
    assert_eq!(f.root_invocation.unwrap().contract_id, id(1));
}

#[test]
fn non_contract_error_kind() {
    let e = diagnostic(
        Some(id(1)),
        vec![ScVal::Error(ScError::Context(ScErrorCode::InternalError))],
        ScVal::Void,
    );
    let f = FailedSimulation::from_events("trap", &[e]);
    assert_eq!(f.diagnostic_events[0].kind, DiagnosticKind::Diagnostic);
    let err = f.into_error();
    assert!(err.is(SIM_001));
    assert_eq!(
        err.meta.as_ref().unwrap()["data"]["diagnosticEvents"][0]["kind"],
        "diagnostic"
    );
}

#[test]
fn rejects_non_numeric_codes() {
    assert_eq!(contract_error_code("Error(Contract, #NaN)"), None);
    assert_eq!(contract_error_code("Error(Contract, #+1)"), None);
}

#[test]
fn malformed_code_then_valid() {
    assert_eq!(
        contract_error_code("Error(Contract, x) Error(Contract,#3)"),
        Some(3)
    );
    assert_eq!(contract_error_code("Error(Contract,#3"), None);
}

#[test]
fn error_metadata_includes_all_frames() {
    let failure = failed();
    let err = failure.clone().into_error();
    assert_eq!(FailedSimulation::from_error(&err), Some(&failure));
    let data = &err.meta.as_ref().unwrap()["data"];
    assert_eq!(data["contractError"]["code"], 265);
    assert_eq!(data["contractError"]["matchingEventIndexes"], json!([2]));
    assert_eq!(
        data["contractErrorStack"][0]["issuedFrom"],
        "sub-invocation"
    );
    assert_eq!(
        data["contractErrorStack"][1]["issuedFrom"],
        "root-invocation"
    );
    assert_eq!(data["rootInvocation"]["functionName"], "run");
}

#[test]
fn existing_stellar_asset() {
    let event = diagnostic(
        None,
        vec![],
        values::vector(vec![
            values::string("contract already exists").unwrap(),
            values::bytes([7; 32]).unwrap(),
        ])
        .unwrap(),
    );
    let failure = FailedSimulation::from_events("already deployed", &[event]);
    assert_eq!(failure.existing_asset_contract().unwrap(), id(7));
}

#[test]
fn no_deployed_contract() {
    assert!(
        failed()
            .existing_asset_contract()
            .unwrap_err()
            .is(HLP_FSR_01)
    );
}

#[test]
fn missing_deployed_event() {
    assert!(
        parse_failed_simulation(json!({}))
            .existing_asset_contract()
            .unwrap_err()
            .is(HLP_FSR_01)
    );
}

#[test]
fn wrong_asset_message() {
    let e = diagnostic(
        None,
        vec![],
        values::vector(vec![sym("different"), values::bytes([0; 32]).unwrap()]).unwrap(),
    );
    assert!(
        FailedSimulation::from_events("", &[e])
            .existing_asset_contract()
            .unwrap_err()
            .is(HLP_FSR_01)
    );
}

#[test]
fn wrong_asset_id_length() {
    let e = diagnostic(
        None,
        vec![],
        values::vector(vec![
            values::string("contract already exists").unwrap(),
            values::bytes([0; 31]).unwrap(),
        ])
        .unwrap(),
    );
    assert!(
        FailedSimulation::from_events("", &[e])
            .existing_asset_contract()
            .unwrap_err()
            .is(HLP_FSR_01)
    );
}

#[test]
fn portable_nested_json() {
    let map = Parsed::Map(vec![(
        Parsed::Bool(true),
        Parsed::List(vec![Parsed::Record(
            [("n".into(), Parsed::Integer(u128::MAX.into()))].into(),
        )]),
    )]);
    assert_eq!(map.to_json(), json!([[true,[{"n":u128::MAX}]]]));
}
