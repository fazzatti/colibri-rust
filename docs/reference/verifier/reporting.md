# stellar_colibri_verify::reporting

[API reference](../README.md) · [Select an artifact and interpret the report](../../guides/evidence.md)

Structured events, bounded diagnostics and atomic evidence exports.

## On this page

**Struct** [`BoundedVerificationLogCollector`](#struct-boundedverificationlogcollector) · [`BuildVerificationFailureReport`](#struct-buildverificationfailurereport) · [`RecordVerificationLogInput`](#struct-recordverificationloginput) · [`VerificationLogging`](#struct-verificationlogging)

**Enum** [`FailureStatus`](#enum-failurestatus) · [`VerificationLogFormat`](#enum-verificationlogformat)

**Trait** [`VerificationEvidenceDocument`](#trait-verificationevidencedocument) · [`VerificationLogger`](#trait-verificationlogger)

**Function** [`record_verification_log`](#function-record_verification_log) · [`render_text_event`](#function-render_text_event) · [`serialize_build_verification_error`](#function-serialize_build_verification_error) · [`write_verification_evidence`](#function-write_verification_evidence) · [`write_verification_logs`](#function-write_verification_logs)

## Struct BoundedVerificationLogCollector

In-memory sink that keeps the first events up to a fixed capacity.

`pub struct BoundedVerificationLogCollector` · [Source](../../../stellar-colibri-verify/src/reporting/mod.rs#L29)

[Default implementation](../../../stellar-colibri-verify/src/reporting/mod.rs#L33) selects `BoundedVerificationLogCollector::new(256)`.

| Method | Behavior |
| --- | --- |
| [`pub fn new(maximum: usize) -> Self`](../../../stellar-colibri-verify/src/reporting/mod.rs#L40) | Set the event capacity, with a minimum of one. |
| [`pub fn events(&self) -> Vec<VerificationLogEvent>`](../../../stellar-colibri-verify/src/reporting/mod.rs#L47) | Clone the events retained so far in arrival order. |

**Conversions and other implementations**

- [`impl VerificationLogger for BoundedVerificationLogCollector`](../../../stellar-colibri-verify/src/reporting/mod.rs#L52)

## Struct BuildVerificationFailureReport

Diagnostic with any evidence and log entries preserved by the failing stage.

`pub struct BuildVerificationFailureReport` · [Source](../../../stellar-colibri-verify/src/reporting/error.rs#L68)

| Public field | Behavior |
| --- | --- |
| [`status: FailureStatus`](../../../stellar-colibri-verify/src/reporting/error.rs#L70) | Machine-readable failure discriminator. |
| [`error: Value`](../../../stellar-colibri-verify/src/reporting/error.rs#L72) | Serialized domain error. |
| [`evidence: Option<ContractBuildVerificationEvidence>`](../../../stellar-colibri-verify/src/reporting/error.rs#L74) | Partial evidence if the run reached an evidence-producing stage. |
| [`logs: Vec<VerificationLogEvent>`](../../../stellar-colibri-verify/src/reporting/error.rs#L76) | Structured events retained by the failing run. |

| Method | Behavior |
| --- | --- |
| [`pub fn from_error(error: &ColibriError) -> Self`](../../../stellar-colibri-verify/src/reporting/error.rs#L80) | Recover available report fields from a domain error. |
| [`pub fn with_fallback(error: &ColibriError, fallback: Option<&ContractBuildVerificationEvidence>) -> Self`](../../../stellar-colibri-verify/src/reporting/error.rs#L86) | Keep large context in one place when exporting a failure. When a successful verification could not be written, keep its evidence too. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/reporting/error.rs#L67) | Write the value through a Serde serializer. |

**Conversions and other implementations**

- [`impl VerificationEvidenceDocument for BuildVerificationFailureReport`](../../../stellar-colibri-verify/src/reporting/writer.rs#L32)

## Enum FailureStatus

Failure discriminator used in serialized reports.

`pub enum FailureStatus` · [Source](../../../stellar-colibri-verify/src/reporting/error.rs#L61)

| Variant and payload | Behavior |
| --- | --- |
| [`Failed`](../../../stellar-colibri-verify/src/reporting/error.rs#L63) | Verification terminated before obtaining a comparison result. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/reporting/error.rs#L59) | Write the value through a Serde serializer. |

## Function record_verification_log

Notify the sink and return an updated, bounded copy of the log.

`pub async fn record_verification_log(input: RecordVerificationLogInput<'_>) -> Result<Vec<VerificationLogEvent>>` · [Source](../../../stellar-colibri-verify/src/reporting/mod.rs#L115)

## Struct RecordVerificationLogInput

New event, preceding events and policies for a single append.

`pub struct RecordVerificationLogInput<'a>` · [Source](../../../stellar-colibri-verify/src/reporting/mod.rs#L104)

| Public field | Behavior |
| --- | --- |
| [`event: VerificationLogEvent`](../../../stellar-colibri-verify/src/reporting/mod.rs#L106) | Event to forward and record. |
| [`logs: &'a [VerificationLogEvent]`](../../../stellar-colibri-verify/src/reporting/mod.rs#L108) | Current log entries, left unchanged. |
| [`limits: &'a BuildVerificationLimits`](../../../stellar-colibri-verify/src/reporting/mod.rs#L110) | Event and message budgets. |
| [`logging: &'a VerificationLogging`](../../../stellar-colibri-verify/src/reporting/mod.rs#L112) | Sink and error propagation policy. |

## Function render_text_event

Render a single progress line with optional structured details.

`pub fn render_text_event(event: &VerificationLogEvent) -> String` · [Source](../../../stellar-colibri-verify/src/reporting/writer.rs#L60)

## Function serialize_build_verification_error

Convert a verification error to a structured JSON diagnostic.

`pub fn serialize_build_verification_error(error: &ColibriError) -> Value` · [Source](../../../stellar-colibri-verify/src/reporting/error.rs#L38)

## Trait VerificationEvidenceDocument

Value that can supply a JSON verification record.

`pub trait VerificationEvidenceDocument: Sync` · [Source](../../../stellar-colibri-verify/src/reporting/writer.rs#L18)

| Method | Behavior |
| --- | --- |
| [`fn document(&self) -> Value`](../../../stellar-colibri-verify/src/reporting/writer.rs#L20) | Return the complete document to serialize. |

**Available implementations**

- [`impl VerificationEvidenceDocument for BuildVerificationFailureReport`](../../../stellar-colibri-verify/src/reporting/writer.rs#L32)
- [`impl VerificationEvidenceDocument for ContractBuildVerificationEvidence`](../../../stellar-colibri-verify/src/reporting/writer.rs#L22)
- [`impl VerificationEvidenceDocument for ContractBuildVerificationResult`](../../../stellar-colibri-verify/src/reporting/writer.rs#L27)

## Enum VerificationLogFormat

On-disk representation for progress events.

`pub enum VerificationLogFormat` · [Source](../../../stellar-colibri-verify/src/reporting/writer.rs#L10)

[Default implementation](../../../stellar-colibri-verify/src/reporting/writer.rs#L8) selects `VerificationLogFormat::Jsonl`.

| Variant and payload | Behavior |
| --- | --- |
| [`Jsonl`](../../../stellar-colibri-verify/src/reporting/writer.rs#L13) | One JSON object per line. |
| [`Text`](../../../stellar-colibri-verify/src/reporting/writer.rs#L15) | Readable timestamps, levels, stage names and messages. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/reporting/writer.rs#L8) | Write the value through a Serde serializer. |

## Trait VerificationLogger

Receive progress independently of the retained report.

`pub trait VerificationLogger: Send + Sync` · [Source](../../../stellar-colibri-verify/src/reporting/mod.rs#L15)

| Method | Behavior |
| --- | --- |
| [`async fn log(&self, event: &VerificationLogEvent) -> Result<()>`](../../../stellar-colibri-verify/src/reporting/mod.rs#L17) | Process a single structured event. |

**Available implementations**

- [`impl VerificationLogger for BoundedVerificationLogCollector`](../../../stellar-colibri-verify/src/reporting/mod.rs#L52)

## Struct VerificationLogging

Optional progress sink with configurable handling of sink errors.

`pub struct VerificationLogging` · [Source](../../../stellar-colibri-verify/src/reporting/mod.rs#L21)

[Default implementation](../../../stellar-colibri-verify/src/reporting/mod.rs#L20).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`logger: Option<Arc<dyn VerificationLogger>>`](../../../stellar-colibri-verify/src/reporting/mod.rs#L23) | `None` | Custom recipient of verification events. |
| [`strict: bool`](../../../stellar-colibri-verify/src/reporting/mod.rs#L25) | `false` | Propagate logger failures to the verification pipeline. |

| Method | Behavior |
| --- | --- |
| [`pub async fn record(&self, logs: &mut Vec<VerificationLogEvent>, event: VerificationLogEvent, limits: &BuildVerificationLimits) -> Result<()>`](../../../stellar-colibri-verify/src/reporting/mod.rs#L71) | Forward an already bounded event, then append it or one stable marker. |

## Function write_verification_evidence

Write a pretty-printed UTF-8 JSON document with a final newline.

`pub async fn write_verification_evidence(path: &Path, value: &dyn VerificationEvidenceDocument) -> Result<()>` · [Source](../../../stellar-colibri-verify/src/reporting/writer.rs#L51)

## Function write_verification_logs

Persist events in the requested format in the supplied order.

`pub async fn write_verification_logs(path: &Path, events: &[VerificationLogEvent], format: VerificationLogFormat) -> Result<()>` · [Source](../../../stellar-colibri-verify/src/reporting/writer.rs#L78)
