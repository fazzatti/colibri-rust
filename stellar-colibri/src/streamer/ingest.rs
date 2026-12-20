use super::*;
use state::Run;

/// Progress decision returned by a custom live ingestor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveIngestion {
    /// First ledger to request on the next iteration.
    pub next_ledger: u32,
    /// Request the ledger wait before continuing.
    pub should_wait: bool,
    /// Whether this ingestion reached the inclusive upper bound.
    pub hit_stop_ledger: bool,
}
impl LiveIngestion {
    /// Advance to the specified ledger, optionally after the tip wait.
    pub const fn resume(next_ledger: u32, should_wait: bool) -> Self {
        Self {
            next_ledger,
            should_wait,
            hit_stop_ledger: false,
        }
    }
    /// Mark a bounded run complete and record the first unconsumed ledger.
    pub const fn stop(next_ledger: u32) -> Self {
        Self {
            next_ledger,
            should_wait: false,
            hit_stop_ledger: true,
        }
    }
}

/// Implement a consumer directly or pass an async callback to `start`.
#[async_trait]
pub trait DataHandler<T>: Send {
    /// Process one record before the driver advances.
    async fn deliver(&mut self, data: T) -> Result<()>;
}
#[async_trait]
impl<T: Send + 'static, F, H> DataHandler<T> for H
where
    F: Future<Output = Result<()>> + Send,
    H: FnMut(T) -> F + Send,
{
    async fn deliver(&mut self, data: T) -> Result<()> {
        self(data).await
    }
}

/// A fresh view of the active run. The driver awaits each callback, so the
/// consumer can apply backpressure and reject a record before its checkpoint.
pub struct IngestContext<'a, T> {
    /// Transport selected for this part of the run.
    pub rpc: &'a RpcClient,
    /// Stream-level limits and pacing.
    pub settings: &'a StreamOptions,
    /// Bounds and hooks supplied to this run.
    pub options: &'a StartOptions,
    /// Explicit network passphrase when available.
    pub passphrase: Option<&'a str>,
    pub(super) run: &'a Run,
    pub(super) data: &'a mut dyn DataHandler<T>,
    pub(super) error_handled: bool,
}
impl<T> IngestContext<'_, T> {
    /// Borrow the active run’s cancellation token.
    pub fn signal(&self) -> &CancellationToken {
        &self.run.signal
    }
    /// Check the run before starting more work or delivering another record.
    pub fn is_running(&self) -> bool {
        self.run.running()
    }
    /// Await the consumer and propagate its decision before advancing.
    pub async fn emit(&mut self, value: T) -> Result<()> {
        self.data.deliver(value).await
    }
    /// Wait for an interval or an earlier stop request.
    pub fn wait(&self, interval: Duration) -> impl Future<Output = ()> + Send + '_ {
        self.run.wait(interval)
    }
    /// Persist any due checkpoint before advancing the archive cursor past a ledger.
    pub async fn complete_archive_ledger(&mut self, ledger: u32) -> Result<()> {
        let next = successor(ledger)?;
        self.options.checkpoint(ledger).await?;
        self.run.resume(next);
        Ok(())
    }
    /// Evaluate a failure only once, including at the archive to live boundary.
    pub fn allows_skip(&mut self, error: &ColibriError, ledger: u32) -> bool {
        let allowed = self.options.allows_skip(error, ledger);
        self.error_handled = !allowed;
        allowed
    }
}
/// Application-defined live data retrieval for a running streamer.
#[async_trait]
pub trait LiveIngestor<T>: Send + Sync {
    /// Process the requested live position and report progress or a stop decision.
    async fn ingest_live(
        &self,
        context: &mut IngestContext<'_, T>,
        ledger: u32,
        stop: Option<u32>,
    ) -> Result<LiveIngestion>;
}
/// Application-defined historical retrieval over an inclusive range.
#[async_trait]
pub trait ArchiveIngestor<T>: Send + Sync {
    /// Return the first unconsumed ledger. Persist completed ledgers through
    /// `context.complete_archive_ledger` before moving to the next one.
    async fn ingest_archive(
        &self,
        context: &mut IngestContext<'_, T>,
        start: u32,
        stop: u32,
    ) -> Result<u32>;
}
pub(super) fn successor(n: u32) -> Result<u32> {
    crate::kernel::advance(n, 1).ok_or_else(|| RPC_007.error("Ledger sequence overflow"))
}
