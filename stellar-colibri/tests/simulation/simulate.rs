use super::*;
use stellar_colibri::transaction::{operations, resource_fee};
fn change() -> Value {
    let e = LedgerEntry::default();
    json!({"type":"updated","key":text(&e.to_key()),"before":text(&e),"after":text(&e)})
}

#[tokio::test]
async fn recording_request() {
    let rpc = Rpc::new([success()]);
    let response = simulate_transaction(&tx(), &rpc.rpc()).await.unwrap();
    assert_eq!(rpc.called(), ["simulateTransaction"]);
    assert_eq!(
        rpc.params(0),
        json!({"transaction":text(&tx()),"useUpgradedAuth":true})
    );
    assert_eq!(response.auth(), [auth(false)]);
    assert_eq!(response.return_value(), Some(&ScVal::U32(7)));
}

#[test]
fn successful_simulation_keeps_diagnostics_and_state_changes() {
    let mut raw = success();
    raw["events"] = json!([text(&root())]);
    raw["stateChanges"] = json!([change()]);
    let parsed = parse_simulation(raw.clone()).unwrap();
    assert_eq!(parsed.latest_ledger, 55);
    assert_eq!(parsed.min_resource_fee, 300);
    assert_eq!(parsed.transaction_data, data());
    assert_eq!(parsed.events, [root()]);
    assert_eq!(
        parsed.state_changes[0].before.as_ref(),
        Some(&LedgerEntry::default())
    );
    assert_eq!(parsed.raw, raw);
    assert!(!parsed.needs_restore());
}

#[test]
fn restore_preamble() {
    let mut raw = success();
    raw["restorePreamble"] = json!({"transactionData":text(&data()),"minResourceFee":"270"});
    let parsed = parse_simulation(raw).unwrap();
    assert!(parsed.needs_restore());
    assert_eq!(parsed.restore_preamble.unwrap().min_resource_fee, 270);
}

#[tokio::test]
async fn rpc_failure() {
    let rpc = Rpc::default();
    rpc.push(Err(GEN_000.error("offline")));
    let err = simulate_transaction(&tx(), &rpc.rpc()).await.unwrap_err();
    assert!(err.is(SIM_002));
}

#[tokio::test]
async fn simulation_failure() {
    let rpc = Rpc::new([json!({"error":"panic","events":[text(&root())]})]);
    let e = simulate_transaction(&tx(), &rpc.rpc()).await.unwrap_err();
    assert!(e.is(SIM_001));
    assert_eq!(FailedSimulation::from_error(&e).unwrap().message, "panic");
}

#[test]
fn invalid_result() {
    let e = parse_simulation(json!({"latestLedger":42})).unwrap_err();
    assert!(e.is(SIM_003));
}

#[tokio::test]
async fn alternative_mode_and_leeway() {
    let rpc = Rpc::new([success()]);
    let options = SimulationOptions {
        auth_mode: Some(AuthMode::RecordAllowNonroot),
        instruction_leeway: Some(716),
        use_upgraded_auth: false,
    };
    rpc.rpc().simulate(&tx(), options).await.unwrap();
    assert_eq!(rpc.params(0)["authMode"], "record_allow_nonroot");
    assert_eq!(rpc.params(0)["resourceConfig"]["instructionLeeway"], 716);
    assert_eq!(rpc.params(0)["useUpgradedAuth"], false);
}

#[test]
fn absent_operation_result() {
    let mut raw = success();
    raw["results"] = json!([]);
    raw["restorePreamble"] = json!({"transactionData":""});
    let result = parse_simulation(raw).unwrap();
    assert!(result.auth().is_empty());
    assert!(result.return_value().is_none());
    assert!(!result.needs_restore());
}

#[test]
fn void_result() {
    let mut raw = success();
    raw["results"] = json!([{"xdr":""}]);
    let sim = parse_simulation(raw).unwrap();
    assert_eq!(sim.return_value(), Some(&ScVal::Void));
    assert!(sim.auth().is_empty());
}

#[test]
fn rejects_multiple_results() {
    let mut raw = success();
    raw["results"] = json!([{}, {}]);
    assert!(parse_simulation(raw).unwrap_err().is(SIM_003));
}

#[test]
fn malformed_auth() {
    let mut raw = success();
    raw["results"][0]["auth"] = json!(["?"]);
    assert!(parse_simulation(raw).unwrap_err().is(SIM_003));
}

#[test]
fn malformed_return() {
    let mut raw = success();
    raw["results"][0]["xdr"] = json!("?");
    assert!(parse_simulation(raw).unwrap_err().is(SIM_003));
}

#[test]
fn malformed_transaction_data() {
    let mut raw = success();
    raw["transactionData"] = json!("?");
    assert!(parse_simulation(raw).unwrap_err().is(SIM_003));
}

#[test]
fn malformed_fee() {
    let mut raw = success();
    raw["minResourceFee"] = json!("-12");
    assert!(parse_simulation(raw).unwrap_err().is(SIM_003));
}

#[test]
fn malformed_diagnostic() {
    let mut raw = success();
    raw["events"] = json!(["?"]);
    assert!(parse_simulation(raw).unwrap_err().is(SIM_003));
}

#[test]
fn malformed_restore_fee() {
    let mut raw = success();
    raw["restorePreamble"] = json!({"transactionData":text(&data())});
    assert!(parse_simulation(raw).unwrap_err().is(SIM_003));
}

#[test]
fn malformed_restore_data() {
    let mut raw = success();
    raw["restorePreamble"] = json!({"transactionData":"?","minResourceFee":"1"});
    assert!(parse_simulation(raw).unwrap_err().is(SIM_003));
}

#[test]
fn malformed_change_key() {
    let mut raw = success();
    raw["stateChanges"] = json!([change()]);
    raw["stateChanges"][0]["key"] = json!("?");
    assert!(parse_simulation(raw).unwrap_err().is(SIM_003));
}

#[test]
fn malformed_change_before() {
    let mut raw = success();
    raw["stateChanges"] = json!([change()]);
    raw["stateChanges"][0]["before"] = json!("?");
    assert!(parse_simulation(raw).unwrap_err().is(SIM_003));
}

#[test]
fn malformed_change_after() {
    let mut raw = success();
    raw["stateChanges"] = json!([change()]);
    raw["stateChanges"][0]["after"] = json!("?");
    assert!(parse_simulation(raw).unwrap_err().is(SIM_003));
}

#[tokio::test]
async fn oversized_auth_context() {
    let mut e = auth(false);
    for _ in 0..50 {
        e.root_invocation = SorobanAuthorizedInvocation {
            sub_invocations: vec![e.root_invocation].try_into().unwrap(),
            ..Default::default()
        };
    }
    let mut envelope = tx();
    let TransactionEnvelope::Tx(inner) = &mut envelope else {
        panic!()
    };
    inner.tx.operations = vec![op(vec![e])].try_into().unwrap();
    let err = simulate_transaction(&envelope, &Rpc::default().rpc())
        .await
        .unwrap_err();
    assert!(err.is(SIM_002));
}

#[test]
fn ordinary_skips_assembly() {
    let assembled =
        assemble_for_enforcement(&tx(), &op(vec![auth(false)]), &Assembly::default()).unwrap();
    assert_eq!(assembled, tx());
}

#[test]
fn delegation_assembles() {
    let delegated = auth(true);
    let operation = op(vec![delegated.clone()]);
    let result = assemble_for_enforcement(
        &tx(),
        &operation,
        &Assembly {
            data: Some(data()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(operations(&result), [operation]);
    assert_eq!(resource_fee(&result), 300);
}

#[test]
fn delegated_override() {
    let settings = Assembly {
        data: Some(data()),
        resource_fee: Some(500),
        ..Default::default()
    };
    let result = assemble_for_enforcement(&tx(), &op(vec![auth(true)]), &settings).unwrap();
    assert_eq!(resource_fee(&result), 500);
}

#[test]
fn delegated_assembly_failure() {
    let settings = Assembly {
        data: Some(data()),
        resource_fee: Some(100),
        ..Default::default()
    };
    let e = assemble_for_enforcement(&tx(), &op(vec![auth(true)]), &settings).unwrap_err();
    assert!(e.is(ASM_017));
}

#[tokio::test]
async fn ordinary_skips_enforcement() {
    let rpc = Rpc::default();
    let original = parse_simulation(success()).unwrap();
    let result = enforce_simulation(&tx(), original.clone(), &rpc.rpc())
        .await
        .unwrap();
    assert_eq!(result, original);
    assert!(rpc.called().is_empty());
}

#[tokio::test]
async fn delegated_second_pass() {
    let mut second = success();
    second["latestLedger"] = 69.into();
    let rpc = Rpc::new([second]);
    let e = assemble_for_enforcement(&tx(), &op(vec![auth(true)]), &Default::default()).unwrap();
    let result = enforce_simulation(&e, parse_simulation(success()).unwrap(), &rpc.rpc())
        .await
        .unwrap();
    assert_eq!(result.latest_ledger, 69);
    assert_eq!(rpc.called(), ["simulateTransaction"]);
    assert_eq!(rpc.params(0)["transaction"], text(&e));
}

#[tokio::test]
async fn enforcement_failure() {
    let rpc = Rpc::new([json!({"error":"Error(Contract, #4)"})]);
    let e = assemble_for_enforcement(&tx(), &op(vec![auth(true)]), &Default::default()).unwrap();
    let error = enforce_simulation(&e, parse_simulation(success()).unwrap(), &rpc.rpc())
        .await
        .unwrap_err();
    assert!(error.is(SIM_004));
}

#[tokio::test]
async fn null_simulation_response() {
    let rpc = Rpc::new([Value::Null]);
    let e = simulate_transaction(&tx(), &rpc.rpc()).await.unwrap_err();
    assert!(e.is(SIM_003))
}
