use super::*;

/// Amount of execution detail retained for the report.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptureLevel {
    /// Collect lifecycle outcomes without normal call payloads.
    Summary,
    /// Include call results. This is the default capture policy.
    #[default]
    Results,
    /// Include diagnostic information and additional execution details.
    Details,
    /// Collect stage-level evidence, including available inputs and outputs.
    Trace,
}

/// Independent retention policy for authorization and event evidence.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Detail {
    /// Omit the category.
    #[default]
    None,
    /// Include bounded counts and classifications.
    Summary,
    /// Include individual items up to the configured limits.
    Full,
}

/// Controls for independent execution measurements.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfilingOptions {
    /// Record elapsed time.
    pub timings: bool,
    /// Record simulation budgets and footprint sizes.
    pub resources: bool,
    /// Record quoted and confirmed fees when available.
    pub fees: bool,
}
/// Disclosure policy for Soroban authorization evidence.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AuthorizationOptions {
    /// Choose whether to omit, summarize or capture entries.
    pub level: Detail,
    /// Include signature material when collecting full entries. Review carefully before
    /// enabling.
    pub signatures: bool,
}
/// Bounds applied to evidence retained in memory and serialized output.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EvidenceLimits {
    /// Maximum number of records to retain.
    pub records: usize,
    /// Maximum nesting depth when taking snapshots.
    pub depth: usize,
    /// Maximum number of entries to retain in a collection.
    pub entries: usize,
    /// Maximum retained length of a string.
    pub string_length: usize,
}
impl Default for EvidenceLimits {
    fn default() -> Self {
        Self {
            records: 10_000,
            depth: 8,
            entries: 100,
            string_length: 4096,
        }
    }
}
/// Optional application transform receiving an already bounded, redacted snapshot.
pub type Sanitizer = dyn Fn(Value) -> Result<Value> + Send + Sync;
/// Recording detail, profiling, limits and redaction controls.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RecorderOptions {
    /// Detail level for test and pipeline evidence.
    pub capture: CaptureLevel,
    /// Policy for retaining authorization entry information.
    pub authorization: AuthorizationOptions,
    /// Detail level for simulated and confirmed events.
    pub events: Detail,
    /// Metrics to collect.
    pub profiling: ProfilingOptions,
    /// Limits applied while recording and transforming evidence.
    pub limits: EvidenceLimits,
    /// Optional second pass applied after built-in redaction.
    #[serde(skip)]
    pub sanitize: Option<Arc<Sanitizer>>,
}
impl Default for RecorderOptions {
    fn default() -> Self {
        Self {
            capture: CaptureLevel::Results,
            authorization: Default::default(),
            events: Detail::Summary,
            profiling: Default::default(),
            limits: Default::default(),
            sanitize: None,
        }
    }
}
impl RecorderOptions {
    /// Check positive capture limits and enforce the maximum nesting depth.
    pub fn validate(&self) -> Result<()> {
        let l = self.limits;
        if [l.records, l.depth, l.entries, l.string_length].contains(&0) || l.depth > 128 {
            return Err(
                TTO_REC_001.error("Recorder limits must be positive and depth must not exceed 128")
            );
        }
        Ok(())
    }
    pub(super) fn detailed(&self) -> bool {
        matches!(self.capture, CaptureLevel::Details | CaptureLevel::Trace)
    }
}
/// Additional labels and metadata for one observed client or call.
#[derive(Debug, Clone, Default)]
pub struct ObservationOptions {
    /// Display name for the subject of the observation.
    pub name: Option<String>,
    /// Caller-supplied JSON included under the capture policy.
    pub metadata: Option<Value>,
    /// Network label used for reporting and grouping.
    pub network: Option<String>,
}
impl ObservationOptions {
    /// Start observation options with a display name.
    pub fn named(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            ..Default::default()
        }
    }
}

/// Role of a record in the test and execution hierarchy.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordKind {
    /// Group of nested tests or suites.
    Suite,
    /// Individual leaf test.
    Test,
    /// Setup or teardown activity.
    Hook,
    /// Construction of an observed client or object.
    Create,
    /// Explicitly captured application call.
    Call,
    /// Observed Colibri pipeline run.
    Execution,
    /// User-supplied message and optional data.
    Log,
}
/// Lifecycle state of a callback, execution or native test.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Registered before execution.
    Registered,
    /// Started, without a recorded outcome yet.
    Running,
    /// Finished successfully.
    Passed,
    /// Reported an error.
    Failed,
    /// Explicitly skipped.
    Skipped,
    /// No conclusive outcome is available.
    Unknown,
}

/// Source location and enclosing scopes for a new record.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Attribution {
    /// Test source file.
    pub file: String,
    /// ID of the containing test, if any.
    pub test_id: Option<String>,
    /// ID of the containing captured call, if any.
    pub call_id: Option<String>,
}

/// One test, scope, call, execution or message in the portable report.
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceRecord {
    /// Record ID shared by the start and completion observations.
    pub id: String,
    /// Activity represented by this record.
    pub kind: RecordKind,
    /// Source test file.
    pub file: String,
    /// Direct parent in the evidence hierarchy.
    pub parent_id: Option<String>,
    /// Containing test ID when known.
    pub test_id: Option<String>,
    /// Containing call ID when known.
    pub call_id: Option<String>,
    /// Display name of the observed activity.
    pub name: String,
    /// Suite and case names used for runner matching.
    pub path: Option<Vec<String>>,
    /// Outcome observed by the callback or listener.
    pub status: Status,
    /// Independent native test verdict, when reconciled.
    pub runner_status: Option<Status>,
    /// Start timestamp in RFC 3339.
    pub started_at: String,
    /// Completion timestamp if supplied.
    pub ended_at: Option<String>,
    /// Measured elapsed time in milliseconds.
    pub duration_ms: Option<f64>,
    /// Optional bounded application evidence.
    pub data: Option<Value>,
    /// Sanitized error snapshot on failure.
    pub error: Option<Value>,
    /// Detailed evidence when this record represents a pipeline execution.
    pub execution: Option<Box<ExecutionEvidence>>,
}
impl EvidenceRecord {
    /// Start a record with a fresh identity, timestamp and inherited attribution.
    pub fn new(kind: RecordKind, name: impl Into<String>, scope: Attribution) -> Self {
        Self {
            id: id(),
            kind,
            file: scope.file,
            parent_id: None,
            test_id: scope.test_id,
            call_id: scope.call_id,
            name: name.into(),
            path: None,
            status: Status::Running,
            runner_status: None,
            started_at: now(),
            ended_at: None,
            duration_ms: None,
            data: None,
            error: None,
            execution: None,
        }
    }
}
/// Category used to group executions for profiling.
#[derive(Copy, Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum ExecutionKind {
    /// Contract simulation without submission.
    Read,
    /// Signed contract invocation.
    Invoke,
    /// Native operation pipeline.
    Classic,
    /// Other observed pipeline.
    #[default]
    Custom,
}
/// Confirmation state, tracked separately from the application callback’s outcome.
#[derive(Copy, Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ChainStatus {
    /// No submission was observed.
    #[default]
    NotSubmitted,
    /// Submission has no conclusive outcome in this recording.
    Unknown,
    /// Ledger confirmation succeeded.
    ConfirmedSuccess,
    /// The submitted transaction was confirmed as failed.
    ConfirmedFailed,
}
/// Structured observations for a single pipeline run.
#[skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionEvidence {
    /// Category of pipeline observed.
    pub kind: ExecutionKind,
    /// Client label used to distinguish similarly configured callers.
    pub client: Option<String>,
    /// Network label for grouping executions.
    pub network: Option<String>,
    /// Target contract address when available.
    pub contract: Option<String>,
    /// Invoked function, if any.
    pub method: Option<String>,
    /// Operation names in original transaction order.
    pub operations: Vec<String>,
    /// Additional native operation fields when retained.
    pub operation_details: Option<Vec<OperationEvidence>>,
    /// Confirmation evidence independent of pipeline status.
    pub chain: ChainStatus,
    /// Transaction hash, including the outer hash for fee bumps.
    pub hash: Option<String>,
    /// Signed inner transaction hash for a fee bump.
    pub inner_hash: Option<String>,
    /// Individual observed pipeline stages.
    pub stages: Vec<StageEvidence>,
    /// Resource observations from all simulated passes.
    pub simulations: Vec<ResourceProfile>,
    /// Captured submission parameters subject to disclosure limits.
    pub submitted: Option<Value>,
    /// Authorization summary or configured entry snapshots.
    pub authorization: Option<Value>,
    /// Charged fee in exact decimal stroops.
    pub fee_charged: Option<String>,
    /// Reported resource and rent fee components.
    pub resource_fees: Option<Value>,
    /// Event evidence from confirmation.
    pub events: Option<EventEvidence>,
    /// Confirmed entry and TTL changes.
    pub ledger_changes: Option<LedgerChangesEvidence>,
}
/// Native operation or host call seen by a recorder.
#[skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OperationEvidence {
    /// Protocol operation type.
    #[serde(rename = "type")]
    pub kind: String,
    /// Host function variant when applicable.
    pub host_function: Option<String>,
    /// Target contract of an invocation.
    pub contract: Option<String>,
    /// Function selected on that contract.
    pub method: Option<String>,
    /// Requested lifetime for a footprint TTL extension.
    pub extend_to: Option<u32>,
}
/// Counts and optionally retained items from one event source.
#[skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EventEvidence {
    /// Total observed events.
    pub count: usize,
    /// Contract event count.
    pub contract_count: usize,
    /// System event count.
    pub system_count: usize,
    /// Diagnostic event count.
    pub diagnostic_count: usize,
    /// Bounded individual event details when requested.
    pub items: Option<Value>,
    /// Items excluded from detailed output.
    pub omitted: usize,
}
/// Entry transitions and observed TTL changes in a ledger diff.
#[skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LedgerChangesEvidence {
    /// Entries created.
    pub created: usize,
    /// Entries updated.
    pub updated: usize,
    /// Entries removed.
    pub removed: usize,
    /// Archived entries restored.
    pub restored: usize,
    /// Observed increases in live-until ledger.
    pub ttl_extended: usize,
    /// TTL changes without enough evidence to determine an increase.
    pub ttl_unknown: usize,
    /// Bounded detail for individual changes.
    pub items: Option<Value>,
}
/// One recorded stage of a pipeline trace.
#[skip_serializing_none]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StageEvidence {
    /// Stage identifier.
    pub name: String,
    /// Start timestamp.
    pub started_at: String,
    /// Elapsed milliseconds when measured.
    pub duration_ms: Option<f64>,
    /// Terminal or intermediate stage status.
    pub status: Status,
    /// Sanitized stage input when captured.
    pub input: Option<Value>,
    /// Sanitized stage output when captured.
    pub output: Option<Value>,
    /// Captured failure when present.
    pub error: Option<Value>,
}
/// Resource and state evidence for a single simulation.
#[skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResourceProfile {
    /// Simulation step identifier.
    pub stage: String,
    /// Requested instruction budget.
    pub instructions: Option<u32>,
    /// Disk read budget in bytes.
    pub disk_read_bytes: Option<u32>,
    /// Write budget in bytes.
    pub write_bytes: Option<u32>,
    /// Count of read-only footprint entries.
    pub read_only_entries: Option<usize>,
    /// Count of writable footprint entries.
    pub read_write_entries: Option<usize>,
    /// Simulated minimum resource fee in decimal stroops.
    pub min_resource_fee: Option<String>,
    /// Restore preamble details when supplied.
    pub restoration: Option<Value>,
    /// Observed simulation events.
    pub events: Option<EventEvidence>,
    /// Predicted ledger entry changes.
    pub ledger_changes: Option<LedgerChangesEvidence>,
}
/// Append-only update within one recorder fragment.
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEvent {
    /// Journal schema version.
    pub schema_version: u8,
    /// Parent run identity.
    pub run_id: String,
    /// Producer-specific fragment ID.
    pub fragment_id: String,
    /// Monotonic position within this fragment.
    pub sequence: u64,
    /// Recorded activity or lifecycle update.
    pub record: Option<EvidenceRecord>,
    /// Recorder diagnostic when the event carries one.
    pub diagnostic: Option<String>,
}
/// Snapshot of the merged evidence for one run.
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecorderReport {
    /// Report schema version.
    pub schema_version: u8,
    /// Shared run identity.
    pub run_id: String,
    /// Observed activities with any reconciled native statuses.
    pub records: Vec<EvidenceRecord>,
    /// Nonfatal recording or reconciliation issues.
    pub diagnostics: Vec<String>,
    /// Native runner exit code when available.
    pub exit_code: Option<i32>,
    /// Whether aggregation considers the run complete.
    pub complete: bool,
}
impl RecorderReport {
    /// Create a report with a given ID and no observations.
    pub fn empty(run_id: impl Into<String>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            run_id: run_id.into(),
            records: vec![],
            diagnostics: vec![],
            exit_code: None,
            complete: false,
        }
    }
    pub(super) fn diagnostic(&mut self, message: impl Into<String>) {
        let text = message.into();
        if self.diagnostics.len() < 100 && !self.diagnostics.contains(&text) {
            self.diagnostics.push(text)
        }
    }
}
