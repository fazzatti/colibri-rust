use super::*;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
#[derive(Default)]
struct Trace(Mutex<Vec<(String, String)>>);
impl PipelineObserver for Trace {
    fn id(&self) -> &str {
        "trace"
    }
    fn observe(&self, event: PipelineEvent<'_>) {
        let name = event.stage.unwrap_or(event.context.state().pipeline);
        let status = match event.observation {
            Observation::Started(_) => "start",
            Observation::Succeeded(_) => "pass",
            Observation::Failed(_) => "fail",
            Observation::Cancelled => "cancel",
        };
        self.0.lock().unwrap().push((name.into(), status.into()));
    }
}
struct Panicking;
impl PipelineObserver for Panicking {
    fn id(&self) -> &str {
        "broken"
    }
    fn observe(&self, _: PipelineEvent<'_>) {
        panic!("test observer failure")
    }
}

#[tokio::test]
async fn duplicate_attachment_delivers_a_single_frame_per_stage() {
    let trace = Arc::new(Trace::default());
    let mut client = Rpc::new([recorded()]).client();
    client.observe(trace.clone());
    let mut pipeline = client.read_pipeline();
    pipeline.observe(trace.clone());
    assert_eq!(pipeline.run(read()).await.unwrap(), ScVal::U32(50));
    let log = trace.0.lock().unwrap();
    assert_eq!(log.len(), 12);
    assert_eq!(log[0], (pipeline.id().into(), "start".into()));
    assert_eq!(log[1], ("read-from-contract-input".into(), "start".into()));
    assert_eq!(log[11], (pipeline.id().into(), "pass".into()));
}

#[tokio::test]
async fn observer_failure_cannot_recover_error_or_skip_other_observers() {
    let trace = Arc::new(Trace::default());
    let mut pipeline = Rpc::new([json!({"error":"failed"})])
        .client()
        .read_pipeline();
    pipeline.observe(Arc::new(Panicking));
    pipeline.observe(trace.clone());
    let error = pipeline.run(read()).await.unwrap_err();
    assert!(error.code.starts_with("SIM_"));
    assert_eq!(trace.0.lock().unwrap().last().unwrap().1, "fail");
}

#[tokio::test]
async fn cancelled_future_closes_pending_stage_and_root() {
    let trace = Arc::new(Trace::default());
    let mut pipeline = Rpc::default().client().read_pipeline();
    pipeline.observe(trace.clone());
    pipeline.steps.simulate_transaction = Stage::new(
        async_step(|_: SimulateTransactionInput| async {
            std::future::pending::<stellar_colibri::Result<Simulation>>().await
        })
        .named("blocked"),
    );
    assert!(
        tokio::time::timeout(Duration::from_millis(10), pipeline.run(read()))
            .await
            .is_err()
    );
    let log = trace.0.lock().unwrap();
    assert!(log.contains(&("blocked".into(), "cancel".into())));
    assert!(log.contains(&(pipeline.id().into(), "cancel".into())));
}
struct TraceWithInputs;
impl PipelineObserver for TraceWithInputs {
    fn id(&self) -> &str {
        "with-inputs"
    }
    fn capture_inputs(&self) -> bool {
        true
    }
    fn observe(&self, _: PipelineEvent<'_>) {}
}

#[tokio::test]
async fn explicitly_requested_capture_retains_effective_inputs() {
    let mut pipeline = Rpc::new([recorded()]).client().read_pipeline();
    pipeline.observe(Arc::new(TraceWithInputs));
    let context = pipeline.context();
    pipeline.run_with(&context, read()).await.unwrap();
    assert!(
        context
            .get(SIMULATE_TRANSACTION_STEP_ID)
            .unwrap()
            .input::<SimulateTransactionInput>()
            .is_some()
    );
}
