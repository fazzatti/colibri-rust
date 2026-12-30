use super::*;
use crate::{Client, NetworkConfig, network::Endpoints};

/// Settings for a single polling loop. Live data is paged one ledger at a
/// time, with a separate pacing interval for historical reads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StreamOptions {
    /// Maximum page size requested by the stream. Defaults to ten.
    pub limit: u32,
    /// Delay before checking for a new ledger at the tip.
    pub wait_ledger_interval: Duration,
    /// Delay between pages during live ingestion.
    pub paging_interval: Duration,
    /// Delay between archive requests.
    pub archival_interval: Duration,
    /// Avoid the tip delay when the live reader knows more ledgers are available.
    pub skip_ledger_wait_if_behind: bool,
}
impl Default for StreamOptions {
    fn default() -> Self {
        Self {
            limit: 10,
            wait_ledger_interval: Duration::from_secs(5),
            paging_interval: Duration::from_millis(100),
            archival_interval: Duration::from_millis(500),
            skip_ledger_wait_if_behind: false,
        }
    }
}
impl StreamOptions {
    /// Require positive page capacity and a paging delay no longer than the tip delay.
    pub fn validate(&self) -> Result<()> {
        if self.paging_interval > self.wait_ledger_interval {
            return Err(RPC_001.error("The paging interval exceeds the ledger interval"));
        }
        if self.limit == 0 {
            return Err(RPC_001.error("A page must allow at least one record"));
        }
        Ok(())
    }
}

/// Provide exactly one live source. Network configurations supply their
/// identity. Raw URLs and injected RPCs discover it once on the first ledger.
/// Set `passphrase` to bind an injected transport to a known network.
#[derive(Clone, Default)]
pub struct StreamConfig {
    /// Existing live RPC transport.
    pub rpc: Option<RpcClient>,
    /// URL for constructing a live transport.
    pub rpc_url: Option<String>,
    /// Permit plaintext HTTP for the explicit live URL.
    pub allow_http: Option<bool>,
    /// Network supplying the live endpoint and signing identity.
    pub network: Option<NetworkConfig>,
    /// Optional separate historical transport.
    pub archive_rpc: Option<RpcClient>,
    /// Optional URL for constructing a historical transport.
    pub archive_rpc_url: Option<String>,
    /// Override the HTTP policy for the archive URL.
    pub archive_allow_http: Option<bool>,
    /// Passphrase for associating envelopes with transaction results.
    pub passphrase: Option<String>,
    /// Page size and timing settings for all runs.
    pub options: StreamOptions,
}
impl From<RpcClient> for StreamConfig {
    fn from(rpc: RpcClient) -> Self {
        Self {
            rpc: Some(rpc),
            ..Default::default()
        }
    }
}
impl From<NetworkConfig> for StreamConfig {
    fn from(network: NetworkConfig) -> Self {
        Self {
            network: Some(network),
            ..Default::default()
        }
    }
}
impl From<&Client> for StreamConfig {
    fn from(client: &Client) -> Self {
        Self {
            passphrase: Some(client.passphrase().into()),
            ..client.rpc().clone().into()
        }
    }
}
impl From<&str> for StreamConfig {
    fn from(url: &str) -> Self {
        Self {
            rpc_url: Some(url.into()),
            ..Default::default()
        }
    }
}
impl StreamConfig {
    /// Supply an existing archive client.
    #[must_use]
    pub fn with_archive(mut self, archive: RpcClient) -> Self {
        self.archive_rpc = Some(archive);
        self
    }
    /// Replace the pagination and waiting policy.
    #[must_use]
    pub fn with_options(mut self, options: StreamOptions) -> Self {
        self.options = options;
        self
    }
    fn http_allowed(&self) -> bool {
        self.allow_http
            .unwrap_or_else(|| self.network.as_ref().is_some_and(NetworkConfig::allow_http))
    }
    /// Validate the choice of a single live source and return its transport.
    pub fn resolve_live(&self) -> Result<RpcClient> {
        let count = [
            self.rpc.is_some(),
            self.network.is_some(),
            self.rpc_url.is_some(),
        ]
        .into_iter()
        .filter(|v| *v)
        .count();
        if count != 1 || (self.allow_http.is_some() && self.rpc_url.is_none()) {
            return Err(RPC_019.failure());
        }
        if let Some(rpc) = &self.rpc {
            return Ok(rpc.clone());
        }
        let url = self
            .rpc_url
            .as_deref()
            .or_else(|| self.network.as_ref().and_then(NetworkConfig::rpc_url))
            .filter(|s| !s.is_empty())
            .ok_or_else(|| RPC_024.failure())?;
        connect(url, self.http_allowed()).map_err(|e| RPC_020.caused_by(e))
    }
    /// Resolve the optional archive client and reject competing archive inputs.
    pub fn resolve_archive(&self) -> Result<Option<RpcClient>> {
        if let Some(rpc) = &self.archive_rpc {
            if self.archive_rpc_url.is_some() || self.archive_allow_http.is_some() {
                return Err(RPC_021.failure());
            }
            return Ok(Some(rpc.clone()));
        }
        self.archive_rpc_url
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|url| {
                archive_client(
                    url,
                    self.archive_allow_http
                        .unwrap_or_else(|| self.http_allowed()),
                )
            })
            .transpose()
    }
    pub(super) fn identity(&self) -> Result<Option<String>> {
        let phrase = self
            .passphrase
            .clone()
            .or_else(|| self.network.as_ref().map(|n| n.passphrase().to_owned()));
        if phrase.as_deref() == Some("") {
            return Err(RPC_026.failure());
        }
        Ok(phrase)
    }
}
fn connect(url: &str, allow_http: bool) -> Result<RpcClient> {
    RpcClient::new(&NetworkConfig::custom("").with_endpoints(Endpoints {
        rpc_url: Some(url.into()),
        allow_http: Some(allow_http),
        ..Default::default()
    }))
}
pub(super) fn archive_client(url: &str, allow_http: bool) -> Result<RpcClient> {
    connect(url, allow_http).map_err(|e| RPC_022.caused_by(e))
}

/// Asynchronous persistence callback taking the last completed ledger.
pub type CheckpointHandler = Arc<dyn Fn(u32) -> BoxFuture<'static, Result<()>> + Send + Sync>;
/// Failure decision for a specific ledger. Return true to allow skipping it.
pub type ErrorHandler = Arc<dyn Fn(&ColibriError, u32) -> bool + Send + Sync>;
/// Inclusive range and optional hooks. Checkpoints name completed ledgers,
/// while `next_ledger()` names the first ledger to request on resume.
///
/// Persist a completed sequence after the handler's effects are durable.
/// Resume with the next ledger. With an interval of ten, checkpoints fall
/// on multiples of ten, regardless of the first sequence in this run.
/// Replayed records need a stable identity for deduplication.
///
/// ```rust
/// use stellar_colibri::streamer::StartOptions;
///
/// let completed = 79_u32;
/// let next = completed.checked_add(1).expect("ledger sequence exhausted");
/// let range = StartOptions::range(next, 92).on_checkpoint(10, |_| async { Ok(()) });
/// assert_eq!(range.start_ledger, Some(80));
/// assert_eq!(range.stop_ledger, Some(92));
/// assert_eq!(range.checkpoint_interval, 10);
/// ```
#[derive(Clone)]
pub struct StartOptions {
    /// First ledger to process, inclusive.
    pub start_ledger: Option<u32>,
    /// Last ledger to process, inclusive. Omit to keep following live data.
    pub stop_ledger: Option<u32>,
    /// External cancellation signal for this run.
    pub signal: CancellationToken,
    /// Optional durable progress writer.
    pub on_checkpoint: Option<CheckpointHandler>,
    /// Checkpoint at ledger multiples of this interval, defaulting to 100.
    pub checkpoint_interval: u32,
    /// Optional skip decision for recoverable ledger failures.
    pub on_error: Option<ErrorHandler>,
}
impl Default for StartOptions {
    fn default() -> Self {
        Self {
            start_ledger: None,
            stop_ledger: None,
            signal: CancellationToken::new(),
            on_checkpoint: None,
            checkpoint_interval: 100,
            on_error: None,
        }
    }
}
impl StartOptions {
    /// Consume a fixed range including both endpoints.
    pub fn range(start: u32, stop: u32) -> Self {
        Self {
            start_ledger: Some(start),
            stop_ledger: Some(stop),
            ..Default::default()
        }
    }
    /// Follow the stream from a specified ledger without a fixed upper bound.
    pub fn from_ledger(start: u32) -> Self {
        Self {
            start_ledger: Some(start),
            ..Default::default()
        }
    }
    /// Attach a caller-owned cancellation token.
    #[must_use]
    pub fn with_signal(mut self, signal: CancellationToken) -> Self {
        self.signal = signal;
        self
    }
    /// Returning true permits a failed ledger to be skipped. Save the failure
    /// before returning. A checkpoint failure never calls this hook.
    #[must_use]
    pub fn on_error(
        mut self,
        handler: impl Fn(&ColibriError, u32) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.on_error = Some(Arc::new(handler));
        self
    }
    /// Save completed ledgers divisible by the interval. Stopping never forces an extra
    /// checkpoint.
    #[must_use]
    pub fn on_checkpoint<F: Future<Output = Result<()>> + Send + 'static>(
        mut self,
        interval: u32,
        handler: impl Fn(u32) -> F + Send + Sync + 'static,
    ) -> Self {
        self.checkpoint_interval = interval;
        self.on_checkpoint = Some(Arc::new(move |seq| Box::pin(handler(seq))));
        self
    }
    /// Ask the configured handler about skipping a failed ledger. Checkpoint failures
    /// cannot be skipped.
    pub fn allows_skip(&self, error: &ColibriError, ledger: u32) -> bool {
        progress::allows_skip(error.is(RPC_023), || {
            self.on_error.as_ref().is_some_and(|f| f(error, ledger))
        })
    }
    /// Persist a due checkpoint and return `RPC_023` with the cause on rejection.
    pub async fn checkpoint(&self, ledger: u32) -> Result<()> {
        if let Some(handler) = &self.on_checkpoint {
            if self.checkpoint_interval == 0 {
                return Err(RPC_001.error("A checkpoint interval must be positive"));
            }
            if ledger.is_multiple_of(self.checkpoint_interval) {
                return handler(ledger).await.map_err(|cause| {
                    RPC_023
                        .data(json!({"ledgerSequence":ledger}))
                        .with_cause(cause)
                });
            }
        }
        Ok(())
    }
    pub(super) fn past_end(&self, next: u32) -> bool {
        self.stop_ledger.is_some_and(|stop| next > stop)
    }
}
