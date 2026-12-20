use super::*;
use stellar_colibri::Result;
use stellar_colibri::{
    Client, LocalSigner, TransactionConfig,
    convee::{ConveeError, async_step, plugin},
    pipelines::*,
    plugins::FeeBumpPlugin,
    processes::{Simulation, parse_simulation},
    steps::{self, SimulateTransactionInput},
    xdr::*,
};
use support::{Rpc, meta, pending, submitted, transaction_response};
fn observer() -> TestObserver {
    detailed().observer("suite.rs")
}
fn config() -> TransactionConfig {
    TransactionConfig::signed_by(&LocalSigner::from_seed([1; 32])).sequence(8)
}
fn tx() -> TransactionEnvelope {
    config().operation(call()).builder().build().unwrap()
}
fn payment() -> Operation {
    Operation {
        body: OperationBody::Payment(PaymentOp {
            amount: 10_000_000,
            ..Default::default()
        }),
        ..Default::default()
    }
}
fn transfer_rpc() -> Rpc {
    let transaction = config().operation(payment()).builder().build().unwrap();
    let result = TransactionResultResult::TxSuccess(
        vec![OperationResult::OpInner(OperationResultTr::Payment(
            PaymentResult::Success,
        ))]
        .try_into()
        .unwrap(),
    );
    Rpc::new([
        pending(),
        transaction_response(&transaction, result, meta(None)),
    ])
}
fn invocation() -> Rpc {
    Rpc::new([
        simulation(),
        json!({"sequence":150}),
        pending(),
        submitted(&tx(), ScVal::U32(11)),
    ])
}
fn event<'a>(
    ctx: &'a PipelineContext,
    stage: Option<&'a str>,
    observation: Observation<'a>,
) -> PipelineEvent<'a> {
    PipelineEvent {
        context: ctx,
        stage,
        observation,
    }
}

#[tokio::test]
async fn reads_record_simulation_budget_and_stages() {
    let o = observer();
    let mut pipe = Rpc::new([simulation()]).client().read_pipeline();
    o.attach(&mut pipe, &ObservationOptions::named("Token"));
    assert_eq!(pipe.run(call().into()).await.unwrap(), ScVal::U32(9));
    let report = o.report();
    let row = &report.records[0];
    assert_eq!(row.kind, RecordKind::Execution);
    assert_eq!(row.name, "read balance");
    assert_eq!(row.status, Status::Passed);
    let exec = row.execution.as_ref().unwrap();
    assert_eq!(exec.client.as_deref(), Some("Token"));
    assert_eq!(exec.network.as_deref(), Some(pipe.client().passphrase()));
    assert_eq!(exec.method.as_deref(), Some("balance"));
    assert_eq!(exec.kind, ExecutionKind::Read);
    assert_eq!(exec.chain, ChainStatus::NotSubmitted);
    assert_eq!(exec.stages.len(), 5);
    assert_eq!(exec.stages[3].name, "simulate-transaction");
    assert_eq!(exec.simulations[0].instructions, Some(1300));
    assert_eq!(exec.simulations[0].disk_read_bytes, Some(25));
    assert_eq!(exec.simulations[0].write_bytes, Some(83));
    assert_eq!(exec.simulations[0].min_resource_fee.as_deref(), Some("150"));
    assert!(exec.stages[3].duration_ms.is_some());
    assert_eq!(row.data.as_ref().unwrap()["result"], json!(ScVal::U32(9)));
    assert!(report.diagnostics.is_empty());
}

#[tokio::test]
async fn client_setup_and_decoded_return_keep_attribution() {
    let o = observer();
    let client = o
        .create(&ObservationOptions::named("Token"), || {
            Ok::<_, &str>(Rpc::new([simulation()]).client())
        })
        .unwrap();
    let contract = client.contract(ContractId(Hash([4; 32])));
    let n = o
        .test("returns decimals", async {
            o.capture("call", contract.read_as::<u32>("decimals", vec![]))
                .await
        })
        .await
        .unwrap();
    assert_eq!(n, 9);
    let rows = o.report().records;
    assert_eq!(rows[0].kind, RecordKind::Create);
    assert_eq!(rows[2].data.as_ref().unwrap()["result"], 9);
    assert_eq!(rows[3].call_id.as_ref(), Some(&rows[2].id));
    assert_eq!(rows[3].test_id.as_ref(), Some(&rows[1].id));
    assert_eq!(
        rows[3].execution.as_ref().unwrap().method.as_deref(),
        Some("decimals")
    );
}

#[tokio::test]
async fn invoke_profile_captures_confirmation_and_deduplicates_reused_budget() {
    let o = observer();
    let rpc = invocation();
    let mut client = rpc.client();
    o.attach(&mut client, &Default::default());
    let result = client.invoke(config().operation(call())).await.unwrap();
    assert_eq!(result.return_value, Some(ScVal::U32(11)));
    let rows = o.report().records;
    let exec = rows[0].execution.as_ref().unwrap();
    assert_eq!(exec.kind, ExecutionKind::Invoke);
    assert_eq!(exec.simulations.len(), 1);
    assert_eq!(exec.authorization, Some(json!([])));
    assert_eq!(exec.chain, ChainStatus::ConfirmedSuccess);
    assert_eq!(exec.hash.as_ref(), Some(&result.hash));
    assert_eq!(exec.fee_charged.as_deref(), Some("125"));
    assert_eq!(exec.stages.len(), 19);
    assert!(exec.stages.iter().all(|s| s.status == Status::Passed));
    assert!(o.report().diagnostics.is_empty());
}

#[tokio::test]
async fn fresh_enforcement_simulation_is_counted() {
    let o = observer();
    let mut pipe = invocation().client().invoke_pipeline();
    pipe.steps.enforce_simulation = Stage::new(
        async_step(|_: steps::EnforceSimulationInput| async {
            let mut response = simulation();
            response["minResourceFee"] = "200".into();
            parse_simulation(response)
        })
        .named(steps::ENFORCE_SIMULATION_STEP_ID),
    );
    o.attach(&mut pipe, &Default::default());
    pipe.run(config().operation(call())).await.unwrap();
    let rows = o.report().records;
    let profiles = &rows[0].execution.as_ref().unwrap().simulations;
    assert_eq!(profiles.len(), 2);
    assert_eq!(profiles[1].stage, "enforce-simulation");
    assert_eq!(profiles[1].min_resource_fee.as_deref(), Some("200"));
}

#[tokio::test]
async fn classic_pipeline_records_transfer_and_charged_fee() {
    let o = observer();
    let mut asset = transfer_rpc().client().native_xlm();
    o.attach(&mut asset, &Default::default());
    let outcome = asset
        .transfer(AccountId::default(), "1", config())
        .await
        .unwrap();
    let rows = o.report().records;
    let exec = rows[0].execution.as_ref().unwrap();
    assert_eq!(rows[0].name, "classic payment");
    assert_eq!(exec.hash.as_ref(), Some(&outcome.submission.hash));
    assert_eq!(exec.kind, ExecutionKind::Classic);
    assert_eq!(exec.chain, ChainStatus::ConfirmedSuccess);
    assert_eq!(exec.operations, ["payment"]);
    assert!(exec.simulations.is_empty());
    assert_eq!(exec.fee_charged.as_deref(), Some("125"));
    assert_eq!(rows[0].data.as_ref().unwrap()["result"]["ledger"], 411);
}

#[tokio::test]
async fn failed_chain_response_is_distinct_from_pipeline_error() {
    let o = observer();
    let mut client=Rpc::new([pending(),json!({"status":"FAILED","resultXdr":encoded(&TransactionResult::default()),"resultMetaXdr":encoded(&meta(None))})]).client();
    o.attach(&mut client, &Default::default());
    let result = client.classic(config().operation(payment())).await;
    assert!(result.unwrap_err().is(STX_010));
    let rows = o.report().records;
    let exec = rows[0].execution.as_ref().unwrap();
    assert_eq!(exec.chain, ChainStatus::ConfirmedFailed);
    assert!(exec.hash.is_some());
    assert_eq!(exec.fee_charged.as_deref(), Some("0"));
    assert!(exec.events.is_some());
    assert_eq!(rows[0].status, Status::Failed);
}

#[tokio::test]
async fn fee_bump_wrapper_has_its_own_custom_pipeline() {
    let o = observer();
    let mut c = Rpc::default().client();
    o.attach(
        &mut c,
        &ObservationOptions {
            network: Some("Private".into()),
            ..Default::default()
        },
    );
    let fee = FeeBumpPlugin::signed_by(&LocalSigner::from_seed([8; 32]), 200);
    let value = fee.wrap(&c, tx()).await.unwrap();
    assert!(matches!(value, TransactionEnvelope::TxFeeBump(_)));
    let rows = o.report().records;
    assert_eq!(rows[0].name, "custom transaction");
    let e = rows[0].execution.as_ref().unwrap();
    assert_eq!(e.kind, ExecutionKind::Custom);
    assert_eq!(e.network.as_deref(), Some("Private"));
    assert_eq!(e.stages.len(), 6);
}

#[tokio::test]
async fn rejected_simulation_keeps_diagnostics_and_failure() {
    let event = DiagnosticEvent {
        in_successful_contract_call: false,
        ..Default::default()
    };
    let o = observer();
    let mut client =
        Rpc::new([json!({"error":"simulation failed","events":[encoded(&event)]})]).client();
    o.attach(&mut client, &Default::default());
    let err = client.read(call()).await.unwrap_err();
    assert!(err.code.starts_with("SIM_"));
    let report = o.report();
    let exec = report.records[0].execution.as_ref().unwrap();
    assert_eq!(
        exec.simulations[0]
            .events
            .as_ref()
            .unwrap()
            .diagnostic_count,
        1
    );
    assert_eq!(exec.stages[3].status, Status::Failed);
    assert_eq!(exec.stages[3].error.as_ref().unwrap()["code"], err.code);
    assert_eq!(report.records[0].error.as_ref().unwrap()["code"], err.code);
}

#[tokio::test]
async fn mutates_existing_pipeline_in_place_only_once() {
    let o = observer();
    let mut p = Rpc::new([simulation()]).client().read_pipeline();
    let address = std::ptr::from_ref(&p);
    assert_eq!(
        address,
        std::ptr::from_ref(o.attach(&mut p, &Default::default()))
    );
    o.attach(&mut p, &Default::default());
    let result = p.run(call().into()).await.unwrap();
    assert_eq!(result, ScVal::U32(9));
    assert_eq!(o.report().records.len(), 1);
}

#[tokio::test]
async fn attaches_to_contract_and_captures_method() {
    let o = observer();
    let mut contract = Rpc::new([simulation()])
        .client()
        .contract(ContractId(Hash([7; 32])));
    o.attach(&mut contract, &Default::default());
    assert_eq!(
        contract.read_raw("answer", vec![]).await.unwrap(),
        ScVal::U32(9)
    );
    assert_eq!(o.report().records[0].name, "read answer");
}

#[tokio::test]
async fn token_wrapper_uses_original_call() {
    let o = observer();
    let mut token = Rpc::new([simulation()])
        .client()
        .token(ContractId(Hash([3; 32])));
    o.attach(&mut token, &Default::default());
    assert_eq!(token.decimals().await.unwrap(), 9);
    assert_eq!(o.report().records[0].name, "read decimals");
}

#[tokio::test]
async fn sac_wrapper_is_observable() {
    let o = observer();
    let mut token = Rpc::new([simulation()])
        .client()
        .native_xlm()
        .to_contract()
        .unwrap();
    o.attach(&mut token, &Default::default());
    assert_eq!(token.decimals().await.unwrap(), 9);
    assert_eq!(o.report().records[0].name, "read decimals");
}

#[test]
fn client_construction_errors_remain_identical() {
    let o = observer();
    let err = o
        .create(&Default::default(), || Err::<Client, _>(plugin_failure()))
        .err()
        .unwrap();
    assert!(err.is(GEN_000));
    assert_eq!(o.report().records[0].status, Status::Failed);
}

#[tokio::test]
async fn recovery_keeps_prior_error_on_stage_only() {
    let o = observer();
    let mut p = Rpc::new([json!({"error":"no results"})])
        .client()
        .read_pipeline();
    p.steps.simulate_transaction =
        Stage::new(steps::simulate_transaction().with_plugin(
            plugin().recover(|_: ColibriError| parse_simulation(simulation()).unwrap()),
        ));
    o.attach(&mut p, &Default::default());
    assert_eq!(p.run(call().into()).await.unwrap(), ScVal::U32(9));
    let rows = o.report().records;
    let stage = &rows[0].execution.as_ref().unwrap().stages[3];
    assert_eq!(stage.status, Status::Passed);
    assert_eq!(stage.error.as_ref().unwrap()["recovered"], true);
    assert!(rows[0].error.is_none());
}

#[tokio::test]
async fn summary_does_not_turn_an_error_into_success() {
    let o = TestRecorder::new(RecorderOptions {
        capture: CaptureLevel::Summary,
        ..configured()
    })
    .unwrap()
    .observer("x");
    let mut client = Rpc::new([json!({"error":"failed"})]).client();
    o.attach(&mut client, &Default::default());
    assert!(client.read(call()).await.is_err());
    let rows = o.report().records;
    assert!(rows[0].error.is_none());
    assert_eq!(rows[0].status, Status::Failed);
    let stage = &rows[0].execution.as_ref().unwrap().stages[3];
    assert!(stage.error.is_none());
    assert!(stage.input.is_none());
}

#[tokio::test]
async fn summary_does_not_store_return_value() {
    let o = TestRecorder::new(RecorderOptions {
        capture: CaptureLevel::Summary,
        ..configured()
    })
    .unwrap()
    .observer("x");
    let mut client = Rpc::new([simulation()]).client();
    o.attach(&mut client, &Default::default());
    assert_eq!(client.read(call()).await.unwrap(), ScVal::U32(9));
    assert!(o.report().records[0].data.is_none());
}

#[tokio::test]
async fn overlapping_public_queries_keep_their_own_attribution() {
    let o = observer();
    let mut c = Rpc::new([simulation(), simulation()]).client();
    o.attach(&mut c, &Default::default());
    let (a, b) = tokio::join!(o.test("one", c.read(call())), o.test("two", c.read(call())));
    assert_eq!(a.unwrap(), b.unwrap());
    let rows = o.report().records;
    let one = rows.iter().find(|r| r.name == "one").unwrap();
    let two = rows.iter().find(|r| r.name == "two").unwrap();
    assert!(rows.iter().any(|r| r.test_id.as_ref() == Some(&one.id)));
    assert!(rows.iter().any(|r| r.test_id.as_ref() == Some(&two.id)));
}

#[tokio::test]
async fn broken_sanitizer_cannot_break_pipeline_registration() {
    let opts = RecorderOptions {
        sanitize: Some(Arc::new(|_| panic!("bad sanitizer"))),
        ..configured()
    };
    let o = TestRecorder::new(opts).unwrap().observer("suite");
    let mut c = Rpc::new([simulation()]).client();
    o.attach(&mut c, &Default::default());
    assert_eq!(c.read(call()).await.unwrap(), ScVal::U32(9));
    assert!(!o.report().diagnostics.is_empty());
    assert_eq!(o.report().records[0].status, Status::Passed);
}

#[tokio::test]
async fn dropping_a_pending_pipeline_is_unknown() {
    let o = observer();
    let mut pipe = Rpc::default().client().read_pipeline();
    pipe.steps.simulate_transaction = Stage::new(
        async_step(|_: SimulateTransactionInput| async {
            std::future::pending::<Result<Simulation>>().await
        })
        .named("waiting"),
    );
    o.attach(&mut pipe, &Default::default());
    {
        let mut future = std::pin::pin!(pipe.run(call().into()));
        assert!(futures::poll!(future.as_mut()).is_pending());
    }
    let rows = o.report().records;
    assert_eq!(rows[0].status, Status::Unknown);
    assert_eq!(
        rows[0]
            .execution
            .as_ref()
            .unwrap()
            .stages
            .last()
            .unwrap()
            .status,
        Status::Unknown
    );
}

#[test]
fn overlapping_context_cannot_mix_stages() {
    let o = observer();
    let listener = o.listener(&Default::default());
    let ctx = Rpc::default().client().read_pipeline().context();
    let start = event(&ctx, None, Observation::Started(&()));
    listener.observe(start);
    listener.observe(start);
    listener.observe(event(&ctx, Some("ambiguous"), Observation::Started(&())));
    listener.observe(event(&ctx, None, Observation::Succeeded(&())));
    listener.observe(event(&ctx, None, Observation::Succeeded(&())));
    let report = o.report();
    assert_eq!(report.records.len(), 2);
    assert_eq!(report.records[0].status, Status::Unknown);
    assert_eq!(report.records[1].status, Status::Unknown);
    assert!(
        report.records[0]
            .execution
            .as_ref()
            .unwrap()
            .stages
            .is_empty()
    );
    assert!(report.diagnostics[0].contains("Overlapping"));
}

#[test]
fn orphan_stage_gets_a_diagnostic() {
    let o = observer();
    let listener = o.listener(&Default::default());
    let ctx = Rpc::default().client().read_pipeline().context();
    listener.observe(event(&ctx, Some("missing"), Observation::Started(&())));
    assert!(o.report().records.is_empty());
    assert_eq!(o.report().diagnostics.len(), 1);
}

#[test]
fn end_without_start_is_not_a_success() {
    let o = observer();
    let listener = o.listener(&Default::default());
    let ctx = Rpc::default().client().read_pipeline().context();
    listener.observe(event(&ctx, None, Observation::Started(&())));
    listener.observe(event(&ctx, Some("orphan"), Observation::Succeeded(&())));
    assert_eq!(o.report().diagnostics, ["Unmatched stage completion."]);
}

#[test]
fn repeated_stage_end_is_diagnosed() {
    let o = observer();
    let listener = o.listener(&Default::default());
    let ctx = Rpc::default().client().read_pipeline().context();
    listener.observe(event(&ctx, None, Observation::Started(&())));
    listener.observe(event(&ctx, Some("a"), Observation::Started(&())));
    let end = event(&ctx, Some("a"), Observation::Succeeded(&()));
    listener.observe(end);
    listener.observe(end);
    assert_eq!(o.report().diagnostics, ["Unmatched stage completion."]);
}

#[test]
fn different_stage_end_is_diagnosed() {
    let o = observer();
    let listener = o.listener(&Default::default());
    let ctx = Rpc::default().client().read_pipeline().context();
    listener.observe(event(&ctx, None, Observation::Started(&())));
    listener.observe(event(&ctx, Some("a"), Observation::Started(&())));
    listener.observe(event(&ctx, Some("b"), Observation::Succeeded(&())));
    assert_eq!(o.report().diagnostics, ["Unmatched stage completion."]);
}

#[test]
fn non_domain_errors_preserve_trace_status() {
    let o = observer();
    let listener = o.listener(&Default::default());
    let ctx = Rpc::default().client().read_pipeline().context();
    let error = ConveeError {
        cause: None,
        trace: vec![],
        cleanup: vec![],
    };
    listener.observe(event(&ctx, None, Observation::Started(&())));
    listener.observe(event(&ctx, Some("runtime"), Observation::Started(&())));
    listener.observe(event(&ctx, Some("runtime"), Observation::Failed(&error)));
    listener.observe(event(&ctx, None, Observation::Failed(&error)));
    let rows = o.report().records;
    assert_eq!(rows[0].status, Status::Failed);
    assert!(rows[0].error.as_ref().unwrap()["message"].is_string());
}

#[test]
fn reentrant_sanitizer_is_diagnosed_without_deadlock() {
    use std::sync::{OnceLock, Weak};
    let ctx = Rpc::default().client().read_pipeline().context();
    let listener = Arc::new(OnceLock::<Weak<dyn PipelineObserver>>::new());
    let handle = listener.clone();
    let context = ctx.clone();
    let o = TestRecorder::new(RecorderOptions {
        sanitize: Some(Arc::new(move |value| {
            if value.is_array() {
                handle.get().unwrap().upgrade().unwrap().observe(event(
                    &context,
                    Some("nested"),
                    Observation::Started(&()),
                ));
            }
            Ok(value)
        })),
        ..configured()
    })
    .unwrap()
    .observer("one");
    let l = o.listener(&Default::default());
    assert!(listener.set(Arc::downgrade(&l)).is_ok());
    l.observe(event(&ctx, None, Observation::Started(&())));
    l.observe(event(
        &ctx,
        Some("outer"),
        Observation::Started(&ReadFromContractInput::from(call())),
    ));
    l.observe(event(&ctx, Some("outer"), Observation::Succeeded(&())));
    l.observe(event(&ctx, None, Observation::Succeeded(&())));
    assert_eq!(
        o.report().diagnostics,
        ["Overlapping observation on the same Convee context."]
    );
    assert_eq!(o.report().records[0].status, Status::Passed);
}

#[tokio::test]
async fn upload_parameters_reveal_no_bytecode() {
    let mut c = Rpc::new([simulation()]).client();
    let o = observer();
    o.attach(&mut c, &Default::default());
    let op = Operation {
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            host_function: HostFunction::UploadContractWasm(vec![1, 2, 3].try_into().unwrap()),
            ..Default::default()
        }),
        ..Default::default()
    };
    c.read(op).await.unwrap();
    let rows = o.report().records;
    let params = &rows[0].data.as_ref().unwrap()["input"]["parameters"][0];
    assert_eq!(params["hostFunction"], "hostFunctionTypeUploadContractWasm");
    assert_eq!(params.as_object().unwrap().len(), 2);
}
