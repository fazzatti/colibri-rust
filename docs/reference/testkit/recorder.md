# stellar_colibri_testkit::recorder

[API reference](../README.md) · [Record tests and inspect execution evidence](../../guides/recorder.md)

Structured observations of Rust tests and Colibri pipelines. Recording is opt-in and memory-only unless a journal directory is configured. The recorder uses task-local attribution, so simultaneous cases never rely on a mutable global "current test". Test results and observation failures remain independent. JSON journals and standalone reports use schema version 1.

## Modules

| Module | Purpose |
| --- | --- |
| [`cli`](recorder-cli.md) | Run a native test command with opt-in evidence and preserved console output. |

## On this page

**Type alias** [`Evidence`](#type-alias-evidence) · [`RecorderError`](#type-alias-recordererror) · [`Sanitizer`](#type-alias-sanitizer) · [`TestRecorder`](#type-alias-testrecorder)

**Struct** [`Attribution`](#struct-attribution) · [`AuthorizationOptions`](#struct-authorizationoptions) · [`EventEvidence`](#struct-eventevidence) · [`EvidenceLimits`](#struct-evidencelimits) · [`EvidenceRecord`](#struct-evidencerecord) · [`ExecutionEvidence`](#struct-executionevidence) · [`ExecutionRecorder`](#struct-executionrecorder) · [`JournalEvent`](#struct-journalevent) · [`LedgerChangesEvidence`](#struct-ledgerchangesevidence) · [`ObservationOptions`](#struct-observationoptions) · [`OperationEvidence`](#struct-operationevidence) · [`ProfileGroup`](#struct-profilegroup) · [`ProfilingOptions`](#struct-profilingoptions) · [`RecorderOptions`](#struct-recorderoptions) · [`RecorderReport`](#struct-recorderreport) · [`ResourceProfile`](#struct-resourceprofile) · [`RunManifest`](#struct-runmanifest) · [`StageEvidence`](#struct-stageevidence) · [`Statistics`](#struct-statistics) · [`Summary`](#struct-summary) · [`TestObserver`](#struct-testobserver)

**Enum** [`CaptureLevel`](#enum-capturelevel) · [`ChainStatus`](#enum-chainstatus) · [`Detail`](#enum-detail) · [`ExecutionKind`](#enum-executionkind) · [`RecordKind`](#enum-recordkind) · [`RunnerKind`](#enum-runnerkind) · [`Status`](#enum-status)

**Trait** [`Observable`](#trait-observable)

**Function** [`aggregate`](#function-aggregate) · [`byte_summary`](#function-byte_summary) · [`capture_if`](#function-capture_if) · [`error_snapshot`](#function-error_snapshot) · [`merge_fragments`](#function-merge_fragments) · [`profile_groups`](#function-profile_groups) · [`reconcile_junit`](#function-reconcile_junit) · [`reconcile_node_results`](#function-reconcile_node_results) · [`reconcile_rust_results`](#function-reconcile_rust_results) · [`render_report`](#function-render_report) · [`snapshot`](#function-snapshot) · [`statistics`](#function-statistics) · [`summarize`](#function-summarize)

**Constant** [`SCHEMA_VERSION`](#constant-schema_version)

**Import** [`TTO_REC_001`](#import-tto_rec_001) · [`TTO_REC_002`](#import-tto_rec_002)

## Function aggregate

Rebuild JSON and optionally HTML from a native Rust or TypeScript recorder run. Ambiguous runner results never overwrite the observed callback status.

`pub fn aggregate(dir: &Path, html: Option<bool>) -> Result<RecorderReport>` · [Source](../../../stellar-colibri-testkit/src/recorder/artifacts.rs#L71)

## Struct Attribution

Source location and enclosing scopes for a new record.

`pub struct Attribution` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L183)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L181).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`file: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L185) | `""` | Test source file. |
| [`test_id: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L187) | `None` | ID of the containing test, if any. |
| [`call_id: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L189) | `None` | ID of the containing captured call, if any. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L181) | Write the value through a Serde serializer. |

## Struct AuthorizationOptions

Disclosure policy for Soroban authorization evidence.

`pub struct AuthorizationOptions` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L45)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L43).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`level: Detail`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L47) | `Detail::default()` | Choose whether to omit, summarize or capture entries. |
| [`signatures: bool`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L50) | `false` | Include signature material when collecting full entries. Review carefully before enabling. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L43) | Write the value through a Serde serializer. |

## Function byte_summary

Return only the byte count, suitable for binary fields excluded from detailed reports.

`pub fn byte_summary(bytes: &[u8]) -> Value` · [Source](../../../stellar-colibri-testkit/src/recorder/evidence.rs#L72)

## Function capture_if

Allow shared test helpers to run with or without a recorder.

`pub async fn capture_if<T: Serialize, E: Display>(observer: Option<&TestObserver>, name: &str, future: impl Future<Output = Result<T, E>>) -> Result<T, E>` · [Source](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L460)

## Enum CaptureLevel

Amount of execution detail retained for the report.

`pub enum CaptureLevel` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L6)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L4) selects `CaptureLevel::Results`.

| Variant and payload | Behavior |
| --- | --- |
| [`Summary`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L8) | Collect lifecycle outcomes without normal call payloads. |
| [`Results`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L11) | Include call results. This is the default capture policy. |
| [`Details`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L13) | Include diagnostic information and additional execution details. |
| [`Trace`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L15) | Collect stage-level evidence, including available inputs and outputs. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L4) | Write the value through a Serde serializer. |

## Enum ChainStatus

Confirmation state, tracked separately from the application callback’s outcome.

`pub enum ChainStatus` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L270)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L268) selects `ChainStatus::NotSubmitted`.

| Variant and payload | Behavior |
| --- | --- |
| [`NotSubmitted`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L273) | No submission was observed. |
| [`Unknown`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L275) | Submission has no conclusive outcome in this recording. |
| [`ConfirmedSuccess`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L277) | Ledger confirmation succeeded. |
| [`ConfirmedFailed`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L279) | The submitted transaction was confirmed as failed. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L268) | Write the value through a Serde serializer. |

## Enum Detail

Independent retention policy for authorization and event evidence.

`pub enum Detail` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L21)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L19) selects `Detail::None`.

| Variant and payload | Behavior |
| --- | --- |
| [`None`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L24) | Omit the category. |
| [`Summary`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L26) | Include bounded counts and classifications. |
| [`Full`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L28) | Include individual items up to the configured limits. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L19) | Write the value through a Serde serializer. |

## Function error_snapshot

A readable failure chain without backtraces or arbitrary debug output.

`pub fn error_snapshot(error: &(dyn Error + 'static), limits: EvidenceLimits) -> Value` · [Source](../../../stellar-colibri-testkit/src/recorder/evidence.rs#L76)

## Struct EventEvidence

Counts and optionally retained items from one event source.

`pub struct EventEvidence` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L344)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L342).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`count: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L346) | `0` | Total observed events. |
| [`contract_count: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L348) | `0` | Contract event count. |
| [`system_count: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L350) | `0` | System event count. |
| [`diagnostic_count: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L352) | `0` | Diagnostic event count. |
| [`items: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L354) | `None` | Bounded individual event details when requested. |
| [`omitted: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L356) | `0` | Items excluded from detailed output. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L342) | Write the value through a Serde serializer. |

## Type alias Evidence

Portable JSON evidence after applying capture limits.

`pub type Evidence = Value;` · [Source](../../../stellar-colibri-testkit/src/recorder/mod.rs#L27)

## Struct EvidenceLimits

Bounds applied to evidence retained in memory and serialized output.

`pub struct EvidenceLimits` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L55)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L65).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`records: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L57) | `10_000` | Maximum number of records to retain. |
| [`depth: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L59) | `8` | Maximum nesting depth when taking snapshots. |
| [`entries: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L61) | `100` | Maximum number of entries to retain in a collection. |
| [`string_length: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L63) | `4096` | Maximum retained length of a string. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L53) | Write the value through a Serde serializer. |

## Struct EvidenceRecord

One test, scope, call, execution or message in the portable report.

`pub struct EvidenceRecord` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L196)

| Public field | Behavior |
| --- | --- |
| [`id: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L198) | Record ID shared by the start and completion observations. |
| [`kind: RecordKind`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L200) | Activity represented by this record. |
| [`file: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L202) | Source test file. |
| [`parent_id: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L204) | Direct parent in the evidence hierarchy. |
| [`test_id: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L206) | Containing test ID when known. |
| [`call_id: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L208) | Containing call ID when known. |
| [`name: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L210) | Display name of the observed activity. |
| [`path: Option<Vec<String>>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L212) | Suite and case names used for runner matching. |
| [`status: Status`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L214) | Outcome observed by the callback or listener. |
| [`runner_status: Option<Status>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L216) | Independent native test verdict, when reconciled. |
| [`started_at: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L218) | Start timestamp in RFC 3339. |
| [`ended_at: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L220) | Completion timestamp if supplied. |
| [`duration_ms: Option<f64>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L222) | Measured elapsed time in milliseconds. |
| [`data: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L224) | Optional bounded application evidence. |
| [`error: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L226) | Sanitized error snapshot on failure. |
| [`execution: Option<Box<ExecutionEvidence>>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L228) | Detailed evidence when this record represents a pipeline execution. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(kind: RecordKind, name: impl Into<String>, scope: Attribution) -> Self`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L232) | Start a record with a fresh identity, timestamp and inherited attribution. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L194) | Write the value through a Serde serializer. |

## Struct ExecutionEvidence

Structured observations for a single pipeline run.

`pub struct ExecutionEvidence` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L285)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L283).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`operations: Vec<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L297) | `Vec::new()` | Operation names in original transaction order. |
| [`kind: ExecutionKind`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L287) | `ExecutionKind::default()` | Category of pipeline observed. |
| [`client: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L289) | `None` | Client label used to distinguish similarly configured callers. |
| [`network: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L291) | `None` | Network label for grouping executions. |
| [`contract: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L293) | `None` | Target contract address when available. |
| [`method: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L295) | `None` | Invoked function, if any. |
| [`operation_details: Option<Vec<OperationEvidence>>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L299) | `None` | Additional native operation fields when retained. |
| [`chain: ChainStatus`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L301) | `ChainStatus::default()` | Confirmation evidence independent of pipeline status. |
| [`hash: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L303) | `None` | Transaction hash, including the outer hash for fee bumps. |
| [`inner_hash: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L305) | `None` | Signed inner transaction hash for a fee bump. |
| [`stages: Vec<StageEvidence>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L307) | `Vec::new()` | Individual observed pipeline stages. |
| [`simulations: Vec<ResourceProfile>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L309) | `Vec::new()` | Resource observations from all simulated passes. |
| [`submitted: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L311) | `None` | Captured submission parameters subject to disclosure limits. |
| [`authorization: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L313) | `None` | Authorization summary or configured entry snapshots. |
| [`fee_charged: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L315) | `None` | Charged fee in exact decimal stroops. |
| [`resource_fees: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L317) | `None` | Reported resource and rent fee components. |
| [`events: Option<EventEvidence>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L319) | `None` | Event evidence from confirmation. |
| [`ledger_changes: Option<LedgerChangesEvidence>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L321) | `None` | Confirmed entry and TTL changes. |

| Method | Behavior |
| --- | --- |
| [`pub fn operations(&mut self, ops: &[Operation])`](../../../stellar-colibri-testkit/src/recorder/profiling.rs#L40) | Record native operation kinds and available invocation details in transaction order. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L283) | Write the value through a Serde serializer. |

## Enum ExecutionKind

Category used to group executions for profiling.

`pub enum ExecutionKind` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L256)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L254) selects `ExecutionKind::Custom`.

| Variant and payload | Behavior |
| --- | --- |
| [`Read`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L258) | Contract simulation without submission. |
| [`Invoke`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L260) | Signed contract invocation. |
| [`Classic`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L262) | Native operation pipeline. |
| [`Custom`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L265) | Other observed pipeline. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &ExecutionKind) -> Ordering`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L254) | Compare two values using their total ordering. |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L254) | Write the value through a Serde serializer. |

## Struct ExecutionRecorder

Clone for another task or test. Records are synchronized, attribution is task-local. Create an observer with `Self::observer` for the test source file. Each capture returns the wrapped result. `Self::report` takes a snapshot of records collected so far. Select the capture level before recording and inspect evidence for sensitive payloads before sharing it.

`pub struct ExecutionRecorder(/* private fields */);` · [Source](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L87)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L91) selects `ExecutionRecorder::new(RecorderOptions::default())`.

| Method | Behavior |
| --- | --- |
| [`pub fn simulation_changes(&self, records: &[SimulationStateChange]) -> Option<LedgerChangesEvidence>`](../../../stellar-colibri-testkit/src/recorder/changes.rs#L160) | Summarize predicted ledger entry and TTL changes from the simulator. |
| [`pub fn confirmed_changes(&self, meta: &TransactionMeta) -> Option<LedgerChangesEvidence>`](../../../stellar-colibri-testkit/src/recorder/changes.rs#L172) | The same TTL key may be updated across several phases of a transaction. Keep one baseline until a removal, in ledger order. |
| [`pub fn from_runner() -> Result<Self>`](../../../stellar-colibri-testkit/src/recorder/cli.rs#L26) | Load an optional JSON configuration from the parent runner. Outside the runner this uses the safe defaults and only records in memory. |
| [`pub fn from_runner_config(text: Option<&str>) -> Result<Self>`](../../../stellar-colibri-testkit/src/recorder/cli.rs#L31) | Validate optional JSON settings and honor the runner’s run ID and journal directory. |
| [`pub fn confirmed_events(&self, meta: &TransactionMeta) -> Option<EventEvidence>`](../../../stellar-colibri-testkit/src/recorder/events.rs#L108) | Project confirmed transaction metadata into the configured event detail level. |
| [`pub fn simulation_events(&self, events: &[DiagnosticEvent]) -> Option<EventEvidence>`](../../../stellar-colibri-testkit/src/recorder/events.rs#L114) | Summarize or capture the host diagnostics emitted during simulation. |
| [`pub fn simulation(&self, sim: &Simulation, stage: &str) -> ResourceProfile`](../../../stellar-colibri-testkit/src/recorder/profiling.rs#L82) | Record budgets independently of whether a restoration preamble is present. |
| [`pub fn authorization(&self, entries: &[SorobanAuthorizationEntry]) -> Option<Value>`](../../../stellar-colibri-testkit/src/recorder/profiling.rs#L127) | Snapshot authorization entries according to the configured detail and signature policy. |
| [`pub fn submitted(&self, tx: &TransactionEnvelope, passphrase: &str, exec: &mut ExecutionEvidence)`](../../../stellar-colibri-testkit/src/recorder/profiling.rs#L179) | Keep transaction identities and costs, never store envelope signatures. |
| [`pub fn confirmed(&self, value: &Submission, exec: &mut ExecutionEvidence)`](../../../stellar-colibri-testkit/src/recorder/profiling.rs#L215) | Enrich an existing execution with its confirmed transaction, fees, events and ledger observations. |
| [`pub fn failed(&self, error: &ColibriError, exec: &mut ExecutionEvidence)`](../../../stellar-colibri-testkit/src/recorder/profiling.rs#L225) | Only terminal RPC failures demonstrate on-chain failure. |
| [`pub fn new(options: RecorderOptions) -> Result<Self>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L98) | Create an in-memory recorder after validating the capture policy. |
| [`pub fn with_journal(options: RecorderOptions, run_id: impl Into<String>, directory: impl Into<PathBuf>) -> Result<Self>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L102) | Collect a fragment under an explicit run ID and directory. |
| [`pub fn from_env(options: RecorderOptions) -> Result<Self>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L111) | Read runner configuration only when explicitly requested. With no runner variables this returns a memory-only recorder. |
| [`pub fn configured(options: RecorderOptions, run_id: Option<String>, directory: Option<PathBuf>) -> Result<Self>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L120) | Select memory or file recording, requiring both directory and run ID for persistence. |
| [`pub fn options(&self) -> &RecorderOptions`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L153) | Borrow the active capture configuration. |
| [`pub fn fragment_id(&self) -> &str`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L157) | Unique identifier of this recorder’s journal within its parent run. |
| [`pub fn report(&self) -> RecorderReport`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L161) | Clone the current report for inspection without ending the run. |
| [`pub fn observer(&self, file: impl Into<String>) -> TestObserver`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L165) | Bind a new observer to a test source file. |
| [`pub fn record_tests(&self, file: impl Into<String>) -> TestObserver`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L174) | Begin recording tests attributed to a specific file. |
| [`pub fn diagnostic(&self, text: impl Into<String>)`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L178) | Record a nonfatal issue separately from test verdicts. |
| [`pub fn flush(&self) -> Result<()>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L209) | Flush a batch in sequence. Failed writes remain pending for a retry. Errors are also added to the report without altering the user's result. |

## Struct JournalEvent

Append-only update within one recorder fragment.

`pub struct JournalEvent` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L428)

| Public field | Behavior |
| --- | --- |
| [`schema_version: u8`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L430) | Journal schema version. |
| [`run_id: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L432) | Parent run identity. |
| [`fragment_id: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L434) | Producer-specific fragment ID. |
| [`sequence: u64`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L436) | Monotonic position within this fragment. |
| [`record: Option<EvidenceRecord>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L438) | Recorded activity or lifecycle update. |
| [`diagnostic: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L440) | Recorder diagnostic when the event carries one. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L426) | Write the value through a Serde serializer. |

## Struct LedgerChangesEvidence

Entry transitions and observed TTL changes in a ledger diff.

`pub struct LedgerChangesEvidence` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L362)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L360).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`created: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L364) | `0` | Entries created. |
| [`updated: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L366) | `0` | Entries updated. |
| [`removed: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L368) | `0` | Entries removed. |
| [`restored: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L370) | `0` | Archived entries restored. |
| [`ttl_extended: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L372) | `0` | Observed increases in live-until ledger. |
| [`ttl_unknown: usize`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L374) | `0` | TTL changes without enough evidence to determine an increase. |
| [`items: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L376) | `None` | Bounded detail for individual changes. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L360) | Write the value through a Serde serializer. |

## Function merge_fragments

Consolidate snapshots using append order, preserving the first position of each record. Missing or duplicated sequence numbers and foreign runs are errors.

`pub fn merge_fragments(run_id: &str, fragments: &[String]) -> Result<RecorderReport>` · [Source](../../../stellar-colibri-testkit/src/recorder/report.rs#L6)

## Trait Observable

Generated clients can implement this by forwarding to their contract.

`pub trait Observable` · [Source](../../../stellar-colibri-testkit/src/recorder/listener.rs#L17)

| Method | Behavior |
| --- | --- |
| [`fn observe_pipelines(&mut self, observer: Arc<dyn PipelineObserver>)`](../../../stellar-colibri-testkit/src/recorder/listener.rs#L19) | Attach the same listener to every relevant internal pipeline. |

**Available implementations**

- [`impl Observable for Client`](../../../stellar-colibri-testkit/src/recorder/listener.rs#L21)
- [`impl Observable for Contract`](../../../stellar-colibri-testkit/src/recorder/listener.rs#L31)
- [`impl Observable for Sep41TokenContract`](../../../stellar-colibri-testkit/src/recorder/listener.rs#L42)
- [`impl Observable for StellarAsset`](../../../stellar-colibri-testkit/src/recorder/listener.rs#L37)
- [`impl Observable for StellarAssetContract`](../../../stellar-colibri-testkit/src/recorder/listener.rs#L48)
- [`impl<G: Graph> Observable for Pipeline<G>`](../../../stellar-colibri-testkit/src/recorder/listener.rs#L26)

## Struct ObservationOptions

Additional labels and metadata for one observed client or call.

`pub struct ObservationOptions` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L124)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L123).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`name: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L126) | `None` | Display name for the subject of the observation. |
| [`metadata: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L128) | `None` | Caller-supplied JSON included under the capture policy. |
| [`network: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L130) | `None` | Network label used for reporting and grouping. |

| Method | Behavior |
| --- | --- |
| [`pub fn named(name: impl Into<String>) -> Self`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L134) | Start observation options with a display name. |

## Struct OperationEvidence

Native operation or host call seen by a recorder.

`pub struct OperationEvidence` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L327)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L325).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`kind: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L330) | `""` | Protocol operation type. |
| [`host_function: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L332) | `None` | Host function variant when applicable. |
| [`contract: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L334) | `None` | Target contract of an invocation. |
| [`method: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L336) | `None` | Function selected on that contract. |
| [`extend_to: Option<u32>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L338) | `None` | Requested lifetime for a footprint TTL extension. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_operation(operation: &Operation) -> Self`](../../../stellar-colibri-testkit/src/recorder/profiling.rs#L18) | Describe a host function without retaining contract code or signatures. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L325) | Write the value through a Serde serializer. |

## Function profile_groups

Group only comparable executions. Missing samples are excluded, not treated as zeros.

`pub fn profile_groups(report: &RecorderReport) -> Vec<ProfileGroup>` · [Source](../../../stellar-colibri-testkit/src/recorder/report.rs#L194)

## Struct ProfileGroup

Per-target execution statistics grouped by operation and contract identity.

`pub struct ProfileGroup` · [Source](../../../stellar-colibri-testkit/src/recorder/report.rs#L171)

| Public field | Behavior |
| --- | --- |
| [`network: Option<String>`](../../../stellar-colibri-testkit/src/recorder/report.rs#L173) | Network label, when observed. |
| [`client: Option<String>`](../../../stellar-colibri-testkit/src/recorder/report.rs#L175) | Application client label. |
| [`contract: Option<String>`](../../../stellar-colibri-testkit/src/recorder/report.rs#L177) | Target contract address, when applicable. |
| [`method: Option<String>`](../../../stellar-colibri-testkit/src/recorder/report.rs#L179) | Contract function, when applicable. |
| [`kind: ExecutionKind`](../../../stellar-colibri-testkit/src/recorder/report.rs#L181) | Pipeline category. |
| [`executions: usize`](../../../stellar-colibri-testkit/src/recorder/report.rs#L183) | Number of executions in the group. |
| [`duration_ms: Option<Statistics>`](../../../stellar-colibri-testkit/src/recorder/report.rs#L185) | Distribution of measured elapsed milliseconds. |
| [`instructions: Option<Statistics>`](../../../stellar-colibri-testkit/src/recorder/report.rs#L187) | Distribution of simulated CPU budgets. |
| [`disk_read_bytes: Option<Statistics>`](../../../stellar-colibri-testkit/src/recorder/report.rs#L189) | Distribution of simulated disk read sizes. |
| [`write_bytes: Option<Statistics>`](../../../stellar-colibri-testkit/src/recorder/report.rs#L191) | Distribution of simulated write sizes. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/report.rs#L169) | Write the value through a Serde serializer. |

## Struct ProfilingOptions

Controls for independent execution measurements.

`pub struct ProfilingOptions` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L34)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L32).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`timings: bool`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L36) | `false` | Record elapsed time. |
| [`resources: bool`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L38) | `false` | Record simulation budgets and footprint sizes. |
| [`fees: bool`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L40) | `false` | Record quoted and confirmed fees when available. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L32) | Write the value through a Serde serializer. |

## Function reconcile_junit

Import a Deno JUnit run without resolving any document type or external entity.

`pub fn reconcile_junit(report: &mut RecorderReport, xml: &str, cwd: &Path) -> Result<()>` · [Source](../../../stellar-colibri-testkit/src/recorder/runner.rs#L375)

## Function reconcile_node_results

Merge Node test verdicts into recorder evidence while retaining callback outcomes.

`pub fn reconcile_node_results(report: &mut RecorderReport, text: &str, cwd: &Path) -> Result<()>` · [Source](../../../stellar-colibri-testkit/src/recorder/runner.rs#L329)

## Function reconcile_rust_results

Reconcile native Rust test verdicts with recorded leaf tests. Unobserved tests appear under `libtest` with their native verdict and an unknown callback status. Executed cases supersede skips of the same path. Conflicting executions never overwrite a recorded callback's outcome.

`pub fn reconcile_rust_results(report: &mut RecorderReport, text: &str) -> Result<()>` · [Source](../../../stellar-colibri-testkit/src/recorder/runner.rs#L337)

## Type alias RecorderError

Recorder failures use the same error codes and source chains as the SDK.

`pub type RecorderError = ColibriError;` · [Source](../../../stellar-colibri-testkit/src/recorder/mod.rs#L25)

## Struct RecorderOptions

Recording detail, profiling, limits and redaction controls.

`pub struct RecorderOptions` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L80)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L95).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`sanitize: Option<Arc<Sanitizer>>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L93) | `None` | Optional second pass applied after built-in redaction. |
| [`capture: CaptureLevel`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L82) | `CaptureLevel::Results` | Detail level for test and pipeline evidence. |
| [`authorization: AuthorizationOptions`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L84) | `Default::default()` | Policy for retaining authorization entry information. |
| [`events: Detail`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L86) | `Detail::Summary` | Detail level for simulated and confirmed events. |
| [`profiling: ProfilingOptions`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L88) | `Default::default()` | Metrics to collect. |
| [`limits: EvidenceLimits`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L90) | `Default::default()` | Limits applied while recording and transforming evidence. |

| Method | Behavior |
| --- | --- |
| [`pub fn sanitize(&self, value: &Value) -> Result<Value>`](../../../stellar-colibri-testkit/src/recorder/evidence.rs#L90) | Apply built-in limits and redaction, run any application sanitizer and bound its output again. |
| [`pub fn validate(&self) -> Result<()>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L109) | Check positive capture limits and enforce the maximum nesting depth. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L78) | Write the value through a Serde serializer. |

## Struct RecorderReport

Snapshot of the merged evidence for one run.

`pub struct RecorderReport` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L446)

| Public field | Behavior |
| --- | --- |
| [`schema_version: u8`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L448) | Report schema version. |
| [`run_id: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L450) | Shared run identity. |
| [`records: Vec<EvidenceRecord>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L452) | Observed activities with any reconciled native statuses. |
| [`diagnostics: Vec<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L454) | Nonfatal recording or reconciliation issues. |
| [`exit_code: Option<i32>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L456) | Native runner exit code when available. |
| [`complete: bool`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L458) | Whether aggregation considers the run complete. |

| Method | Behavior |
| --- | --- |
| [`pub fn empty(run_id: impl Into<String>) -> Self`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L462) | Create a report with a given ID and no observations. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L444) | Write the value through a Serde serializer. |

## Enum RecordKind

Role of a record in the test and execution hierarchy.

`pub enum RecordKind` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L145)

| Variant and payload | Behavior |
| --- | --- |
| [`Suite`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L147) | Group of nested tests or suites. |
| [`Test`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L149) | Individual leaf test. |
| [`Hook`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L151) | Setup or teardown activity. |
| [`Create`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L153) | Construction of an observed client or object. |
| [`Call`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L155) | Explicitly captured application call. |
| [`Execution`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L157) | Observed Colibri pipeline run. |
| [`Log`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L159) | User-supplied message and optional data. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L143) | Write the value through a Serde serializer. |

## Function render_report

A self-contained report. Embedded data is only read as JSON. All dynamic UI text is rendered via DOM text nodes, including test names and stack traces.

`pub fn render_report(report: &RecorderReport) -> String` · [Source](../../../stellar-colibri-testkit/src/recorder/artifacts.rs#L95)

## Struct ResourceProfile

Resource and state evidence for a single simulation.

`pub struct ResourceProfile` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L402)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/schema.rs#L400).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`stage: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L404) | `""` | Simulation step identifier. |
| [`instructions: Option<u32>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L406) | `None` | Requested instruction budget. |
| [`disk_read_bytes: Option<u32>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L408) | `None` | Disk read budget in bytes. |
| [`write_bytes: Option<u32>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L410) | `None` | Write budget in bytes. |
| [`read_only_entries: Option<usize>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L412) | `None` | Count of read-only footprint entries. |
| [`read_write_entries: Option<usize>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L414) | `None` | Count of writable footprint entries. |
| [`min_resource_fee: Option<String>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L416) | `None` | Simulated minimum resource fee in decimal stroops. |
| [`restoration: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L418) | `None` | Restore preamble details when supplied. |
| [`events: Option<EventEvidence>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L420) | `None` | Observed simulation events. |
| [`ledger_changes: Option<LedgerChangesEvidence>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L422) | `None` | Predicted ledger entry changes. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L400) | Write the value through a Serde serializer. |

## Struct RunManifest

Run identity and lifecycle shared by the parent process and its journals.

`pub struct RunManifest` · [Source](../../../stellar-colibri-testkit/src/recorder/runner.rs#L25)

| Public field | Behavior |
| --- | --- |
| [`schema_version: u8`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L27) | Report format version. |
| [`run_id: String`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L29) | Unique identity used to reject unrelated fragments. |
| [`cwd: String`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L31) | Original runner working directory for resolving test paths. |
| [`started_at: String`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L33) | Start timestamp in RFC 3339. |
| [`ended_at: Option<String>`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L35) | Completion timestamp when the runner finished. |
| [`exit_code: Option<i32>`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L37) | Native command status when available. |
| [`html: Option<bool>`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L39) | Whether HTML output was requested. |
| [`runtime: Option<RunnerKind>`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L41) | Old Deno runs omit this field. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(cwd: &Path, html: bool) -> Self`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L45) | Create a Rust run with a fresh ID and start time. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L23) | Write the value through a Serde serializer. |

## Enum RunnerKind

Origin of native test verdicts used during aggregation.

`pub enum RunnerKind` · [Source](../../../stellar-colibri-testkit/src/recorder/runner.rs#L11)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/runner.rs#L9) selects `RunnerKind::Rust`.

| Variant and payload | Behavior |
| --- | --- |
| [`Rust`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L14) | Rust test harness output. |
| [`Deno`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L16) | Deno test run with JUnit results. |
| [`Node`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L18) | Node test runner evidence. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/runner.rs#L9) | Write the value through a Serde serializer. |

## Type alias Sanitizer

Optional application transform receiving an already bounded, redacted snapshot.

`pub type Sanitizer = dyn Fn(Value) -> Result<Value> + Send + Sync;` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L76)

## Constant SCHEMA_VERSION

Journal and report schema version understood by this implementation.

`pub const SCHEMA_VERSION: u8 = 1;` · [Source](../../../stellar-colibri-testkit/src/recorder/mod.rs#L23)

## Function snapshot

Examine owned JSON data only. No accessors, network handles, signers or object graphs are traversed. Byte arrays may be represented with [byte_summary].

`pub fn snapshot(value: &Value, limits: EvidenceLimits) -> Value` · [Source](../../../stellar-colibri-testkit/src/recorder/evidence.rs#L68)

## Struct StageEvidence

One recorded stage of a pipeline trace.

`pub struct StageEvidence` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L382)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L384) | Stage identifier. |
| [`started_at: String`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L386) | Start timestamp. |
| [`duration_ms: Option<f64>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L388) | Elapsed milliseconds when measured. |
| [`status: Status`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L390) | Terminal or intermediate stage status. |
| [`input: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L392) | Sanitized stage input when captured. |
| [`output: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L394) | Sanitized stage output when captured. |
| [`error: Option<Value>`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L396) | Captured failure when present. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L380) | Write the value through a Serde serializer. |

## Struct Statistics

Population statistics over the finite samples of one metric.

`pub struct Statistics` · [Source](../../../stellar-colibri-testkit/src/recorder/report.rs#L118)

| Public field | Behavior |
| --- | --- |
| [`count: usize`](../../../stellar-colibri-testkit/src/recorder/report.rs#L120) | Number of finite observations. |
| [`min: f64`](../../../stellar-colibri-testkit/src/recorder/report.rs#L122) | Smallest observation. |
| [`max: f64`](../../../stellar-colibri-testkit/src/recorder/report.rs#L124) | Largest observation. |
| [`mean: f64`](../../../stellar-colibri-testkit/src/recorder/report.rs#L126) | Arithmetic mean. |
| [`p50: f64`](../../../stellar-colibri-testkit/src/recorder/report.rs#L128) | Nearest-rank median. |
| [`p95: f64`](../../../stellar-colibri-testkit/src/recorder/report.rs#L130) | Nearest-rank 95th percentile. |
| [`variance: f64`](../../../stellar-colibri-testkit/src/recorder/report.rs#L132) | Population variance. |
| [`standard_deviation: f64`](../../../stellar-colibri-testkit/src/recorder/report.rs#L134) | Square root of the population variance. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/report.rs#L116) | Write the value through a Serde serializer. |

## Function statistics

Population variance by Welford's algorithm and nearest-rank percentiles.

`pub fn statistics(values: &[f64]) -> Option<Statistics>` · [Source](../../../stellar-colibri-testkit/src/recorder/report.rs#L137)

## Enum Status

Lifecycle state of a callback, execution or native test.

`pub enum Status` · [Source](../../../stellar-colibri-testkit/src/recorder/schema.rs#L164)

| Variant and payload | Behavior |
| --- | --- |
| [`Registered`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L166) | Registered before execution. |
| [`Running`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L168) | Started, without a recorded outcome yet. |
| [`Passed`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L170) | Finished successfully. |
| [`Failed`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L172) | Reported an error. |
| [`Skipped`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L174) | Explicitly skipped. |
| [`Unknown`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L176) | No conclusive outcome is available. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/schema.rs#L162) | Write the value through a Serde serializer. |

## Function summarize

The runner owns leaf-test status. Callback failures remain separately visible.

`pub fn summarize(report: &RecorderReport) -> Summary` · [Source](../../../stellar-colibri-testkit/src/recorder/report.rs#L93)

## Struct Summary

Leaf-test verdicts and pipeline execution totals, counted independently.

`pub struct Summary` · [Source](../../../stellar-colibri-testkit/src/recorder/report.rs#L61)

[Default implementation](../../../stellar-colibri-testkit/src/recorder/report.rs#L59).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`tests: usize`](../../../stellar-colibri-testkit/src/recorder/report.rs#L63) | `0` | Number of test records. |
| [`passed: usize`](../../../stellar-colibri-testkit/src/recorder/report.rs#L65) | `0` | Tests the underlying runner marked as passed. |
| [`failed: usize`](../../../stellar-colibri-testkit/src/recorder/report.rs#L67) | `0` | Tests the underlying runner marked as failed. |
| [`skipped: usize`](../../../stellar-colibri-testkit/src/recorder/report.rs#L69) | `0` | Tests the underlying runner skipped. |
| [`unknown: usize`](../../../stellar-colibri-testkit/src/recorder/report.rs#L71) | `0` | Tests without a conclusive native verdict. |
| [`executions: usize`](../../../stellar-colibri-testkit/src/recorder/report.rs#L73) | `0` | Observed pipeline executions. |
| [`execution_errors: usize`](../../../stellar-colibri-testkit/src/recorder/report.rs#L75) | `0` | Pipeline executions that failed, including errors handled by a passing test. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/recorder/report.rs#L59) | Write the value through a Serde serializer. |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri-testkit/src/recorder/report.rs#L78) | Format the value with the standard Rust display formatter. |

## Struct TestObserver

Test-file scope that attributes suites, callbacks, explicit calls and observed pipelines.

`pub struct TestObserver` · [Source](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L234)

| Public field | Behavior |
| --- | --- |
| [`file: String`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L236) | Test file used when reconciling this observer’s cases with runner output. |

| Method | Behavior |
| --- | --- |
| [`pub fn attach<'a, T: Observable>(&self, target: &'a mut T, options: &ObservationOptions) -> &'a mut T`](../../../stellar-colibri-testkit/src/recorder/listener.rs#L57) | Attach once per recorder, including to public wrappers around a contract. |
| [`pub fn listener(&self, options: &ObservationOptions) -> Arc<dyn PipelineObserver>`](../../../stellar-colibri-testkit/src/recorder/listener.rs#L67) | Construct a listener that attributes observed runs to this observer’s current scope. |
| [`pub fn create<T: Observable, E: Display>(&self, options: &ObservationOptions, factory: impl FnOnce() -> Result<T, E>) -> Result<T, E>`](../../../stellar-colibri-testkit/src/recorder/listener.rs#L75) | Construct, then observe the very same client instance. |
| [`pub fn report(&self) -> RecorderReport`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L320) | Snapshot the recorder shared by this observer and its child scopes. |
| [`pub fn flush(&self) -> Result<()>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L324) | Flush pending journal evidence for the shared recorder. |
| [`pub fn suite(&self, name: &str) -> Self`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L349) | Create a nested observer that attributes later records to a named suite. |
| [`pub fn skip(&self, name: &str)`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L361) | Record an explicitly skipped case without executing its body. |
| [`pub fn log(&self, message: &str, data: &Value)`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L378) | Attach a message and sanitized application data to the active scope. |
| [`pub async fn test<T, E: Display>(&self, name: &str, future: impl Future<Output = Result<T, E>>) -> Result<T, E>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L385) | Scope one explicit test. Callback status is separate from the native runner status. |
| [`pub async fn hook<T, E: Display>(&self, name: &str, future: impl Future<Output = Result<T, E>>) -> Result<T, E>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L393) | Observe an asynchronous setup or teardown callback without changing its result. |
| [`pub async fn capture_opaque<T, E: Display>(&self, name: &str, future: impl Future<Output = Result<T, E>>) -> Result<T, E>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L414) | Record a call without serializing its return value. Useful for typed receipts with raw envelopes, signing material, or non-Serialize objects. Attached pipelines still provide their configured execution details. |
| [`pub async fn capture<T: Serialize, E: Display>(&self, name: &str, future: impl Future<Output = Result<T, E>>) -> Result<T, E>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L424) | Observe an asynchronous call and capture its serializable result according to policy. |
| [`pub async fn capture_with<T: Serialize, E: Display>(&self, options: &ObservationOptions, future: impl Future<Output = Result<T, E>>) -> Result<T, E>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L433) | Capture a result with explicit naming and attribution metadata. |
| [`pub fn capture_sync<T: Serialize, E: Display>(&self, name: &str, call: impl FnOnce() -> Result<T, E>) -> Result<T, E>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L448) | Observe a synchronous fallible call under the current task scope. |
| [`pub fn construct<T, E: Display>(&self, options: &ObservationOptions, build: impl FnOnce() -> Result<T, E>) -> Result<T, E>`](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L473) | Observe a setup callback without serializing the constructed object. In particular, initializing accounts and credentials should never dump them. |

## Type alias TestRecorder

Test-facing name for the shared execution recorder.

`pub type TestRecorder = ExecutionRecorder;` · [Source](../../../stellar-colibri-testkit/src/recorder/runtime.rs#L89)

## Import TTO_REC_001

Re-export of [`stellar_colibri::error::codes::TTO_REC_001`](../runtime/error-codes.md#test-recorder). Both import paths refer to the same definition. [Import](../../../stellar-colibri-testkit/src/recorder/mod.rs#L40)

## Import TTO_REC_002

Re-export of [`stellar_colibri::error::codes::TTO_REC_002`](../runtime/error-codes.md#test-recorder). Both import paths refer to the same definition. [Import](../../../stellar-colibri-testkit/src/recorder/mod.rs#L40)
