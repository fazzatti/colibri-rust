//! Sequential live, archival and automatic RPC streams.
//!
//! `start` follows the live retention window and falls back to an explicitly
//! configured archive. `start_live` and `start_archive` force a source. The
//! limits are inclusive. Completion of a data callback is acknowledged only
//! after the applicable checkpoint succeeds. Stop mid-ledger and resume from
//! [`RpcStreamer::next_ledger`] to replay it. Consumers should be idempotent.
//!
//! ```no_run
//! use stellar_colibri::{NetworkConfig, RpcStreamer, streamer::StartOptions};
//! # async fn read() -> stellar_colibri::Result<()> {
//! let ledgers = RpcStreamer::ledger(NetworkConfig::testnet())?;
//! let handle = ledgers.handle();
//! ledgers.start_live(StartOptions::default(), move |ledger| {
//!     let handle = handle.clone();
//!     async move {
//!         println!("{} {}", ledger.sequence(), ledger.hash());
//!         handle.stop();
//!         Ok(())
//!     }
//! }).await
//! # }
//! ```
use crate::{
    ColibriError, Event, EventFilter, Ledger, Result, RpcClient, async_trait, error::codes::*,
};
use futures::future::BoxFuture;
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};
pub use tokio_util::sync::CancellationToken;
mod config;
pub use config::*;
mod state;
pub use state::{StreamHandle, wait_for_stream};
mod ingest;
pub use ingest::*;
mod driver;
mod progress;
mod records;
pub use records::*;
mod ledgers;
pub use ledgers::parse_ledger;
mod events;

/// Source selection policy for one stream run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Use only the live RPC service.
    Live,
    /// Read a bounded range through the archive service.
    Archive,
    /// Use archive history when needed before continuing on the live service.
    Auto,
}

/// Single-active-run streamer with explicit progress, backpressure and cancellation.
pub struct RpcStreamer<T> {
    rpc: RpcClient,
    archive: Option<RpcClient>,
    identity: Option<String>,
    settings: StreamOptions,
    live: Option<Arc<dyn LiveIngestor<T>>>,
    history: Option<Arc<dyn ArchiveIngestor<T>>>,
    state: StreamHandle,
}

impl StreamConfig {
    /// Configure a previously unconfigured live client.
    pub fn set_rpc(&mut self, rpc: RpcClient) -> Result<()> {
        if self.rpc.is_some() {
            return Err(RPC_011.failure());
        }
        self.rpc = Some(rpc);
        Ok(())
    }
}

impl<T> RpcStreamer<T> {
    /// Construct a custom streamer. Install the required ingestors before running.
    pub fn new(config: impl Into<StreamConfig>) -> Result<Self> {
        Self::build(config.into())
    }
    fn build(config: StreamConfig) -> Result<Self> {
        let rpc = config.resolve_live()?;
        let archive = config.resolve_archive()?;
        config.options.validate()?;
        Ok(Self {
            rpc,
            archive,
            identity: config.identity()?,
            settings: config.options,
            live: None,
            history: None,
            state: Default::default(),
        })
    }
    /// Install a handler for live ledger ingestion.
    #[must_use]
    pub fn with_live_ingestor(mut self, ingestor: impl LiveIngestor<T> + 'static) -> Self {
        self.live = Some(Arc::new(ingestor));
        self
    }
    /// Install a handler for historical range ingestion.
    #[must_use]
    pub fn with_archive_ingestor(mut self, ingestor: impl ArchiveIngestor<T> + 'static) -> Self {
        self.history = Some(Arc::new(ingestor));
        self
    }
    /// Share one implementation across both ingestion modes.
    #[must_use]
    pub fn with_ingestor(
        mut self,
        ingestor: impl LiveIngestor<T> + ArchiveIngestor<T> + 'static,
    ) -> Self {
        let ingestor = Arc::new(ingestor);
        self.live = Some(ingestor.clone());
        self.history = Some(ingestor);
        self
    }
    /// Borrow the live RPC transport.
    pub fn rpc(&self) -> &RpcClient {
        &self.rpc
    }
    /// Inspect the optional archive transport.
    pub fn archive_rpc(&self) -> Option<&RpcClient> {
        self.archive.as_ref()
    }
    /// Set the archive client once.
    pub fn set_archive_rpc(&mut self, archive: RpcClient) -> Result<()> {
        if self.archive.is_some() {
            return Err(RPC_012.failure());
        }
        self.archive = Some(archive);
        Ok(())
    }
    /// Explicitly replace the archive after validating its endpoint.
    pub fn set_archive_url(&mut self, url: &str, allow_http: bool) -> Result<()> {
        self.archive = Some(config::archive_client(url, allow_http)?);
        Ok(())
    }
    /// Borrow the validated timing and page limits.
    pub fn options(&self) -> &StreamOptions {
        &self.settings
    }
    /// Clone a control handle for use from another task.
    pub fn handle(&self) -> StreamHandle {
        self.state.clone()
    }
    /// Signal the active run to stop cooperatively.
    pub fn stop(&self) {
        self.state.stop()
    }
    /// Whether a run is active and has yet to receive cancellation.
    pub fn is_running(&self) -> bool {
        self.state.is_running()
    }
    /// First unconsumed ledger when known. This in-memory cursor can lead the durable
    /// checkpoint.
    pub fn next_ledger(&self) -> Option<u32> {
        self.state.next_ledger()
    }
}
impl<T: Send + 'static> RpcStreamer<T> {
    /// Consume records using automatic archive and live source selection.
    pub async fn start<F: Future<Output = Result<()>> + Send>(
        &self,
        options: StartOptions,
        mut on_data: impl FnMut(T) -> F + Send,
    ) -> Result<()> {
        self.start_with(Mode::Auto, options, &mut on_data).await
    }
    /// Consume from the live RPC only and await each callback in sequence.
    pub async fn start_live<F: Future<Output = Result<()>> + Send>(
        &self,
        options: StartOptions,
        mut on_data: impl FnMut(T) -> F + Send,
    ) -> Result<()> {
        self.start_with(Mode::Live, options, &mut on_data).await
    }
    /// Consume a bounded historical range from the archive.
    pub async fn start_archive<F: Future<Output = Result<()>> + Send>(
        &self,
        options: StartOptions,
        mut on_data: impl FnMut(T) -> F + Send,
    ) -> Result<()> {
        self.start_with(Mode::Archive, options, &mut on_data).await
    }
    /// Run with a stateful consumer, including borrowed state without a mutex.
    pub async fn start_with(
        &self,
        mode: Mode,
        options: StartOptions,
        handler: &mut dyn DataHandler<T>,
    ) -> Result<()> {
        driver::drive(self, mode, options, handler).await
    }
}

/// Produce the TypeScript stream error wire shape, including the cause's
/// display text. Only serialize diagnostics that are safe to share.
pub fn error_json(error: &ColibriError) -> Value {
    let mut obj = json!({"name":"RPCStreamerError","code":error.code,"message":error.message});
    if let Some(data) = error.data() {
        obj["details"] = data.clone()
    }
    if let Some(cause) = std::error::Error::source(error) {
        obj["cause"] = json!(cause.to_string())
    }
    obj
}
