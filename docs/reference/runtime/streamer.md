# stellar_colibri::streamer

[API reference](../README.md) · [Stream, checkpoint and resume](../../guides/streams.md)

Sequential live, archival and automatic RPC streams. `start` follows the live retention window and falls back to an explicitly configured archive. `start_live` and `start_archive` force a source. The limits are inclusive. Completion of a data callback is acknowledged only after the applicable checkpoint succeeds. Stop mid-ledger and resume from `RpcStreamer::next_ledger` to replay it. Consumers should be idempotent.

## On this page

**Type alias** [`CheckpointHandler`](#type-alias-checkpointhandler) · [`ErrorHandler`](#type-alias-errorhandler)

**Struct** [`IngestContext`](#struct-ingestcontext) · [`LiveIngestion`](#struct-liveingestion) · [`RpcStreamer`](#struct-rpcstreamer) · [`StartOptions`](#struct-startoptions) · [`StreamConfig`](#struct-streamconfig) · [`StreamedOperation`](#struct-streamedoperation) · [`StreamedTransaction`](#struct-streamedtransaction) · [`StreamHandle`](#struct-streamhandle) · [`StreamOptions`](#struct-streamoptions)

**Enum** [`Mode`](#enum-mode) · [`TransactionStatus`](#enum-transactionstatus)

**Trait** [`ArchiveIngestor`](#trait-archiveingestor) · [`DataHandler`](#trait-datahandler) · [`LiveIngestor`](#trait-liveingestor)

**Function** [`error_json`](#function-error_json) · [`operation_records`](#function-operation_records) · [`parse_ledger`](#function-parse_ledger) · [`transaction_records`](#function-transaction_records) · [`wait_for_stream`](#function-wait_for_stream)

**Import** [`CancellationToken`](#import-cancellationtoken)

## Trait ArchiveIngestor

Application-defined historical retrieval over an inclusive range.

`pub trait ArchiveIngestor<T>: Send + Sync` · [Source](../../../stellar-colibri/src/streamer/ingest.rs#L109)

| Method | Behavior |
| --- | --- |
| [`async fn ingest_archive(&self, context: &mut IngestContext<'_, T>, start: u32, stop: u32) -> Result<u32>`](../../../stellar-colibri/src/streamer/ingest.rs#L112) | Return the first unconsumed ledger. Persist completed ledgers through `context.complete_archive_ledger` before moving to the next one. |

## Import CancellationToken

Clones share a cancellation signal. Cancel to tell an in-flight operation to stop. Imported from `tokio_util::sync::CancellationToken`. [Import](../../../stellar-colibri/src/streamer/mod.rs#L30)

## Type alias CheckpointHandler

Asynchronous persistence callback taking the last completed ledger.

`pub type CheckpointHandler = Arc<dyn Fn(u32) -> BoxFuture<'static, Result<()>> + Send + Sync>;` · [Source](../../../stellar-colibri/src/streamer/config.rs#L183)

## Trait DataHandler

Implement a consumer directly or pass an async callback to `start`.

`pub trait DataHandler<T>: Send` · [Source](../../../stellar-colibri/src/streamer/ingest.rs#L35)

| Method | Behavior |
| --- | --- |
| [`async fn deliver(&mut self, data: T) -> Result<()>`](../../../stellar-colibri/src/streamer/ingest.rs#L37) | Process one record before the driver advances. |

**Available implementations**

- [`impl<T: Send + 'static, F, H> DataHandler<T> for H where F: Future<Output = Result<()>> + Send, H: FnMut(T) -> F + Send,`](../../../stellar-colibri/src/streamer/ingest.rs#L40)

## Function error_json

Produce the TypeScript stream error wire shape, including the cause's display text. Only serialize diagnostics that are safe to share.

`pub fn error_json(error: &ColibriError) -> Value` · [Source](../../../stellar-colibri/src/streamer/mod.rs#L201)

## Type alias ErrorHandler

Failure decision for a specific ledger. Return true to allow skipping it.

`pub type ErrorHandler = Arc<dyn Fn(&ColibriError, u32) -> bool + Send + Sync>;` · [Source](../../../stellar-colibri/src/streamer/config.rs#L185)

## Struct IngestContext

A fresh view of the active run. The driver awaits each callback, so the consumer can apply backpressure and reject a record before its checkpoint.

`pub struct IngestContext<'a, T>` · [Source](../../../stellar-colibri/src/streamer/ingest.rs#L52)

| Public field | Behavior |
| --- | --- |
| [`rpc: &'a RpcClient`](../../../stellar-colibri/src/streamer/ingest.rs#L54) | Transport selected for this part of the run. |
| [`settings: &'a StreamOptions`](../../../stellar-colibri/src/streamer/ingest.rs#L56) | Stream-level limits and pacing. |
| [`options: &'a StartOptions`](../../../stellar-colibri/src/streamer/ingest.rs#L58) | Bounds and hooks supplied to this run. |
| [`passphrase: Option<&'a str>`](../../../stellar-colibri/src/streamer/ingest.rs#L60) | Explicit network passphrase when available. |

| Method | Behavior |
| --- | --- |
| [`pub fn signal(&self) -> &CancellationToken`](../../../stellar-colibri/src/streamer/ingest.rs#L67) | Borrow the active run’s cancellation token. |
| [`pub fn is_running(&self) -> bool`](../../../stellar-colibri/src/streamer/ingest.rs#L71) | Check the run before starting more work or delivering another record. |
| [`pub async fn emit(&mut self, value: T) -> Result<()>`](../../../stellar-colibri/src/streamer/ingest.rs#L75) | Await the consumer and propagate its decision before advancing. |
| [`pub fn wait(&self, interval: Duration) -> impl Future<Output = ()> + Send + '_`](../../../stellar-colibri/src/streamer/ingest.rs#L79) | Wait for an interval or an earlier stop request. |
| [`pub async fn complete_archive_ledger(&mut self, ledger: u32) -> Result<()>`](../../../stellar-colibri/src/streamer/ingest.rs#L83) | Persist any due checkpoint before advancing the archive cursor past a ledger. |
| [`pub fn allows_skip(&mut self, error: &ColibriError, ledger: u32) -> bool`](../../../stellar-colibri/src/streamer/ingest.rs#L90) | Evaluate a failure only once, including at the archive to live boundary. |

## Struct LiveIngestion

Progress decision returned by a custom live ingestor.

`pub struct LiveIngestion` · [Source](../../../stellar-colibri/src/streamer/ingest.rs#L6)

| Public field | Behavior |
| --- | --- |
| [`next_ledger: u32`](../../../stellar-colibri/src/streamer/ingest.rs#L8) | First ledger to request on the next iteration. |
| [`should_wait: bool`](../../../stellar-colibri/src/streamer/ingest.rs#L10) | Request the ledger wait before continuing. |
| [`hit_stop_ledger: bool`](../../../stellar-colibri/src/streamer/ingest.rs#L12) | Whether this ingestion reached the inclusive upper bound. |

| Method | Behavior |
| --- | --- |
| [`pub const fn resume(next_ledger: u32, should_wait: bool) -> Self`](../../../stellar-colibri/src/streamer/ingest.rs#L16) | Advance to the specified ledger, optionally after the tip wait. |
| [`pub const fn stop(next_ledger: u32) -> Self`](../../../stellar-colibri/src/streamer/ingest.rs#L24) | Mark a bounded run complete and record the first unconsumed ledger. |

## Trait LiveIngestor

Application-defined live data retrieval for a running streamer.

`pub trait LiveIngestor<T>: Send + Sync` · [Source](../../../stellar-colibri/src/streamer/ingest.rs#L98)

| Method | Behavior |
| --- | --- |
| [`async fn ingest_live(&self, context: &mut IngestContext<'_, T>, ledger: u32, stop: Option<u32>) -> Result<LiveIngestion>`](../../../stellar-colibri/src/streamer/ingest.rs#L100) | Process the requested live position and report progress or a stop decision. |

## Enum Mode

Source selection policy for one stream run.

`pub enum Mode` · [Source](../../../stellar-colibri/src/streamer/mod.rs#L47)

| Variant and payload | Behavior |
| --- | --- |
| [`Live`](../../../stellar-colibri/src/streamer/mod.rs#L49) | Use only the live RPC service. |
| [`Archive`](../../../stellar-colibri/src/streamer/mod.rs#L51) | Read a bounded range through the archive service. |
| [`Auto`](../../../stellar-colibri/src/streamer/mod.rs#L53) | Use archive history when needed before continuing on the live service. |

## Function operation_records

Collect operation records sharing a single parent ledger.

`pub fn operation_records(ledger: &Ledger) -> Result<Vec<StreamedOperation>>` · [Source](../../../stellar-colibri/src/streamer/records.rs#L109)

## Function parse_ledger

Bind ledger transaction envelopes using the configured passphrase or a successful discovery cached on this RPC, including clones of that client.

`pub async fn parse_ledger(rpc: &RpcClient, entry: Value, passphrase: Option<&str>) -> Result<Ledger>` · [Source](../../../stellar-colibri/src/streamer/ledgers.rs#L17)

## Struct RpcStreamer

Single-active-run streamer with explicit progress, backpressure and cancellation.

`pub struct RpcStreamer<T>` · [Source](../../../stellar-colibri/src/streamer/mod.rs#L57)

| Method | Behavior |
| --- | --- |
| `RpcStreamer<Event>` · [`pub fn event(config: impl Into<StreamConfig>, filters: Vec<EventFilter>) -> Result<Self>`](../../../stellar-colibri/src/streamer/events.rs#L126) | Stream matching contract and system events through live RPC or archive ledger metadata. |
| `RpcStreamer<Ledger>` · [`pub fn ledger(config: impl Into<StreamConfig>) -> Result<Self>`](../../../stellar-colibri/src/streamer/ledgers.rs#L171) | Stream complete ledgers including empty ones. |
| `RpcStreamer<StreamedTransaction>` · [`pub fn transaction(config: impl Into<StreamConfig>) -> Result<Self>`](../../../stellar-colibri/src/streamer/ledgers.rs#L177) | Stream a record for each applied transaction. |
| `RpcStreamer<StreamedOperation>` · [`pub fn operation(config: impl Into<StreamConfig>) -> Result<Self>`](../../../stellar-colibri/src/streamer/ledgers.rs#L183) | Stream operations in ledger, transaction and operation order. |
| [`pub fn new(config: impl Into<StreamConfig>) -> Result<Self>`](../../../stellar-colibri/src/streamer/mod.rs#L80) | Construct a custom streamer. Install the required ingestors before running. |
| [`pub fn with_live_ingestor(self, ingestor: impl LiveIngestor<T> + 'static) -> Self`](../../../stellar-colibri/src/streamer/mod.rs#L99) | Install a handler for live ledger ingestion. |
| [`pub fn with_archive_ingestor(self, ingestor: impl ArchiveIngestor<T> + 'static) -> Self`](../../../stellar-colibri/src/streamer/mod.rs#L105) | Install a handler for historical range ingestion. |
| [`pub fn with_ingestor(self, ingestor: impl LiveIngestor<T> + ArchiveIngestor<T> + 'static) -> Self`](../../../stellar-colibri/src/streamer/mod.rs#L111) | Share one implementation across both ingestion modes. |
| [`pub fn rpc(&self) -> &RpcClient`](../../../stellar-colibri/src/streamer/mod.rs#L121) | Borrow the live RPC transport. |
| [`pub fn archive_rpc(&self) -> Option<&RpcClient>`](../../../stellar-colibri/src/streamer/mod.rs#L125) | Inspect the optional archive transport. |
| [`pub fn set_archive_rpc(&mut self, archive: RpcClient) -> Result<()>`](../../../stellar-colibri/src/streamer/mod.rs#L129) | Set the archive client once. |
| [`pub fn set_archive_url(&mut self, url: &str, allow_http: bool) -> Result<()>`](../../../stellar-colibri/src/streamer/mod.rs#L137) | Explicitly replace the archive after validating its endpoint. |
| [`pub fn options(&self) -> &StreamOptions`](../../../stellar-colibri/src/streamer/mod.rs#L142) | Borrow the validated timing and page limits. |
| [`pub fn handle(&self) -> StreamHandle`](../../../stellar-colibri/src/streamer/mod.rs#L146) | Clone a control handle for use from another task. |
| [`pub fn stop(&self)`](../../../stellar-colibri/src/streamer/mod.rs#L150) | Signal the active run to stop cooperatively. |
| [`pub fn is_running(&self) -> bool`](../../../stellar-colibri/src/streamer/mod.rs#L154) | Whether a run is active and has yet to receive cancellation. |
| [`pub fn next_ledger(&self) -> Option<u32>`](../../../stellar-colibri/src/streamer/mod.rs#L159) | First unconsumed ledger when known. This in-memory cursor can lead the durable checkpoint. |
| [`pub async fn start<F: Future<Output = Result<()>> + Send>(&self, options: StartOptions, on_data: impl FnMut(T) -> F + Send) -> Result<()>`](../../../stellar-colibri/src/streamer/mod.rs#L165) | Consume records using automatic archive and live source selection. |
| [`pub async fn start_live<F: Future<Output = Result<()>> + Send>(&self, options: StartOptions, on_data: impl FnMut(T) -> F + Send) -> Result<()>`](../../../stellar-colibri/src/streamer/mod.rs#L173) | Consume from the live RPC only and await each callback in sequence. |
| [`pub async fn start_archive<F: Future<Output = Result<()>> + Send>(&self, options: StartOptions, on_data: impl FnMut(T) -> F + Send) -> Result<()>`](../../../stellar-colibri/src/streamer/mod.rs#L181) | Consume a bounded historical range from the archive. |
| [`pub async fn start_with(&self, mode: Mode, options: StartOptions, handler: &mut dyn DataHandler<T>) -> Result<()>`](../../../stellar-colibri/src/streamer/mod.rs#L189) | Run with a stateful consumer, including borrowed state without a mutex. |

## Struct StartOptions

Inclusive range and optional hooks. Checkpoints name completed ledgers, while `next_ledger()` names the first ledger to request on resume. Persist a completed sequence after the handler's effects are durable. Resume with the next ledger. With an interval of ten, checkpoints fall on multiples of ten, regardless of the first sequence in this run. Replayed records need a stable identity for deduplication.

`pub struct StartOptions` · [Source](../../../stellar-colibri/src/streamer/config.rs#L205)

[Default implementation](../../../stellar-colibri/src/streamer/config.rs#L219).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`start_ledger: Option<u32>`](../../../stellar-colibri/src/streamer/config.rs#L207) | `None` | First ledger to process, inclusive. |
| [`stop_ledger: Option<u32>`](../../../stellar-colibri/src/streamer/config.rs#L209) | `None` | Last ledger to process, inclusive. Omit to keep following live data. |
| [`signal: CancellationToken`](../../../stellar-colibri/src/streamer/config.rs#L211) | `CancellationToken::new()` | External cancellation signal for this run. |
| [`checkpoint_interval: u32`](../../../stellar-colibri/src/streamer/config.rs#L215) | `100` | Checkpoint at ledger multiples of this interval, defaulting to 100. |
| [`on_error: Option<ErrorHandler>`](../../../stellar-colibri/src/streamer/config.rs#L217) | `None` | Optional skip decision for recoverable ledger failures. |
| [`on_checkpoint: Option<CheckpointHandler>`](../../../stellar-colibri/src/streamer/config.rs#L213) | `None` | Optional durable progress writer. |

| Method | Behavior |
| --- | --- |
| [`pub fn range(start: u32, stop: u32) -> Self`](../../../stellar-colibri/src/streamer/config.rs#L233) | Consume a fixed range including both endpoints. |
| [`pub fn from_ledger(start: u32) -> Self`](../../../stellar-colibri/src/streamer/config.rs#L241) | Follow the stream from a specified ledger without a fixed upper bound. |
| [`pub fn with_signal(self, signal: CancellationToken) -> Self`](../../../stellar-colibri/src/streamer/config.rs#L249) | Attach a caller-owned cancellation token. |
| [`pub fn on_error(self, handler: impl Fn(&ColibriError, u32) -> bool + Send + Sync + 'static) -> Self`](../../../stellar-colibri/src/streamer/config.rs#L256) | Returning true permits a failed ledger to be skipped. Save the failure before returning. A checkpoint failure never calls this hook. |
| [`pub fn on_checkpoint<F: Future<Output = Result<()>> + Send + 'static>(self, interval: u32, handler: impl Fn(u32) -> F + Send + Sync + 'static) -> Self`](../../../stellar-colibri/src/streamer/config.rs#L266) | Save completed ledgers divisible by the interval. Stopping never forces an extra checkpoint. |
| [`pub fn allows_skip(&self, error: &ColibriError, ledger: u32) -> bool`](../../../stellar-colibri/src/streamer/config.rs#L277) | Ask the configured handler about skipping a failed ledger. Checkpoint failures cannot be skipped. |
| [`pub async fn checkpoint(&self, ledger: u32) -> Result<()>`](../../../stellar-colibri/src/streamer/config.rs#L283) | Persist a due checkpoint and return `RPC_023` with the cause on rejection. |

## Struct StreamConfig

Provide exactly one live source. Network configurations supply their identity. Raw URLs and injected RPCs discover it once on the first ledger. Set `passphrase` to bind an injected transport to a known network.

`pub struct StreamConfig` · [Source](../../../stellar-colibri/src/streamer/config.rs#L47)

[Default implementation](../../../stellar-colibri/src/streamer/config.rs#L46).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`rpc: Option<RpcClient>`](../../../stellar-colibri/src/streamer/config.rs#L49) | `None` | Existing live RPC transport. |
| [`rpc_url: Option<String>`](../../../stellar-colibri/src/streamer/config.rs#L51) | `None` | URL for constructing a live transport. |
| [`allow_http: Option<bool>`](../../../stellar-colibri/src/streamer/config.rs#L53) | `None` | Permit plaintext HTTP for the explicit live URL. |
| [`network: Option<NetworkConfig>`](../../../stellar-colibri/src/streamer/config.rs#L55) | `None` | Network supplying the live endpoint and signing identity. |
| [`archive_rpc: Option<RpcClient>`](../../../stellar-colibri/src/streamer/config.rs#L57) | `None` | Optional separate historical transport. |
| [`archive_rpc_url: Option<String>`](../../../stellar-colibri/src/streamer/config.rs#L59) | `None` | Optional URL for constructing a historical transport. |
| [`archive_allow_http: Option<bool>`](../../../stellar-colibri/src/streamer/config.rs#L61) | `None` | Override the HTTP policy for the archive URL. |
| [`passphrase: Option<String>`](../../../stellar-colibri/src/streamer/config.rs#L63) | `None` | Passphrase for associating envelopes with transaction results. |
| [`options: StreamOptions`](../../../stellar-colibri/src/streamer/config.rs#L65) | `StreamOptions::default()` | Page size and timing settings for all runs. |

| Method | Behavior |
| --- | --- |
| [`pub fn with_archive(self, archive: RpcClient) -> Self`](../../../stellar-colibri/src/streamer/config.rs#L102) | Supply an existing archive client. |
| [`pub fn with_options(self, options: StreamOptions) -> Self`](../../../stellar-colibri/src/streamer/config.rs#L108) | Replace the pagination and waiting policy. |
| [`pub fn resolve_live(&self) -> Result<RpcClient>`](../../../stellar-colibri/src/streamer/config.rs#L117) | Validate the choice of a single live source and return its transport. |
| [`pub fn resolve_archive(&self) -> Result<Option<RpcClient>>`](../../../stellar-colibri/src/streamer/config.rs#L141) | Resolve the optional archive client and reject competing archive inputs. |
| [`pub fn set_rpc(&mut self, rpc: RpcClient) -> Result<()>`](../../../stellar-colibri/src/streamer/mod.rs#L69) | Configure a previously unconfigured live client. |

**Conversions and other implementations**

- [`impl From<&Client> for StreamConfig`](../../../stellar-colibri/src/streamer/config.rs#L83)
- [`impl From<&str> for StreamConfig`](../../../stellar-colibri/src/streamer/config.rs#L91)
- [`impl From<NetworkConfig> for StreamConfig`](../../../stellar-colibri/src/streamer/config.rs#L75)
- [`impl From<RpcClient> for StreamConfig`](../../../stellar-colibri/src/streamer/config.rs#L67)

## Struct StreamedOperation

An operation carries all fields of its transaction via `Deref`.

`pub struct StreamedOperation` · [Source](../../../stellar-colibri/src/streamer/records.rs#L74)

| Method | Behavior |
| --- | --- |
| [`pub fn operation_index(&self) -> usize`](../../../stellar-colibri/src/streamer/records.rs#L86) | Zero-based operation index within the transaction. |
| [`pub fn parsed_operation(&self) -> LedgerOperation<'_>`](../../../stellar-colibri/src/streamer/records.rs#L91) | Recreate a borrowed view retaining access to effective source and transaction metadata. |
| [`pub fn operation(&self) -> &Operation`](../../../stellar-colibri/src/streamer/records.rs#L98) | Borrow the original native XDR operation. |

**Conversions and other implementations**

- [`impl Deref for StreamedOperation`](../../../stellar-colibri/src/streamer/records.rs#L78)

## Struct StreamedTransaction

A retainable transaction record. Clones share the ledger rather than cloning its XDR. The association and hash are verified before delivery.

`pub struct StreamedTransaction` · [Source](../../../stellar-colibri/src/streamer/records.rs#L17)

| Method | Behavior |
| --- | --- |
| [`pub fn ledger(&self) -> &Ledger`](../../../stellar-colibri/src/streamer/records.rs#L37) | Borrow the shared parent ledger. |
| [`pub fn ledger_sequence(&self) -> u32`](../../../stellar-colibri/src/streamer/records.rs#L41) | Sequence of the ledger containing this transaction. |
| [`pub fn ledger_hash(&self) -> &str`](../../../stellar-colibri/src/streamer/records.rs#L45) | Parent ledger hash as hexadecimal text. |
| [`pub fn ledger_close_time(&self) -> i64`](../../../stellar-colibri/src/streamer/records.rs#L49) | Ledger close time in Unix seconds. |
| [`pub fn transaction_hash(&self) -> &str`](../../../stellar-colibri/src/streamer/records.rs#L53) | Hash of the transaction as hexadecimal text. |
| [`pub fn transaction_index(&self) -> usize`](../../../stellar-colibri/src/streamer/records.rs#L57) | Zero-based position among the applied transactions. |
| [`pub fn transaction_status(&self) -> TransactionStatus`](../../../stellar-colibri/src/streamer/records.rs#L61) | Confirmation status including any fee-bump inner result. |
| [`pub fn transaction(&self) -> LedgerTransaction<'_>`](../../../stellar-colibri/src/streamer/records.rs#L65) | Borrow a parsed transaction view into the retained ledger. |

## Struct StreamHandle

Clone a handle when stopping a stream from a consumer or another task. A stopped run stays exclusive until its callbacks and checkpoints settle.

`pub struct StreamHandle(/* private fields */);` · [Source](../../../stellar-colibri/src/streamer/state.rs#L7)

[Default implementation](../../../stellar-colibri/src/streamer/state.rs#L6).

| Method | Behavior |
| --- | --- |
| [`pub fn is_running(&self) -> bool`](../../../stellar-colibri/src/streamer/state.rs#L20) | Whether a run is active and has yet to receive cancellation. |
| [`pub fn next_ledger(&self) -> Option<u32>`](../../../stellar-colibri/src/streamer/state.rs#L27) | Inspect the first unconsumed ledger known to this handle. |
| [`pub fn stop(&self)`](../../../stellar-colibri/src/streamer/state.rs#L31) | Cancel the current run without cancelling the caller’s parent token. |

## Struct StreamOptions

Settings for a single polling loop. Live data is paged one ledger at a time, with a separate pacing interval for historical reads.

`pub struct StreamOptions` · [Source](../../../stellar-colibri/src/streamer/config.rs#L7)

[Default implementation](../../../stellar-colibri/src/streamer/config.rs#L19).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`limit: u32`](../../../stellar-colibri/src/streamer/config.rs#L9) | `10` | Maximum page size requested by the stream. Defaults to ten. |
| [`wait_ledger_interval: Duration`](../../../stellar-colibri/src/streamer/config.rs#L11) | `Duration::from_secs(5)` | Delay before checking for a new ledger at the tip. |
| [`paging_interval: Duration`](../../../stellar-colibri/src/streamer/config.rs#L13) | `Duration::from_millis(100)` | Delay between pages during live ingestion. |
| [`archival_interval: Duration`](../../../stellar-colibri/src/streamer/config.rs#L15) | `Duration::from_millis(500)` | Delay between archive requests. |
| [`skip_ledger_wait_if_behind: bool`](../../../stellar-colibri/src/streamer/config.rs#L17) | `false` | Avoid the tip delay when the live reader knows more ledgers are available. |

| Method | Behavior |
| --- | --- |
| [`pub fn validate(&self) -> Result<()>`](../../../stellar-colibri/src/streamer/config.rs#L32) | Require positive page capacity and a paging delay no longer than the tip delay. |

## Function transaction_records

Collect transaction records sharing a single parent ledger.

`pub fn transaction_records(ledger: &Ledger) -> Result<Vec<StreamedTransaction>>` · [Source](../../../stellar-colibri/src/streamer/records.rs#L103)

## Enum TransactionStatus

Ledger outcome of the transaction containing a streamed record.

`pub enum TransactionStatus` · [Source](../../../stellar-colibri/src/streamer/records.rs#L7)

| Variant and payload | Behavior |
| --- | --- |
| [`Success`](../../../stellar-colibri/src/streamer/records.rs#L9) | Transaction completed successfully. |
| [`Failed`](../../../stellar-colibri/src/streamer/records.rs#L11) | Transaction was applied with a failure. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/streamer/records.rs#L5) | Write the value through a Serde serializer. |

## Function wait_for_stream

Wake immediately on stop, including when cancellation preceded the wait.

`pub async fn wait_for_stream(delay: Duration, signal: &CancellationToken)` · [Source](../../../stellar-colibri/src/streamer/state.rs#L76)
