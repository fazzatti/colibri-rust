//! Match Convee's original hook order under recovery and both kinds of failure.
use super::*;
use std::sync::{Arc, Mutex};
use stellar_colibri::Result;
use stellar_colibri::convee::plugin::{Inspect, Map, Plugin};

fn oracle(name: &str) -> Value {
    let mut cases: Value = serde_json::from_str(include_str!("extensions.json")).unwrap();
    cases[name].take()
}
fn unsigned() -> BuildTransactionInput {
    BuildTransactionInput {
        transaction: cfg().operation(payment()).builder(),
        rpc: None,
    }
}
fn no_operations() -> BuildTransactionInput {
    BuildTransactionInput {
        transaction: cfg().operations([]).builder(),
        rpc: None,
    }
}
fn context() -> PipelineContext {
    Rpc::default().client().classic_pipeline().context()
}

#[derive(Clone, Default)]
struct Hooks(Arc<Mutex<Vec<String>>>);
impl Hooks {
    fn records(&self) -> Value {
        json!(*self.0.lock().unwrap())
    }
    fn mark(&self, label: &'static str) -> impl Fn() + Clone + use<> {
        let log = self.clone();
        move || log.0.lock().unwrap().push(label.into())
    }
    fn inspect<T>(&self, label: &'static str) -> impl Fn(&T) + Clone + use<T> {
        let record = self.mark(label);
        move |_| record()
    }
    fn propagate(
        &self,
        label: &'static str,
    ) -> impl Fn(ColibriError) -> Result<TransactionEnvelope> + Clone + use<> {
        let mark = self.mark(label);
        move |error| {
            mark();
            Err(error)
        }
    }
    #[allow(clippy::type_complexity)]
    fn second(
        &self,
    ) -> Plugin<
        Inspect<impl Fn(&BuildTransactionInput) + Clone + use<>>,
        Inspect<impl Fn(&TransactionEnvelope) + Clone + use<>>,
        Map<impl Fn(ColibriError) -> Result<TransactionEnvelope> + Clone + use<>>,
        Map<impl Fn() + Clone + use<>>,
    > {
        plugin()
            .named("two")
            .inspect_input(self.inspect("two:in"))
            .inspect_output(self.inspect("two:out"))
            .on_error(self.propagate("two:error"))
            .on_finally(self.mark("two:finally"))
    }
}

#[tokio::test]
async fn success_visits_each_input_output_and_finalizer_in_registration_order() {
    let log = Hooks::default();
    let first = plugin()
        .named("one")
        .inspect_input(log.inspect("one:in"))
        .inspect_output(log.inspect("one:out"))
        .on_error(log.propagate("one:error"))
        .on_finally(log.mark("one:finally"));
    let build = steps::build_transaction()
        .with_plugin(first)
        .with_plugin(log.second());
    let tx = build(unsigned()).await.unwrap();
    assert_eq!(
        json!({"hooks":log.records(),"ok":true,"envelope":text(&tx)}),
        oracle("success")
    );
}

#[tokio::test]
async fn invalid_input_to_the_body_visits_both_error_handlers_and_both_finalizers() {
    let log = Hooks::default();
    let first = plugin()
        .named("one")
        .inspect_input(log.inspect("one:in"))
        .inspect_output(log.inspect("one:out"))
        .on_error(log.propagate("one:error"))
        .on_finally(log.mark("one:finally"));
    let build = steps::build_transaction()
        .with_plugin(first)
        .with_plugin(log.second());
    let failure = build(no_operations()).await.unwrap_err();
    assert_eq!(
        json!({"hooks":log.records(),"ok":false,"code":failure.domain().unwrap().code}),
        oracle("invalid")
    );
}

#[tokio::test]
async fn recovery_resumes_output_processing_and_skips_remaining_error_handlers() {
    let log = Hooks::default();
    let recovering = log.mark("one:error");
    let replacement = unsigned().transaction.build().unwrap();
    let first = plugin()
        .named("one")
        .inspect_input(log.inspect("one:in"))
        .inspect_output(log.inspect("one:out"))
        .on_error(move |_: ColibriError| {
            recovering();
            Ok::<_, ColibriError>(replacement.clone())
        })
        .on_finally(log.mark("one:finally"));
    let build = steps::build_transaction()
        .with_plugin(first)
        .with_plugin(log.second());
    let tx = build(no_operations()).await.unwrap();
    assert_eq!(
        json!({"hooks":log.records(),"ok":true,"envelope":text(&tx)}),
        oracle("recovery")
    );
}

#[tokio::test]
async fn input_gate_skips_later_inputs_and_body_but_preserves_finalization() {
    let log = Hooks::default();
    let gate = log.mark("one:in");
    let first = plugin()
        .named("one")
        .try_input(move |_: BuildTransactionInput| {
            gate();
            Err::<BuildTransactionInput, _>(GEN_000.error("denied"))
        })
        .inspect_output(log.inspect("one:out"))
        .on_error(log.propagate("one:error"))
        .on_finally(log.mark("one:finally"));
    let build = Stage::new(
        steps::build_transaction()
            .with_plugin(first)
            .with_plugin(log.second()),
    );
    let failure = build.run_with(&context(), unsigned()).await.unwrap_err();
    assert_eq!(failure.domain().unwrap().message, "denied");
    assert_eq!(json!({"hooks":log.records(),"ok":false}), oracle("gate"));
}

#[tokio::test]
async fn failed_cleanup_still_runs_the_second_finalizer() {
    let log = Hooks::default();
    let cleanup = log.mark("one:finally");
    let first = plugin()
        .named("one")
        .inspect_input(log.inspect("one:in"))
        .inspect_output(log.inspect("one:out"))
        .on_error(log.propagate("one:error"))
        .try_finally(move |_: PipelineContext| {
            cleanup();
            Err(GEN_000.error("cleanup"))
        });
    let build = Stage::new(
        steps::build_transaction()
            .with_plugin(first)
            .with_plugin(log.second()),
    );
    let failure = build.run_with(&context(), unsigned()).await.unwrap_err();
    assert_eq!(failure.cleanup.len(), 1);
    assert_eq!(json!({"hooks":log.records(),"ok":false}), oracle("cleanup"));
}

#[tokio::test]
async fn invalid_transaction_and_cleanup_failure_preserve_both_diagnostics() {
    let log = Hooks::default();
    let cleanup = log.mark("one:finally");
    let first = plugin()
        .named("one")
        .inspect_input(log.inspect("one:in"))
        .inspect_output(log.inspect("one:out"))
        .on_error(log.propagate("one:error"))
        .try_finally(move |_: PipelineContext| {
            cleanup();
            Err(GEN_000.error("cleanup"))
        });
    let build = Stage::new(
        steps::build_transaction()
            .with_plugin(first)
            .with_plugin(log.second()),
    );
    let failure = build
        .run_with(&context(), no_operations())
        .await
        .unwrap_err();
    assert!(failure.domain().unwrap().is(BTX_010));
    assert_eq!(failure.cleanup.len(), 1);
    assert_eq!(
        json!({"hooks":log.records(),"ok":false}),
        oracle("invalidWithCleanup")
    );
}
