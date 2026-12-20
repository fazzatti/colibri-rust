use super::*;

#[tokio::test]
async fn builds_an_offline_read_with_synthetic_source() {
    let rpc = Rpc::new([recorded()]);
    let pipeline = rpc.client().read_pipeline();
    let ctx = pipeline.context();
    let v = pipeline.run_with(&ctx, read()).await.unwrap();
    let built: BuildTransactionInput = required(&ctx, "read-from-contract-input").unwrap();
    assert_eq!(built.transaction.fee, Base(10_000_000));
    assert_eq!(built.transaction.sequence, Some(1));
    assert_ne!(built.transaction.source, MuxedAccount::default());
    assert!(built.rpc.is_none());
    assert_eq!(rpc.called(), ["simulateTransaction"]);
    assert_eq!(v, ScVal::U32(50))
}

#[tokio::test]
async fn read_explicit_source_confirmed_in_native_xdr() {
    let rpc = Rpc::new([recorded()]);
    let source = signer().public_key();
    let v = rpc
        .client()
        .read(read().source(source.clone()))
        .await
        .unwrap();
    assert_eq!(tx::source(&sent(&rpc, 0)), source.into());
    assert_eq!(v, ScVal::U32(50));
}

#[tokio::test]
async fn read_void_is_a_present_value() {
    let mut raw = recorded();
    raw["results"][0]["xdr"] = json!(text(&ScVal::Void));
    assert_eq!(
        Rpc::new([raw]).client().read(invoke()).await.unwrap(),
        ScVal::Void
    )
}

#[tokio::test]
async fn missing_return() {
    let mut raw = recorded();
    raw["results"] = json!([]);
    assert!(
        Rpc::new([raw])
            .client()
            .read(invoke())
            .await
            .unwrap_err()
            .is(PIPE_SIMTRV_001)
    );
}

#[tokio::test]
async fn restore_is_explicit() {
    use std::error::Error;
    let mut raw = recorded();
    raw["restorePreamble"] =
        json!({"transactionData":raw["transactionData"],"minResourceFee":"450"});
    let rpc = Rpc::new([raw]);
    let err = rpc.client().read(invoke()).await.unwrap_err();
    assert!(err.is(RESTORE_REQUIRED));
    assert!(
        err.source()
            .unwrap()
            .downcast_ref::<RestoreRequired>()
            .unwrap()
            .0
            .needs_restore()
    );
    assert_eq!(rpc.called(), ["simulateTransaction"])
}

#[tokio::test]
async fn malformed_simulation_keeps_process_identity() {
    let rpc = Rpc::new([json!({})]);
    let p = rpc.client().read_pipeline();
    let ctx = p.context();
    let error = p.run_with(&ctx, read()).await.unwrap_err();
    assert!(error.domain().unwrap().is(SIM_003));
    assert_eq!(&*error.trace[0].step, SIMULATE_TRANSACTION_STEP_ID);
    assert!(ctx.get("simulate-to-retval").is_none());
}

#[tokio::test]
async fn native_step_plugin_maps_output() {
    let rpc = Rpc::new([recorded()]);
    let mut p = rpc.client().read_pipeline();
    let s = steps::simulate_transaction().with_plugin(plugin().named("change-return").edit_output(
        |sim: &mut Simulation| {
            sim.result.as_mut().unwrap().retval = ScVal::Bool(true);
        },
    ));
    p.steps.simulate_transaction = Stage::new(s);
    let ctx = p.context();
    assert_eq!(p.run_with(&ctx, read()).await.unwrap(), ScVal::Bool(true));
    assert!(ctx.plugin("change-return").is_some());
}

#[tokio::test]
async fn native_pipe_plugin_maps_output() {
    let rpc = Rpc::new([recorded()]);
    let p = rpc.client().read_pipeline();
    let native = p
        .convee()
        .with_plugin(plugin().on_output(|_: ScVal| ScVal::I32(-3)));
    assert_eq!(
        native.run_with(&p.context(), read()).await.unwrap(),
        ScVal::I32(-3)
    );
}

#[tokio::test]
async fn failed_read_before_simulation() {
    let rpc = Rpc::default();
    let err = rpc
        .client()
        .read(ReadFromContractInput::new([]))
        .await
        .unwrap_err();
    assert!(err.is(BTX_010));
    assert!(rpc.called().is_empty())
}

#[tokio::test]
async fn native_step_replaced_by_custom_step() {
    let rpc = Rpc::default();
    let mut pipe = rpc.client().read_pipeline();
    let sim = stellar_colibri::processes::parse_simulation(recorded()).unwrap();
    let s = async_step(move |_: SimulateTransactionInput| {
        let s = sim.clone();
        async move { Ok::<_, ColibriError>(s) }
    })
    .named(SIMULATE_TRANSACTION_STEP_ID);
    pipe.steps.simulate_transaction = Stage::new(s);
    assert_eq!(pipe.run(read()).await.unwrap(), ScVal::U32(50));
    assert!(rpc.called().is_empty());
}
