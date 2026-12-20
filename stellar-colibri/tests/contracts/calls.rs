use super::*;
use std::error::Error;
use stellar_colibri::processes::Issuer;

#[test]
fn invocation_value_and_receipt() {
    let s = response(ScVal::Bool(true));
    let result = bound().decode_invocation_result("bool", s.clone()).unwrap();
    assert_eq!(result.value, Some(json!(true)));
    assert_eq!(result.submission, s)
}

#[test]
fn absent_value_needs_no_spec() {
    let mut s = response(ScVal::Void);
    s.return_value = None;
    assert_eq!(
        client()
            .contract(id())
            .decode_invocation_result("unknown", s)
            .unwrap()
            .value,
        None
    )
}

#[test]
fn encoded_void_not_absent() {
    let result = bound()
        .decode_invocation_result("void", response(ScVal::Void))
        .unwrap();
    assert_eq!(result.value, Some(Value::Null));
}

#[test]
fn bad_value_keeps_receipt() {
    let s = response(ScVal::Bool(false));
    let err = bound()
        .decode_invocation_result("u32", s.clone())
        .unwrap_err();
    assert!(err.is(CONTR_021));
    let failure = err
        .source()
        .unwrap()
        .downcast_ref::<InvocationDecodeError>()
        .unwrap();
    assert_eq!(failure.submission, s);
    assert_eq!(failure.method, "u32");
    assert!(failure.to_string().contains("u32"))
}

#[test]
fn unbound_spec_error_keeps_receipt() {
    let s = response(ScVal::U32(7));
    let err = client()
        .contract(id())
        .decode_invocation_result("u32", s.clone())
        .unwrap_err();
    assert!(err.is(CONTR_021));
    let failure = err
        .source()
        .unwrap()
        .downcast_ref::<InvocationDecodeError>()
        .unwrap();
    assert_eq!(failure.submission, s);
    assert!(failure.cause.is(CONTR_005))
}

#[test]
fn foreign_decode_error_keeps_exact_cause() {
    let e = ColibriError::from_value(json!({"failed":1}));
    let err = response(ScVal::Bool(false))
        .decode_with::<()>("foo", |_| Err(e.clone()))
        .unwrap_err();
    let failure = err
        .source()
        .unwrap()
        .downcast_ref::<InvocationDecodeError>()
        .unwrap();
    assert_eq!(failure.cause.meta, e.meta)
}

#[tokio::test]
async fn raw_call_and_owned_pipeline() {
    let rpc = invoke_rpc(ScVal::U32(42));
    let c = rpc.client().contract(id());
    let call = c
        .call("u32", vec![ScVal::U32(42)])
        .unwrap()
        .source(signer().public_key())
        .with_auth(vec![SorobanAuthorizationEntry::default()])
        .unwrap();
    let submission = call.invoke(&c.invoke_pipe, config()).await.unwrap();
    let base = envelope(&rpc, 0);
    let op = &tx::operations(&base)[0];
    assert_eq!(op.source_account, Some(signer().public_key().into()));
    let HostFunction::InvokeContract(v) = host(op) else {
        panic!()
    };
    assert_eq!(v.contract_address, ScAddress::Contract(id()));
    assert_eq!(v.args.as_slice(), &[ScVal::U32(42)]);
    assert_eq!(op.auths().count(), 1);
    assert_eq!(submission.return_value, Some(ScVal::U32(42)));
    assert_eq!(submission.ledger, 411)
}

#[tokio::test]
async fn invokes_without_spec() {
    let rpc = invoke_rpc(ScVal::Bool(true));
    let value = rpc
        .client()
        .contract(id())
        .invoke_as::<bool>("bool", vec![ScVal::Bool(true)], config())
        .await
        .unwrap()
        .value;
    assert_eq!(value, Some(true));
}

#[tokio::test]
async fn argument_free_read() {
    let rpc = Rpc::new([simulate(ScVal::Void)]);
    let c = rpc.client().contract(id()).with_spec(spec());
    assert_eq!(c.read("void", &json!({})).await.unwrap(), Value::Null);
    let e = envelope(&rpc, 0);
    let HostFunction::InvokeContract(call) = host(&tx::operations(&e)[0]) else {
        panic!()
    };
    assert!(call.args.is_empty());
}

#[tokio::test]
async fn reads_encoded_argument() {
    let rpc = Rpc::new([simulate(ScVal::U32(42))]);
    let c = rpc.client().contract(id()).with_spec(spec());
    assert_eq!(c.read("u32", &json!({"v":42})).await.unwrap(), json!(42));
    let e = envelope(&rpc, 0);
    let HostFunction::InvokeContract(call) = host(&tx::operations(&e)[0]) else {
        panic!()
    };
    assert_eq!(call.args.as_slice(), [ScVal::U32(42)]);
    assert_eq!(rpc.called(), ["simulateTransaction"]);
}

#[tokio::test]
async fn reuses_callers_read_pipeline() {
    let rpc = Rpc::new([simulate(ScVal::Bool(true))]);
    let matcher = ContractErrorMatcher::ordered([ErrorMatcher {
        strategy: MatchStrategy::IssuedFrom(Issuer::RootInvocation),
        errors: Default::default(),
    }]);
    let pipe = rpc.client().read_pipeline().with_plugin(matcher);
    let value = read_contract(&pipe, &id(), &spec(), "bool", &json!({"v":true}))
        .await
        .unwrap();
    assert_eq!(value, json!(true));
    assert_eq!(pipe.plugins().count(), 1);
    assert_eq!(rpc.called(), ["simulateTransaction"]);
}

#[tokio::test]
async fn named_invoke() {
    let rpc = invoke_rpc(ScVal::U32(42));
    let s = rpc
        .client()
        .contract(id())
        .with_spec(spec())
        .invoke("u32", &json!({"v":42}), config())
        .await
        .unwrap();
    let e = envelope(&rpc, 2);
    let HostFunction::InvokeContract(call) = host(&tx::operations(&e)[0]) else {
        panic!()
    };
    assert_eq!(call.args.as_slice(), [ScVal::U32(42)]);
    assert_eq!(s.return_value, Some(ScVal::U32(42)))
}

#[tokio::test]
async fn raw_read_no_spec() {
    let rpc = Rpc::new([simulate(ScVal::Bool(false))]);
    assert!(
        !rpc.client()
            .contract(id())
            .read_as::<bool>("bool", vec![ScVal::Bool(false)])
            .await
            .unwrap()
    )
}

#[tokio::test]
async fn read_unknown_method() {
    assert!(bound().read("missing", &json!({})).await.is_err())
}

#[tokio::test]
async fn read_missing_spec() {
    assert!(
        client()
            .contract(id())
            .read("bool", &json!({}))
            .await
            .unwrap_err()
            .is(CONTR_005)
    )
}

#[tokio::test]
async fn read_missing_id() {
    assert!(
        client()
            .wasm(HARNESS)
            .read("bool", &json!({}))
            .await
            .unwrap_err()
            .is(CONTR_005)
    )
}

#[tokio::test]
async fn raw_read_missing_id() {
    assert!(
        client()
            .wasm(HARNESS)
            .read_raw("x", vec![])
            .await
            .unwrap_err()
            .is(CONTR_005)
    )
}

#[tokio::test]
async fn read_failed_simulation() {
    let rpc = Rpc::new([json!({"error":"trapped"})]);
    let c = rpc.client().contract(id()).with_spec(spec());
    assert!(c.read("void", &json!({})).await.unwrap_err().is(SIM_001));
}

#[tokio::test]
async fn read_invalid_function_symbol() {
    let s = Spec::new(vec![ScSpecEntry::FunctionV0(ScSpecFunctionV0 {
        name: "bad-symbol".try_into().unwrap(),
        ..Default::default()
    })]);
    assert!(
        read_contract(
            &client().read_pipeline(),
            &id(),
            &s,
            "bad-symbol",
            &json!({})
        )
        .await
        .is_err()
    )
}

#[tokio::test]
async fn invoke_missing_spec() {
    assert!(
        client()
            .contract(id())
            .invoke("bool", &json!({"v":true}), config())
            .await
            .unwrap_err()
            .is(CONTR_005)
    )
}

#[tokio::test]
async fn invoke_missing_id() {
    assert!(
        client()
            .wasm(HARNESS)
            .invoke("bool", &json!({}), config())
            .await
            .unwrap_err()
            .is(CONTR_005)
    );
}

#[tokio::test]
async fn raw_invoke_invalid_method() {
    assert!(
        bound()
            .invoke_raw("bad-name", vec![], config())
            .await
            .is_err()
    )
}

#[tokio::test]
async fn invoke_bad_arguments() {
    assert!(
        bound()
            .invoke("bool", &json!({"v":7}), config())
            .await
            .is_err()
    )
}

#[test]
fn ledger_key_cannot_be_argument() {
    assert!(
        bound()
            .call("any", vec![ScVal::LedgerKeyContractInstance])
            .is_err()
    )
}

#[test]
fn overlong_function() {
    assert!(bound().call(&"x".repeat(33), vec![]).is_err())
}
