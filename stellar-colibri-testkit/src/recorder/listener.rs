//! Opt-in observation of existing public pipelines. No wrapper changes a
//! pipeline's steps or performs error recovery.
use super::runtime::{duration, lock};
use super::*;
use std::{any::Any, collections::HashMap, sync::Mutex, time::Instant};
use stellar_colibri::{
    Client, Contract, Sep41TokenContract, StellarAsset, StellarAssetContract,
    convee::ConveeError,
    pipelines::*,
    processes::{ClassicOutcome, FailedSimulation, FailedSubmission, Simulation, Submission},
    steps::{BuildTransactionInput, SendTransactionInput},
    wire,
    xdr::{DiagnosticEvent, Operation, ScVal, SorobanAuthorizationEntry, TransactionEnvelope},
};

/// Generated clients can implement this by forwarding to their contract.
pub trait Observable {
    /// Attach the same listener to every relevant internal pipeline.
    fn observe_pipelines(&mut self, observer: Arc<dyn PipelineObserver>);
}
impl Observable for Client {
    fn observe_pipelines(&mut self, observer: Arc<dyn PipelineObserver>) {
        self.observe(observer)
    }
}
impl<G: Graph> Observable for Pipeline<G> {
    fn observe_pipelines(&mut self, observer: Arc<dyn PipelineObserver>) {
        self.observe(observer)
    }
}
impl Observable for Contract {
    fn observe_pipelines(&mut self, observer: Arc<dyn PipelineObserver>) {
        self.read_pipe.observe(observer.clone());
        self.invoke_pipe.observe(observer);
    }
}
impl Observable for StellarAsset {
    fn observe_pipelines(&mut self, observer: Arc<dyn PipelineObserver>) {
        self.transaction_pipe.observe(observer);
    }
}
impl Observable for Sep41TokenContract {
    fn observe_pipelines(&mut self, observer: Arc<dyn PipelineObserver>) {
        self.read_pipe().observe(observer.clone());
        self.invoke_pipe().observe(observer);
    }
}
impl Observable for StellarAssetContract {
    fn observe_pipelines(&mut self, observer: Arc<dyn PipelineObserver>) {
        self.read_pipe().observe(observer.clone());
        self.invoke_pipe().observe(observer);
    }
}

impl TestObserver {
    /// Attach once per recorder, including to public wrappers around a contract.
    pub fn attach<'a, T: Observable>(
        &self,
        target: &'a mut T,
        options: &ObservationOptions,
    ) -> &'a mut T {
        target.observe_pipelines(self.listener(options));
        target
    }
    /// Construct a listener that attributes observed runs to this observer’s current
    /// scope.
    pub fn listener(&self, options: &ObservationOptions) -> Arc<dyn PipelineObserver> {
        Arc::new(Listener {
            test: self.clone(),
            options: options.clone(),
            roots: Mutex::new(HashMap::new()),
        })
    }
    /// Construct, then observe the very same client instance.
    pub fn create<T: Observable, E: std::fmt::Display>(
        &self,
        options: &ObservationOptions,
        factory: impl FnOnce() -> std::result::Result<T, E>,
    ) -> std::result::Result<T, E> {
        self.construct(options, factory).map(|mut value| {
            self.attach(&mut value, options);
            value
        })
    }
}

struct Listener {
    test: TestObserver,
    options: ObservationOptions,
    roots: Mutex<HashMap<u64, Vec<Slot>>>,
}
#[derive(Clone)]
struct Slot {
    invocation: Arc<Mutex<Invocation>>,
    ambiguous: bool,
}
struct Invocation {
    record: EvidenceRecord,
    started: Instant,
    stage_start: Instant,
}
fn kind(id: &str) -> ExecutionKind {
    match id {
        READ_FROM_CONTRACT_PIPELINE_ID => ExecutionKind::Read,
        INVOKE_CONTRACT_PIPELINE_ID => ExecutionKind::Invoke,
        CLASSIC_TRANSACTION_PIPELINE_ID => ExecutionKind::Classic,
        _ => ExecutionKind::Custom,
    }
}
fn operations(v: &dyn Any) -> Option<&[Operation]> {
    if let Some(data) = v.downcast_ref::<TransactionInput>() {
        Some(&data.operations)
    } else if let Some(data) = v.downcast_ref::<ReadFromContractInput>() {
        Some(&data.operations)
    } else {
        v.downcast_ref::<BuildTransactionInput>()
            .map(|b| b.transaction.operations.as_slice())
    }
}
fn submission(v: &dyn Any) -> Option<&Submission> {
    v.downcast_ref::<Submission>()
        .or_else(|| v.downcast_ref::<ClassicOutcome>().map(|c| &c.submission))
}
/// Only project known, serializable data. Never inspect signer or transport internals.
fn evidence(v: &dyn Any) -> Option<Value> {
    if let Some(s) = submission(v) {
        return Some(
            json!({"hash":s.hash,"ledger":s.ledger,"createdAt":s.created_at,"returnValue":s.return_value}),
        );
    }
    if let Some(value) = v.downcast_ref::<ScVal>() {
        return Some(json!(value));
    }
    if let Some(s) = v.downcast_ref::<Simulation>() {
        return Some(
            json!({"latestLedger":s.latest_ledger,"returnValue":s.return_value(),"needsRestore":s.needs_restore()}),
        );
    }
    if let Some(tx) = v.downcast_ref::<TransactionEnvelope>() {
        return Some(
            json!({"operations":stellar_colibri::transaction::operations(tx).len(),"feeBump":stellar_colibri::transaction::is_fee_bump(tx)}),
        );
    }
    operations(v).map(|ops| Value::Array(ops.iter().map(parameters).collect()))
}
fn parameters(op: &Operation) -> Value {
    use stellar_colibri::xdr::{HostFunction, OperationBody};
    match &op.body {
        OperationBody::InvokeHostFunction(host) => {
            let mut data = json!(OperationEvidence::from_operation(op));
            if let HostFunction::InvokeContract(call) = &host.host_function {
                data["args"] = json!(call.args);
            }
            data
        }
        _ => json!(op),
    }
}
fn problem(error: &ConveeError<ColibriError>) -> Value {
    match error.domain() {
        Some(e) => json!({"code":e.code,"message":e.message}),
        None => json!({"message":error.to_string()}),
    }
}
impl Listener {
    fn recorder(&self) -> &ExecutionRecorder {
        &self.test.recorder
    }
    fn begin(&self, ctx: &PipelineContext, v: &dyn Any) {
        let r = self.recorder();
        let state = ctx.state();
        let mut execution = ExecutionEvidence {
            kind: kind(state.pipeline),
            client: self.options.name.clone(),
            network: Some(
                self.options
                    .network
                    .clone()
                    .unwrap_or_else(|| state.client.passphrase().to_string()),
            ),
            ..Default::default()
        };
        if let Some(ops) = operations(v) {
            execution.operations(ops);
        }
        let action = execution
            .method
            .clone()
            .unwrap_or_else(|| execution.operations.join(", "));
        let name = format!(
            "{} {}",
            format!("{:?}", execution.kind).to_lowercase(),
            if action.is_empty() {
                "transaction"
            } else {
                &action
            }
        );
        let mut record = self.test.record(RecordKind::Execution, &name);
        record.execution = Some(Box::new(execution));
        if r.options().detailed() {
            record.data =
                r.safe(&json!({"parameters":evidence(v),"metadata":self.options.metadata}));
        }
        r.emit(&record);
        let started = Instant::now();
        let value = Invocation {
            record,
            started,
            stage_start: started,
        };
        let mut active = lock(&self.roots);
        let runs = active.entry(ctx.run_id()).or_default();
        let ambiguous = !runs.is_empty();
        if ambiguous {
            r.diagnostic("Overlapping Convee contexts. Cannot attribute stage evidence.");
            for slot in runs.iter_mut() {
                slot.ambiguous = true;
            }
        }
        runs.push(Slot {
            invocation: Arc::new(Mutex::new(value)),
            ambiguous,
        });
    }
    // Release the registry mutex before calling any sanitizer. Nested unrelated
    // executions may safely re-enter the recorder.
    fn find(&self, id: u64, finish: bool) -> Option<Slot> {
        let mut active = lock(&self.roots);
        let runs = active.get_mut(&id)?;
        if !finish {
            return runs.first().cloned();
        }
        let slot = runs.pop();
        if runs.is_empty() {
            active.remove(&id);
        }
        slot
    }
    fn trace(&self, value: &dyn Any) -> Option<Value> {
        if self.recorder().options().capture != CaptureLevel::Trace {
            return None;
        }
        evidence(value).and_then(|v| self.recorder().safe(&v))
    }
    fn start_stage(
        &self,
        name: &str,
        v: &dyn Any,
        ctx: &PipelineContext,
        exec: &mut ExecutionEvidence,
    ) {
        if let Some(build) = v.downcast_ref::<BuildTransactionInput>() {
            exec.operations(&build.transaction.operations);
        }
        if let Some(send) = v.downcast_ref::<SendTransactionInput>() {
            self.recorder()
                .submitted(&send.transaction, ctx.state().client.passphrase(), exec);
        }
        exec.stages.push(StageEvidence {
            name: name.into(),
            started_at: now(),
            duration_ms: None,
            status: Status::Running,
            input: self.trace(v),
            output: None,
            error: None,
        });
    }
    fn simulated(
        &self,
        name: &str,
        ctx: &PipelineContext,
        sim: &Simulation,
        exec: &mut ExecutionEvidence,
    ) {
        let previous = ctx.get(stellar_colibri::steps::SIMULATE_TRANSACTION_STEP_ID);
        if name == stellar_colibri::steps::ENFORCE_SIMULATION_STEP_ID
            && previous.as_ref().and_then(|p| p.output::<Simulation>()) == Some(sim)
        {
            return;
        }
        exec.simulations.push(self.recorder().simulation(sim, name));
        exec.authorization = self.recorder().authorization(sim.auth());
    }
    fn produced(
        &self,
        name: &str,
        v: &dyn Any,
        ctx: &PipelineContext,
        exec: &mut ExecutionEvidence,
    ) {
        if let Some(sim) = v.downcast_ref::<Simulation>() {
            self.simulated(name, ctx, sim, exec);
        }
        if let Some(entries) = v.downcast_ref::<Vec<SorobanAuthorizationEntry>>() {
            exec.authorization = self.recorder().authorization(entries);
        }
        if let Some(value) = v.downcast_ref::<Submission>() {
            let r = self.recorder();
            r.submitted(
                &value.response.envelope_xdr,
                ctx.state().client.passphrase(),
                exec,
            );
            r.confirmed(value, exec);
        }
    }
    fn rejected(
        &self,
        name: &str,
        error: &ColibriError,
        ctx: &PipelineContext,
        exec: &mut ExecutionEvidence,
    ) {
        let r = self.recorder();
        if let Some(failure) = FailedSimulation::from_error(error)
            && let Some(events) = failure.response["events"].as_array()
        {
            let events = events
                .iter()
                .filter_map(Value::as_str)
                .filter_map(|s| wire::from_base64::<DiagnosticEvent>(s).ok())
                .collect::<Vec<_>>();
            exec.simulations.push(ResourceProfile {
                stage: name.into(),
                events: r.simulation_events(&events),
                ..Default::default()
            });
        }
        if let Some(failure) = FailedSubmission::from_error(error) {
            r.submitted(&failure.envelope, ctx.state().client.passphrase(), exec);
        }
        r.failed(error, exec);
    }
    fn end_stage(
        &self,
        name: &str,
        event: PipelineEvent<'_>,
        start: Instant,
        exec: &mut ExecutionEvidence,
    ) {
        let r = self.recorder();
        let Some(stage) = exec
            .stages
            .last_mut()
            .filter(|s| s.name == name && s.status == Status::Running)
        else {
            r.diagnostic("Unmatched stage completion.");
            return;
        };
        stage.duration_ms = duration(start, r.options());
        match event.observation {
            Observation::Succeeded(v) => {
                stage.status = Status::Passed;
                stage.output = self.trace(v);
                if let Some(error) = event.context.get(name).and_then(|s| s.error) {
                    stage.error = r.safe(&json!({"recovered":true,"message":error}));
                }
                self.produced(name, v, event.context, exec);
            }
            Observation::Failed(e) => {
                stage.status = Status::Failed;
                if r.options().capture != CaptureLevel::Summary {
                    stage.error = r.safe(&problem(e));
                }
                if let Some(domain) = e.domain() {
                    self.rejected(name, domain, event.context, exec);
                }
            }
            _ => stage.status = Status::Unknown,
        }
    }
    fn finish(&self, inv: &mut Invocation, outcome: Observation<'_>) {
        let r = self.recorder();
        let row = &mut inv.record;
        match outcome {
            Observation::Succeeded(v) => {
                row.status = Status::Passed;
                if r.options().capture != CaptureLevel::Summary {
                    row.data = r.safe(&json!({"input":row.data,"result":evidence(v)}));
                }
                if let Some(s) = submission(v) {
                    r.confirmed(s, row.execution.as_deref_mut().expect("execution"));
                }
            }
            Observation::Failed(e) => {
                row.status = Status::Failed;
                if r.options().capture != CaptureLevel::Summary {
                    row.error = r.safe(&problem(e));
                }
            }
            _ => row.status = Status::Unknown,
        }
        row.ended_at = Some(now());
        row.duration_ms = duration(inv.started, r.options());
        r.emit(row);
        let _ = r.flush();
    }
}
impl PipelineObserver for Listener {
    fn capture_inputs(&self) -> bool {
        self.recorder().options().capture == CaptureLevel::Trace
    }
    fn id(&self) -> &str {
        self.recorder().fragment_id()
    }
    fn observe(&self, event: PipelineEvent<'_>) {
        if let (None, Observation::Started(value)) = (event.stage, event.observation) {
            self.begin(event.context, value);
            return;
        }
        let Some(slot) = self.find(event.context.run_id(), event.stage.is_none()) else {
            self.recorder()
                .diagnostic("Convee context unavailable. Cannot attribute observation.");
            return;
        };
        let Ok(mut inv) = slot.invocation.try_lock() else {
            self.recorder()
                .diagnostic("Overlapping observation on the same Convee context.");
            return;
        };
        if let Some(name) = event.stage {
            if slot.ambiguous {
                return;
            }
            if let Observation::Started(v) = event.observation {
                inv.stage_start = Instant::now();
                self.start_stage(
                    name,
                    v,
                    event.context,
                    inv.record.execution.as_deref_mut().expect("execution"),
                );
            } else {
                self.end_stage(
                    name,
                    event,
                    inv.stage_start,
                    inv.record.execution.as_deref_mut().expect("execution"),
                );
            }
        } else {
            self.finish(
                &mut inv,
                if slot.ambiguous {
                    Observation::Cancelled
                } else {
                    event.observation
                },
            );
        }
    }
}
