use super::*;
use ingest::successor;

async fn discover(rpc: &RpcClient) -> Result<String> {
    let network = rpc
        .request("getNetwork", json!({}))
        .await
        .map_err(|e| RPC_025.caused_by(e))?;
    network["passphrase"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| RPC_026.failure())
}
/// Bind ledger transaction envelopes using the configured passphrase or a
/// successful discovery cached on this RPC, including clones of that client.
pub async fn parse_ledger(
    rpc: &RpcClient,
    entry: Value,
    passphrase: Option<&str>,
) -> Result<Ledger> {
    let identity = match passphrase {
        Some(text) => text,
        None => rpc.1.get_or_try_init(|| discover(rpc)).await?,
    };
    Ledger::from_json(entry, Some(identity))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LedgerPage {
    #[serde(default, deserialize_with = "crate::rpc::nullable_vec")]
    pub ledgers: Vec<Value>,
    pub latest_ledger: Option<u32>,
}
pub(super) async fn fetch(rpc: &RpcClient, seq: u32) -> Result<LedgerPage> {
    rpc.call(
        "getLedgers",
        json!({"startLedger":seq,"pagination":{"limit":1}}),
    )
    .await
}
struct LedgerItems<T>(fn(&Ledger) -> Result<Vec<T>>);
fn sequence(entry: &Value, requested: u32) -> Result<u32> {
    entry["sequence"]
        .as_u64()
        .and_then(|s| u32::try_from(s).ok())
        .filter(|n| *n >= requested)
        .ok_or_else(|| RPC_006.error("Missing or regressing ledger sequence"))
}
async fn deliver<T>(context: &mut IngestContext<'_, T>, items: Vec<T>) -> Result<bool> {
    for item in items {
        if !context.is_running() {
            return Ok(false);
        }
        context.emit(item).await?
    }
    Ok(true)
}

#[async_trait]
impl<T: Send> LiveIngestor<T> for LedgerItems<T> {
    async fn ingest_live(
        &self,
        ctx: &mut IngestContext<'_, T>,
        seq: u32,
        stop: Option<u32>,
    ) -> Result<LiveIngestion> {
        let page = fetch(ctx.rpc, seq).await?;
        if !ctx.is_running() {
            return Ok(LiveIngestion::resume(seq, false));
        }
        let Some(entry) = page.ledgers.into_iter().next() else {
            return Ok(LiveIngestion::resume(seq, true));
        };
        let actual = sequence(&entry, seq)?;
        if stop.is_some_and(|stop| actual > stop) {
            return Ok(LiveIngestion::stop(actual));
        }
        let ledger = parse_ledger(ctx.rpc, entry, ctx.passphrase).await?;
        if !ctx.is_running() || !deliver(ctx, self.0(&ledger)?).await? {
            return Ok(LiveIngestion::resume(seq, false));
        }
        successor(actual)
            .map(|next| LiveIngestion::resume(next, page.latest_ledger == Some(actual)))
    }
}

pub(super) enum Completion {
    Complete(u32),
    SkipTo(u32),
    Partial,
}
#[async_trait]
pub(super) trait ArchivePage<T>: Send + Sync {
    async fn read(&self, ctx: &mut IngestContext<'_, T>, seq: u32, stop: u32)
    -> Result<Completion>;
}
#[async_trait]
impl<T: Send> ArchivePage<T> for LedgerItems<T> {
    async fn read(
        &self,
        ctx: &mut IngestContext<'_, T>,
        seq: u32,
        stop: u32,
    ) -> Result<Completion> {
        let page = fetch(ctx.rpc, seq).await?;
        if !ctx.is_running() {
            return Ok(Completion::Partial);
        }
        let Some(entry) = page.ledgers.into_iter().next() else {
            return successor(seq).map(Completion::SkipTo);
        };
        let actual = sequence(&entry, seq)?;
        if actual > stop {
            return Ok(Completion::SkipTo(actual));
        }
        let ledger = parse_ledger(ctx.rpc, entry, ctx.passphrase).await?;
        if !ctx.is_running() || !deliver(ctx, self.0(&ledger)?).await? {
            return Ok(Completion::Partial);
        }
        Ok(Completion::Complete(actual))
    }
}
pub(super) struct Archive<S>(pub Arc<S>);
#[async_trait]
impl<T: Send, S: ArchivePage<T>> ArchiveIngestor<T> for Archive<S> {
    async fn ingest_archive(
        &self,
        ctx: &mut IngestContext<'_, T>,
        start: u32,
        stop: u32,
    ) -> Result<u32> {
        let mut seq = start;
        while ctx.is_running() && seq <= stop {
            let read = self.0.read(ctx, seq, stop).await;
            match read {
                Ok(Completion::Complete(actual)) => {
                    ctx.complete_archive_ledger(actual).await?;
                    seq = ctx.run.position(actual);
                    if seq <= stop {
                        ctx.wait(ctx.settings.archival_interval).await
                    }
                }
                Ok(Completion::Partial) => return Ok(seq),
                Ok(Completion::SkipTo(next)) => seq = next,
                Err(e) if ctx.allows_skip(&e, seq) => seq = successor(seq)?,
                Err(e) => return Err(e),
            }
            ctx.run.resume(seq);
        }
        Ok(seq)
    }
}
impl<T> RpcStreamer<T> {
    pub(super) fn builtin<S: LiveIngestor<T> + ArchivePage<T> + 'static>(
        mut self,
        source: S,
    ) -> Self
    where
        T: Send + 'static,
    {
        let source = Arc::new(source);
        self.live = Some(source.clone());
        self.history = Some(Arc::new(Archive(source)));
        self
    }
}
impl RpcStreamer<Ledger> {
    /// Stream complete ledgers including empty ones.
    pub fn ledger(config: impl Into<StreamConfig>) -> Result<Self> {
        Self::new(config).map(|s| s.builtin(LedgerItems(|ledger| Ok(vec![ledger.clone()]))))
    }
}
impl RpcStreamer<StreamedTransaction> {
    /// Stream a record for each applied transaction.
    pub fn transaction(config: impl Into<StreamConfig>) -> Result<Self> {
        Self::new(config).map(|s| s.builtin(LedgerItems(transaction_records)))
    }
}
impl RpcStreamer<StreamedOperation> {
    /// Stream operations in ledger, transaction and operation order.
    pub fn operation(config: impl Into<StreamConfig>) -> Result<Self> {
        Self::new(config).map(|s| s.builtin(LedgerItems(operation_records)))
    }
}
