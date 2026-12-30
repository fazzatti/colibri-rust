use super::*;
use std::{
    io::Write,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
    time::Instant,
};

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
fn write_journal(path: &Path, pending: &[JournalEvent]) -> std::io::Result<()> {
    let dir = path.join("fragments");
    std::fs::create_dir_all(&dir)?;
    let file = dir.join(format!("{}.jsonl", pending[0].fragment_id));
    let mut payload = Vec::new();
    for event in pending {
        serde_json::to_writer(&mut payload, event).expect("owned journal event");
        payload.push(b'\n');
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)?
        .write_all(&payload)
}
struct State {
    report: RecorderReport,
    locations: std::collections::HashMap<String, usize>,
    pending: Vec<JournalEvent>,
    sequence: u64,
}
struct Shared {
    options: RecorderOptions,
    fragment: String,
    directory: Option<PathBuf>,
    state: Mutex<State>,
}
impl Shared {
    fn queue(&self, state: &mut State, record: Option<EvidenceRecord>, diagnostic: Option<String>) {
        if self.directory.is_some() {
            state.sequence += 1;
            state.pending.push(JournalEvent {
                schema_version: SCHEMA_VERSION,
                run_id: state.report.run_id.clone(),
                fragment_id: self.fragment.clone(),
                sequence: state.sequence,
                record,
                diagnostic,
            });
        }
    }
    fn note(&self, state: &mut State, message: String) {
        let before = state.report.diagnostics.len();
        state.report.diagnostic(&message);
        if state.report.diagnostics.len() != before {
            self.queue(state, None, Some(message))
        }
    }
}
/// Clone for another task or test. Records are synchronized, attribution is task-local.
///
/// Create an observer with [Self::observer] for the test source file. Each capture returns the
/// wrapped result. [Self::report] takes a snapshot of records collected so far.
/// Select the capture level before recording and inspect evidence for sensitive
/// payloads before sharing it.
///
/// ```rust
/// use stellar_colibri::{Amount, Result};
/// use stellar_colibri_testkit::ExecutionRecorder;
///
/// fn main() -> Result<()> {
///     let recorder = ExecutionRecorder::default();
///     let observer = recorder.observer("tests/amount.rs");
///     let before = recorder.report();
///     let value = observer.capture_sync("parse XLM", || "0.0000001".parse::<Amount>())?;
///     assert_eq!(value.stroops(), 1);
///     assert!(before.records.is_empty());
///     assert_eq!(recorder.report().records.len(), 1);
///     Ok(())
/// }
/// ```
#[derive(Clone)]
pub struct ExecutionRecorder(Arc<Shared>);
/// Test-facing name for the shared execution recorder.
pub type TestRecorder = ExecutionRecorder;

impl Default for ExecutionRecorder {
    fn default() -> Self {
        Self::new(Default::default()).expect("valid default recorder limits")
    }
}
impl ExecutionRecorder {
    /// Create an in-memory recorder after validating the capture policy.
    pub fn new(options: RecorderOptions) -> Result<Self> {
        Self::start(options, id(), None)
    }
    /// Collect a fragment under an explicit run ID and directory.
    pub fn with_journal(
        options: RecorderOptions,
        run_id: impl Into<String>,
        directory: impl Into<PathBuf>,
    ) -> Result<Self> {
        Self::start(options, run_id.into(), Some(directory.into()))
    }
    /// Read runner configuration only when explicitly requested. With no runner
    /// variables this returns a memory-only recorder.
    pub fn from_env(options: RecorderOptions) -> Result<Self> {
        Self::configured(
            options,
            std::env::var("COLIBRI_RECORDER_RUN_ID").ok(),
            std::env::var_os("COLIBRI_RECORDER_DIR").map(PathBuf::from),
        )
    }
    /// Select memory or file recording, requiring both directory and run ID for
    /// persistence.
    pub fn configured(
        options: RecorderOptions,
        run_id: Option<String>,
        directory: Option<PathBuf>,
    ) -> Result<Self> {
        match (run_id, directory) {
            (Some(id), Some(path)) => Self::with_journal(options, id, path),
            (None, None) => Self::new(options),
            _ => {
                Err(TTO_REC_001.error("Recorder run ID and directory must be configured together"))
            }
        }
    }
    fn start(options: RecorderOptions, run_id: String, directory: Option<PathBuf>) -> Result<Self> {
        options.validate()?;
        if run_id.trim().is_empty() || directory.as_ref().is_some_and(|p| p.as_os_str().is_empty())
        {
            return Err(TTO_REC_001.error("Expected non-empty recorder configuration"));
        }
        let state = State {
            report: RecorderReport::empty(run_id),
            locations: Default::default(),
            pending: vec![],
            sequence: 0,
        };
        Ok(Self(Arc::new(Shared {
            options,
            directory,
            state: Mutex::new(state),
            fragment: id(),
        })))
    }
    /// Borrow the active capture configuration.
    pub fn options(&self) -> &RecorderOptions {
        &self.0.options
    }
    /// Unique identifier of this recorder’s journal within its parent run.
    pub fn fragment_id(&self) -> &str {
        &self.0.fragment
    }
    /// Clone the current report for inspection without ending the run.
    pub fn report(&self) -> RecorderReport {
        lock(&self.0.state).report.clone()
    }
    /// Bind a new observer to a test source file.
    pub fn observer(&self, file: impl Into<String>) -> TestObserver {
        TestObserver {
            file: file.into(),
            recorder: self.clone(),
            path: Vec::new(),
            parent: None,
        }
    }
    /// Begin recording tests attributed to a specific file.
    pub fn record_tests(&self, file: impl Into<String>) -> TestObserver {
        self.observer(file)
    }
    /// Record a nonfatal issue separately from test verdicts.
    pub fn diagnostic(&self, text: impl Into<String>) {
        self.0.note(&mut lock(&self.0.state), text.into())
    }
    pub(super) fn emit(&self, record: &EvidenceRecord) {
        let mut state = lock(&self.0.state);
        if let Some(&i) = state.locations.get(&record.id) {
            state.report.records[i] = record.clone();
        } else {
            let i = state.report.records.len();
            if i >= self.options().limits.records {
                self.0.note(
                    &mut state,
                    "Record limit reached. Evidence is incomplete.".into(),
                );
                return;
            }
            state.locations.insert(record.id.clone(), i);
            state.report.records.push(record.clone());
        }
        if self.0.directory.is_some() {
            self.0.queue(&mut state, Some(record.clone()), None)
        }
    }
    pub(super) fn safe(&self, value: &Value) -> Option<Value> {
        self.options()
            .sanitize(value)
            .map_err(|err| self.diagnostic(format!("Observation failed. {}", err.code)))
            .ok()
    }
    /// Flush a batch in sequence. Failed writes remain pending for a retry.
    /// Errors are also added to the report without altering the user's result.
    pub fn flush(&self) -> Result<()> {
        let Some(path) = &self.0.directory else {
            return Ok(());
        };
        let mut state = lock(&self.0.state);
        if state.pending.is_empty() {
            return Ok(());
        }
        match write_journal(path, &state.pending) {
            Ok(()) => {
                state.pending.clear();
                Ok(())
            }
            Err(error) => {
                self.0
                    .note(&mut state, format!("Journal write failed. {error}"));
                Err(TTO_REC_002.caused_by(error))
            }
        }
    }
}
tokio::task_local! {static SCOPE:(String,Attribution);}
/// Test-file scope that attributes suites, callbacks, explicit calls and observed
/// pipelines.
#[derive(Clone)]
pub struct TestObserver {
    /// Test file used when reconciling this observer’s cases with runner output.
    pub file: String,
    pub(super) recorder: ExecutionRecorder,
    path: Vec<String>,
    parent: Option<String>,
}
pub(super) fn duration(start: Instant, options: &RecorderOptions) -> Option<f64> {
    options
        .profiling
        .timings
        .then(|| start.elapsed().as_secs_f64() * 1000.)
}
struct Capture {
    row: EvidenceRecord,
    recorder: ExecutionRecorder,
    start: Instant,
}
impl Capture {
    fn scope(&self) -> (String, Attribution) {
        let mut value = Attribution {
            file: self.row.file.clone(),
            test_id: self.row.test_id.clone(),
            call_id: self.row.call_id.clone(),
        };
        match self.row.kind {
            RecordKind::Test => value.test_id = Some(self.row.id.clone()),
            RecordKind::Call | RecordKind::Create => value.call_id = Some(self.row.id.clone()),
            _ => {}
        }
        (self.recorder.fragment_id().into(), value)
    }
    fn complete(&mut self, error: Option<&dyn std::fmt::Display>) {
        self.row.status = if error.is_some() {
            Status::Failed
        } else {
            Status::Passed
        };
        if let Some(error) = error
            && self.recorder.options().capture != CaptureLevel::Summary
        {
            match catch_unwind(AssertUnwindSafe(|| error.to_string())) {
                Ok(text) => self.row.error = self.recorder.safe(&json!({"message":text})),
                Err(_) => self.recorder.diagnostic("Error formatting failed"),
            }
        }
    }
    fn capture<T: Serialize, E: std::fmt::Display>(&mut self, result: &std::result::Result<T, E>) {
        self.complete(result.as_ref().err().map(|e| e as &dyn std::fmt::Display));
        if let Ok(value) = result {
            self.result(&|| serde_json::to_value(value))
        }
    }
    fn result(&mut self, encode: &dyn Fn() -> serde_json::Result<Value>) {
        if self.recorder.options().capture == CaptureLevel::Summary {
            return;
        }
        match catch_unwind(AssertUnwindSafe(encode)) {
            Ok(Ok(value)) => {
                self.row.data = self
                    .recorder
                    .safe(&json!({"metadata":self.row.data,"result":value}))
            }
            _ => self
                .recorder
                .diagnostic("Caller evidence could not be serialized"),
        }
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        if self.row.status == Status::Running {
            self.row.status = if std::thread::panicking() {
                Status::Failed
            } else {
                Status::Unknown
            };
        }
        self.row.ended_at = Some(now());
        self.row.duration_ms = duration(self.start, self.recorder.options());
        self.recorder.emit(&self.row);
        let _ = self.recorder.flush();
    }
}
impl TestObserver {
    /// Snapshot the recorder shared by this observer and its child scopes.
    pub fn report(&self) -> RecorderReport {
        self.recorder.report()
    }
    /// Flush pending journal evidence for the shared recorder.
    pub fn flush(&self) -> Result<()> {
        self.recorder.flush()
    }
    pub(super) fn record(&self, kind: RecordKind, name: &str) -> EvidenceRecord {
        let scope = SCOPE
            .try_with(|(id, scope)| (id == self.recorder.fragment_id()).then(|| scope.clone()))
            .ok()
            .flatten()
            .unwrap_or_else(|| Attribution {
                file: self.file.clone(),
                ..Default::default()
            });
        let mut row = EvidenceRecord::new(kind, name, scope);
        row.parent_id = self.parent.clone();
        if matches!(
            kind,
            RecordKind::Test | RecordKind::Hook | RecordKind::Suite
        ) {
            let mut path = self.path.clone();
            path.push(name.into());
            row.path = Some(path);
        }
        row
    }
    /// Create a nested observer that attributes later records to a named suite.
    pub fn suite(&self, name: &str) -> Self {
        let mut row = self.record(RecordKind::Suite, name);
        row.status = Status::Registered;
        self.recorder.emit(&row);
        let _ = self.flush();
        Self {
            parent: Some(row.id),
            path: row.path.expect("suite path"),
            ..self.clone()
        }
    }
    /// Record an explicitly skipped case without executing its body.
    pub fn skip(&self, name: &str) {
        let mut row = self.record(RecordKind::Test, name);
        row.status = Status::Skipped;
        self.recorder.emit(&row);
        let _ = self.flush();
    }
    fn begin(&self, kind: RecordKind, name: &str, metadata: Option<&Value>) -> Capture {
        let mut row = self.record(kind, name);
        row.data = metadata.and_then(|value| self.recorder.safe(value));
        self.recorder.emit(&row);
        Capture {
            row,
            recorder: self.recorder.clone(),
            start: Instant::now(),
        }
    }
    /// Attach a message and sanitized application data to the active scope.
    pub fn log(&self, message: &str, data: &Value) {
        let mut row = self.record(RecordKind::Log, message);
        row.status = Status::Passed;
        row.data = self.recorder.safe(data);
        self.recorder.emit(&row)
    }
    /// Scope one explicit test. Callback status is separate from the native runner status.
    pub async fn test<T, E: std::fmt::Display>(
        &self,
        name: &str,
        future: impl Future<Output = std::result::Result<T, E>>,
    ) -> std::result::Result<T, E> {
        self.callback(RecordKind::Test, name, future).await
    }
    /// Observe an asynchronous setup or teardown callback without changing its result.
    pub async fn hook<T, E: std::fmt::Display>(
        &self,
        name: &str,
        future: impl Future<Output = std::result::Result<T, E>>,
    ) -> std::result::Result<T, E> {
        self.callback(RecordKind::Hook, name, future).await
    }
    async fn callback<T, E: std::fmt::Display>(
        &self,
        kind: RecordKind,
        name: &str,
        future: impl Future<Output = std::result::Result<T, E>>,
    ) -> std::result::Result<T, E> {
        let mut capture = self.begin(kind, name, None);
        let output = SCOPE.scope(capture.scope(), future).await;
        capture.complete(output.as_ref().err().map(|e| e as &dyn std::fmt::Display));
        output
    }
    /// Record a call without serializing its return value. Useful for typed
    /// receipts with raw envelopes, signing material, or non-Serialize objects.
    /// Attached pipelines still provide their configured execution details.
    pub async fn capture_opaque<T, E: std::fmt::Display>(
        &self,
        name: &str,
        future: impl Future<Output = std::result::Result<T, E>>,
    ) -> std::result::Result<T, E> {
        self.callback(RecordKind::Call, name, future).await
    }

    /// Observe an asynchronous call and capture its serializable result according to
    /// policy.
    pub async fn capture<T: Serialize, E: std::fmt::Display>(
        &self,
        name: &str,
        future: impl Future<Output = std::result::Result<T, E>>,
    ) -> std::result::Result<T, E> {
        self.capture_with(&ObservationOptions::named(name), future)
            .await
    }
    /// Capture a result with explicit naming and attribution metadata.
    pub async fn capture_with<T: Serialize, E: std::fmt::Display>(
        &self,
        options: &ObservationOptions,
        future: impl Future<Output = std::result::Result<T, E>>,
    ) -> std::result::Result<T, E> {
        let mut capture = self.begin(
            RecordKind::Call,
            options.name.as_deref().unwrap_or("captured call"),
            options.metadata.as_ref(),
        );
        let output = SCOPE.scope(capture.scope(), future).await;
        capture.capture(&output);
        output
    }
    /// Observe a synchronous fallible call under the current task scope.
    pub fn capture_sync<T: Serialize, E: std::fmt::Display>(
        &self,
        name: &str,
        call: impl FnOnce() -> std::result::Result<T, E>,
    ) -> std::result::Result<T, E> {
        let mut capture = self.begin(RecordKind::Call, name, None);
        let output = SCOPE.sync_scope(capture.scope(), call);
        capture.capture(&output);
        output
    }
}
/// Allow shared test helpers to run with or without a recorder.
pub async fn capture_if<T: Serialize, E: std::fmt::Display>(
    observer: Option<&TestObserver>,
    name: &str,
    future: impl Future<Output = std::result::Result<T, E>>,
) -> std::result::Result<T, E> {
    match observer {
        Some(observer) => observer.capture(name, future).await,
        None => future.await,
    }
}
impl TestObserver {
    /// Observe a setup callback without serializing the constructed object.
    /// In particular, initializing accounts and credentials should never dump them.
    pub fn construct<T, E: std::fmt::Display>(
        &self,
        options: &ObservationOptions,
        build: impl FnOnce() -> std::result::Result<T, E>,
    ) -> std::result::Result<T, E> {
        let mut capture = self.begin(
            RecordKind::Create,
            options.name.as_deref().unwrap_or("create"),
            options.metadata.as_ref(),
        );
        let output = SCOPE.sync_scope(capture.scope(), build);
        capture.complete(output.as_ref().err().map(|e| e as &dyn std::fmt::Display));
        output
    }
}
