use super::*;
use std::sync::{Arc, Mutex};
use stellar_colibri::{
    Result,
    convee::{Cause, ConveeError, Either},
    signer::signatures,
    values,
};

#[derive(Clone, Default)]
struct Observer(Arc<Mutex<Vec<(u64, &'static str)>>>);
#[async_trait]
impl TransactionPlugin for Observer {
    fn id(&self) -> &str {
        "observer"
    }
    async fn input(
        &self,
        mut i: TransactionInput,
        ctx: &PipelineContext,
    ) -> Result<TransactionInput> {
        self.0.lock().unwrap().push((ctx.run_id(), "input"));
        i.config.memo = Memo::Id(ctx.run_id());
        Ok(i)
    }
    async fn before_send(
        &self,
        input: SendTransactionInput,
        ctx: &PipelineContext,
    ) -> Result<SendTransactionInput> {
        self.0.lock().unwrap().push((ctx.run_id(), "send"));
        assert!(!signatures(&input.transaction).is_empty());
        Ok(input)
    }
    async fn finally(&self, ctx: &PipelineContext) -> Result<()> {
        self.0.lock().unwrap().push((ctx.run_id(), "finally"));
        Ok(())
    }
}
struct RejectInput;
#[async_trait]
impl TransactionPlugin for RejectInput {
    fn id(&self) -> &str {
        "reject-input"
    }
    async fn input(&self, _: TransactionInput, _: &PipelineContext) -> Result<TransactionInput> {
        Err(BTX_012.failure())
    }
}
struct RejectSend;
#[async_trait]
impl TransactionPlugin for RejectSend {
    fn id(&self) -> &str {
        "reject-send"
    }
    async fn before_send(
        &self,
        _: SendTransactionInput,
        _: &PipelineContext,
    ) -> Result<SendTransactionInput> {
        Err(PLG_SEP29_004.failure())
    }
}
struct CleanupFailure;
#[async_trait]
impl TransactionPlugin for CleanupFailure {
    fn id(&self) -> &str {
        "cleanup-failure"
    }
    async fn finally(&self, _: &PipelineContext) -> Result<()> {
        Err(GEN_000.error("failed to release"))
    }
}
fn extra(source: AccountId) -> Operation {
    Operation {
        source_account: Some(source.into()),
        ..payment()
    }
}

#[tokio::test]
async fn native_step_is_immutable_after_decoration_and_removal() {
    let build = steps::build_transaction();
    let input = BuildTransactionInput {
        transaction: cfg().operation(payment()).builder(),
        rpc: None,
    };
    let expected = build(input.clone()).await.unwrap();
    let calls = Arc::new(Mutex::new(0));
    let log = calls.clone();
    let decorated = build.with_plugin(plugin().named("observe-build").inspect_output(
        move |_: &TransactionEnvelope| {
            *log.lock().unwrap() += 1;
        },
    ));
    assert_eq!(decorated(input.clone()).await.unwrap(), expected);
    assert_eq!(
        decorated.without_plugin("observe-build")(input.clone())
            .await
            .unwrap(),
        expected
    );
    assert_eq!(build(input).await.unwrap(), expected);
    assert_eq!(*calls.lock().unwrap(), 1);
}

#[tokio::test]
async fn independent_runs_preserve_all_requirements() {
    let rpc = Rpc::new([pending(), confirmed(), pending(), confirmed()]);
    let p = rpc
        .client()
        .classic_pipeline()
        .with_plugin(Observer::default());
    let a = p.context();
    let b = p.context();
    assert_ne!(a.run_id(), b.run_id());
    let alice = LocalSigner::from_seed([11; 32]);
    let bob = LocalSigner::from_seed([12; 32]);
    let input_a = cfg()
        .with_signers(Signers::from(signer()).with_keypair(alice.clone()))
        .operation(extra(alice.public_key()));
    let input_b = cfg()
        .with_signers(Signers::from(signer()).with_keypair(bob.clone()))
        .operation(extra(bob.public_key()));
    let (left, right) = tokio::join!(p.run_with(&a, input_a), p.run_with(&b, input_b));
    left.unwrap();
    right.unwrap();
    let req_a: Vec<EnvelopeRequirement> =
        required(&a, ENVELOPE_SIGNING_REQUIREMENTS_STEP_ID).unwrap();
    let req_b: Vec<EnvelopeRequirement> =
        required(&b, ENVELOPE_SIGNING_REQUIREMENTS_STEP_ID).unwrap();
    assert_eq!(req_a.len(), 2);
    assert_eq!(req_b.len(), 2);
    assert_eq!(req_a[1].address, alice.public_key());
    assert_eq!(req_b[1].address, bob.public_key());
    assert_eq!(
        required::<TransactionInput>(&a, CLASSIC_TRANSACTION_INPUT_STEP_ID)
            .unwrap()
            .config
            .memo,
        Memo::Id(a.run_id())
    );
    assert_eq!(
        required::<TransactionInput>(&b, CLASSIC_TRANSACTION_INPUT_STEP_ID)
            .unwrap()
            .config
            .memo,
        Memo::Id(b.run_id())
    );
}

#[tokio::test]
async fn signing_error_keeps_domain_identity() {
    let observed = Arc::new(Mutex::new(None));
    let log = observed.clone();
    let step = steps::sign_envelope().with_plugin(plugin().on_error(move |e: ColibriError| {
        *log.lock().unwrap() = Some(e.code.clone());
        Err::<TransactionEnvelope, _>(e)
    }));
    let mut input = SignEnvelopeInput {
        transaction: tx(),
        requirements: stellar_colibri::processes::envelope_signing_requirements(&tx()),
        signers: Default::default(),
        passphrase: TESTNET.into(),
    };
    let error = step(input.clone()).await.unwrap_err();
    assert!(error.domain().unwrap().is(SEN_002));
    assert_eq!(observed.lock().unwrap().as_deref(), Some("SEN_002"));
    input.signers = signer().into();
    assert_eq!(signatures(&step(input).await.unwrap()).len(), 1)
}

#[tokio::test]
async fn immutable_registrations_and_order() {
    let client: Client = Rpc::new([pending(), confirmed()]).client();
    let obs = Observer::default();
    let p = client.classic_pipeline();
    let d = p
        .with_plugin(obs.clone())
        .with_plugin(RejectSend)
        .without_plugin("reject-send");
    assert_eq!(d.plugins().next().unwrap().id(), "observer");
    assert_eq!(p.plugins().count(), 0);
    let ctx = d.context();
    let id = ctx.run_id();
    d.run_with(&ctx, cfg().operation(payment())).await.unwrap();
    assert_eq!(
        *obs.0.lock().unwrap(),
        [(id, "input"), (id, "send"), (id, "finally")]
    );
}

#[tokio::test]
async fn failed_input_still_finalizes() {
    let obs = Observer::default();
    let rpc = Rpc::default();
    let p = rpc
        .client()
        .classic_pipeline()
        .with_plugin(obs.clone())
        .with_plugin(RejectInput);
    let err = p.run(cfg().operation(payment())).await.unwrap_err();
    assert!(err.is(BTX_012));
    assert!(rpc.called().is_empty());
    assert_eq!(obs.0.lock().unwrap()[1].1, "finally")
}

#[tokio::test]
async fn failed_send_hook_still_finalizes() {
    let obs = Observer::default();
    let rpc = Rpc::default();
    let p = rpc
        .client()
        .classic_pipeline()
        .with_plugin(obs.clone())
        .with_plugin(RejectSend);
    let err = p.run(cfg().operation(payment())).await.unwrap_err();
    assert!(err.is(PLG_SEP29_004));
    assert!(rpc.called().is_empty());
    assert_eq!(obs.0.lock().unwrap()[2].1, "finally")
}

#[tokio::test]
async fn cleanup_failure_retains_primary_and_runs_remaining_finalizers() {
    let obs = Observer::default();
    let p = Rpc::default()
        .client()
        .classic_pipeline()
        .with_plugin(CleanupFailure)
        .with_plugin(obs.clone())
        .with_plugin(RejectInput);
    let err = p
        .run_with(&p.context(), cfg().operation(payment()))
        .await
        .unwrap_err();
    assert!(err.domain().unwrap().is(BTX_012));
    assert_eq!(err.cleanup.len(), 1);
    assert!(domain_error(err).is(GEN_000));
    assert_eq!(obs.0.lock().unwrap()[1].1, "finally")
}

#[tokio::test]
async fn cleanup_only_failure() {
    let p = Rpc::new([recorded()])
        .client()
        .read_pipeline()
        .with_plugin(CleanupFailure);
    let err = p.run(read()).await.unwrap_err();
    assert!(err.is(GEN_000))
}

#[tokio::test]
async fn matcher_maps_only_contract_simulation_failures() {
    let event = DiagnosticEvent {
        event: ContractEvent {
            contract_id: Some(ContractId(Hash([1; 32]))),
            type_: ContractEventType::Diagnostic,
            body: ContractEventBody::V0(ContractEventV0 {
                topics: vec![
                    values::symbol("error").unwrap(),
                    ScVal::Error(ScError::Contract(12)),
                ]
                .try_into()
                .unwrap(),
                data: ScVal::Void,
            }),
            ..Default::default()
        },
        ..Default::default()
    };
    let root = DiagnosticEvent {
        event: ContractEvent {
            contract_id: None,
            type_: ContractEventType::Diagnostic,
            body: ContractEventBody::V0(ContractEventV0 {
                topics: vec![
                    values::symbol("fn_call").unwrap(),
                    values::bytes([1; 32]).unwrap(),
                    values::symbol("trade").unwrap(),
                ]
                .try_into()
                .unwrap(),
                data: ScVal::Void,
            }),
            ..Default::default()
        },
        ..Default::default()
    };
    let rpc =
        Rpc::new([json!({"error":"Error(Contract, #12)","events":[text(&root),text(&event)]})]);
    let matcher =
        ContractErrorMatcher::new([(12, KnownContractError::new("invalid order"))].into());
    let p = rpc
        .client()
        .read_pipeline()
        .with_plugin(Observer::default())
        .with_plugin(matcher);
    assert_eq!(
        p.plugins().last().unwrap().id(),
        CONTRACT_ERROR_MATCHER_PLUGIN_ID
    );
    let err = p.run(read()).await.unwrap_err();
    assert!(err.is(PLG_SIM_CEM_001));
    assert_eq!(err.message, "Contract error: invalid order")
}

#[tokio::test]
async fn wraps_fee_bump_independently() {
    let input = WrapFeeBumpInput {
        transaction: tx(),
        fee_source: signer().public_key().into(),
        base_fee: 150,
    };
    let envelope = steps::wrap_fee_bump()(input).await.unwrap();
    assert!(tx::is_fee_bump(&envelope));
    assert_eq!(tx::total_fee(&envelope), 300)
}

#[test]
fn collapsed_alternatives_preserve_cause() {
    let err = ConveeError {
        cause: Some(Cause::Domain(Either::<ColibriError, ColibriError>::Right(
            SEN_002.failure(),
        ))),
        cleanup: vec![],
        trace: vec![],
    };
    assert!(domain_error(err.map(StepError::into_colibri)).is(SEN_002))
}

#[tokio::test]
async fn unchanged_failure_through_fallible_hook() {
    let rpc = Rpc::new([json!({"status":"DUPLICATE"})]);
    let err = rpc
        .client()
        .classic_pipeline()
        .with_plugin(Observer::default())
        .run(cfg().operation(payment()))
        .await
        .unwrap_err();
    assert!(err.is(STX_005));
}
struct PanickingCleanup;
#[async_trait]
impl TransactionPlugin for PanickingCleanup {
    fn id(&self) -> &str {
        "panic-cleanup"
    }
    async fn finally(&self, _: &PipelineContext) -> Result<()> {
        panic!("private application diagnostic")
    }
}

#[tokio::test]
async fn later_cleanup_is_attempted_after_an_unwinding_plugin() {
    let observer = Observer::default();
    let p = Rpc::new([recorded()])
        .client()
        .read_pipeline()
        .with_plugin(PanickingCleanup)
        .with_plugin(observer.clone());
    let failure = p.run_with(&p.context(), read()).await.unwrap_err();
    assert!(failure.cause.is_none());
    let problems = failure.cleanup[0].cause::<TransactionCleanup>().unwrap();
    assert_eq!(problems.failures.len(), 1);
    assert!(problems.failures[0].1.is(GEN_000));
    assert_eq!(observer.0.lock().unwrap()[0].1, "finally");
    assert!(
        !failure.cleanup[0]
            .message
            .contains("private application diagnostic")
    );
}

#[tokio::test]
async fn retains_every_transaction_cleanup_error_even_if_the_input_gate_failed() {
    let observer = Observer::default();
    let p = Rpc::default()
        .client()
        .classic_pipeline()
        .with_plugin(CleanupFailure)
        .with_plugin(RejectInput)
        .with_plugin(observer.clone())
        .with_plugin(PanickingCleanup)
        .with_plugin(CleanupFailure);
    let failure = p
        .run_with(&p.context(), cfg().operation(payment()))
        .await
        .unwrap_err();
    assert!(failure.domain().unwrap().is(BTX_012));
    let problems = failure.cleanup[0].cause::<TransactionCleanup>().unwrap();
    assert_eq!(problems.failures.len(), 3);
    assert_eq!(problems.failures[0].0, 0);
    assert_eq!(problems.failures[0].1.message, "failed to release");
    assert_eq!(problems.failures[1].0, 3);
    assert_eq!(
        problems.failures[1].1.message,
        "Transaction plugin panicked during cleanup"
    );
    assert_eq!(problems.failures[2].0, 4);
    assert_eq!(problems.failures[2].1.message, "failed to release");
    assert_eq!(observer.0.lock().unwrap()[0].1, "finally");
    assert!(!failure.cleanup[0].message.contains("failed to release"));
}
