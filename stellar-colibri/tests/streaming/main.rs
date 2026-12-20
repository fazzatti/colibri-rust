#[path = "../support/mod.rs"]
mod support;
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use stellar_colibri::{
    ColibriError, Event, EventFilter, EventType, Ledger, NetworkConfig, Result, RpcClient,
    async_trait, error::codes::*, network::MAINNET, streamer::*,
};
use support::Rpc;

fn window(old: u32, latest: u32) -> Value {
    json!({"status":"healthy","oldestLedger":old,"latestLedger":latest})
}
fn health() -> Value {
    window(10, 104)
}
fn fast() -> StreamOptions {
    StreamOptions {
        wait_ledger_interval: Duration::from_millis(1),
        paging_interval: Duration::ZERO,
        archival_interval: Duration::ZERO,
        ..Default::default()
    }
}
fn config(live: &Rpc) -> StreamConfig {
    StreamConfig::from(live.rpc()).with_options(fast())
}
fn archive_config(history: &Rpc) -> StreamConfig {
    StreamConfig {
        passphrase: Some(MAINNET.into()),
        ..config(&Rpc::default()).with_archive(history.rpc())
    }
}
fn bounds() -> StartOptions {
    StartOptions::range(99, 100)
}
fn once() -> StartOptions {
    StartOptions::range(99, 99)
}
async fn ignore<T>(_: T) -> Result<()> {
    Ok(())
}
async fn fail<T>(_: T) -> Result<()> {
    Err(RPC_006.error("consumer rejected"))
}

struct Collect<T>(Vec<T>);
impl<T> Default for Collect<T> {
    fn default() -> Self {
        Self(vec![])
    }
}
#[async_trait]
impl<T: Send + 'static> DataHandler<T> for Collect<T> {
    async fn deliver(&mut self, value: T) -> Result<()> {
        self.0.push(value);
        Ok(())
    }
}
type Log = Arc<Mutex<Vec<u32>>>;
fn checkpoint(
    log: &Log,
) -> impl Fn(u32) -> std::future::Ready<Result<()>> + Send + Sync + 'static + use<> {
    let log = log.clone();
    move |seq| {
        log.lock().unwrap().push(seq);
        std::future::ready(Ok(()))
    }
}
struct Numbers {
    wait: bool,
}
#[async_trait]
impl LiveIngestor<u32> for Numbers {
    async fn ingest_live(
        &self,
        ctx: &mut IngestContext<'_, u32>,
        n: u32,
        _: Option<u32>,
    ) -> Result<LiveIngestion> {
        ctx.emit(n).await?;
        Ok(LiveIngestion::resume(n + 1, self.wait))
    }
}
#[async_trait]
impl ArchiveIngestor<u32> for Numbers {
    async fn ingest_archive(
        &self,
        ctx: &mut IngestContext<'_, u32>,
        start: u32,
        stop: u32,
    ) -> Result<u32> {
        let mut n = start;
        while n <= stop && ctx.is_running() {
            ctx.emit(n).await?;
            ctx.complete_archive_ledger(n).await?;
            n += 1;
        }
        Ok(n)
    }
}
fn custom(cfg: impl Into<StreamConfig>) -> RpcStreamer<u32> {
    RpcStreamer::new(cfg)
        .unwrap()
        .with_ingestor(Numbers { wait: false })
}
fn standard(live: &Rpc) -> RpcStreamer<u32> {
    custom(config(live))
}
fn entry(n: u32) -> Value {
    json!({"hash":format!("{n:064x}"),"sequence":n,"ledgerCloseTime":"123","headerXdr":"","metadataXdr":""})
}
fn page(n: u32) -> Value {
    json!({"ledgers":[entry(n)],"latestLedger":104})
}
fn raw(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}
fn captured(text: &str) -> Value {
    json!({"ledgers":[raw(text)]})
}
const V0: &str = include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v0_30000000.json");
const V1: &str = include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v1_55000000.json");
const V2: &str = include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v2_60661500.json");
const NEXT: &str = include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v2_60661501.json");
mod archive;
mod connection;
mod driver;
mod events;
mod items;
mod ledgers;
mod lifecycle;
mod retry;
