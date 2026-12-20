//! Offline throughput and retention checks over captured mainnet ledger pages.
use colibri::{
    Ledger, Result, RpcClient, RpcStreamer, StreamedOperation, async_trait,
    network::MAINNET,
    rpc::RpcTransport,
    streamer::{DataHandler, Mode, StartOptions, StreamConfig, StreamOptions},
};
use serde_json::{Value, json};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};
use std::{
    alloc::System,
    hint::black_box,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

#[global_allocator]
static GLOBAL: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

const FIRST: u32 = 60_661_500;
const LAST: u32 = 60_661_501;

fn measure_ledger(raw: &Value, repetitions: usize) -> Result<Value> {
    let mut operations = 0;
    let mut transactions = 0;
    let mut allocations = 0;
    let mut bytes = 0;
    let mut total = Duration::ZERO;
    let mut indexed = Duration::ZERO;
    let mut indexed_allocations = 0;
    for _ in 0..repetitions {
        // The JSON object is already in memory when an RPC page reaches the parser.
        let page = raw.clone();
        let region = Region::new(GLOBAL);
        let started = Instant::now();
        let ledger = Ledger::from_json(page, Some(MAINNET))?;
        black_box(ledger.header()?);
        let rows = ledger.transactions()?;
        transactions = rows.len();
        operations = 0;
        for row in rows {
            black_box(row.to_envelope()?);
            for operation in row.operations()? {
                black_box(operation.to_operation());
                operations += 1;
            }
        }
        total += started.elapsed();
        let stats = region.change();
        bytes += stats.bytes_allocated;
        allocations += stats.allocations;
        let region = Region::new(GLOBAL);
        let started = Instant::now();
        for i in (0..transactions).rev() {
            let tx = ledger
                .get_transaction(i)?
                .expect("the decoded record exists");
            black_box(tx.to_envelope()?);
        }
        indexed += started.elapsed();
        indexed_allocations += region.change().allocations;
    }
    assert!(transactions > 0 && operations > 0);
    assert_eq!(
        indexed_allocations, 0,
        "reusing a decoded index must not allocate"
    );
    Ok(json!({
        "sequence":raw["sequence"],
        "transactions":transactions,
        "operations":operations,
        "microsecondsPerDecode":total.as_micros() / repetitions as u128,
        "transactionsPerSecond":(transactions as f64 * repetitions as f64 / total.as_secs_f64()).round() as u64,
        "allocationsPerDecode":allocations/repetitions,
        "allocatedBytesPerDecode":bytes/repetitions,
        "indexedScanMicroseconds":indexed.as_micros() / repetitions as u128,
        "indexedScanAllocations":0
    }))
}

struct Archive {
    pages: [Value; 2],
    calls: Arc<AtomicUsize>,
}
#[async_trait]
impl RpcTransport for Archive {
    async fn request(&self, method: &str, params: Value) -> Result<Value> {
        assert_eq!(method, "getLedgers");
        let i = self.calls.fetch_add(1, Ordering::Relaxed) % 2;
        assert_eq!(
            params,
            json!({"startLedger":FIRST+i as u32,"pagination":{"limit":1}})
        );
        Ok(json!({"ledgers":[self.pages[i]]}))
    }
}
struct Sink {
    calls: Arc<AtomicUsize>,
    retain: bool,
    history: Vec<StreamedOperation>,
    peak_pages: usize,
    completed: usize,
    last: Option<u32>,
    delivered: usize,
    peak_live_bytes: usize,
    start_bytes: usize,
}
fn live_bytes() -> usize {
    let s = GLOBAL.stats();
    s.bytes_allocated.saturating_sub(s.bytes_deallocated)
}
#[async_trait]
impl DataHandler<StreamedOperation> for Sink {
    async fn deliver(&mut self, data: StreamedOperation) -> Result<()> {
        let seq = data.ledger_sequence();
        if self.last.is_some_and(|prior| prior != seq) {
            self.completed += 1;
        }
        self.last = Some(seq);
        let pending = self.calls.load(Ordering::Relaxed) - self.completed;
        self.peak_pages = self.peak_pages.max(pending);
        black_box(data.operation());
        if self.retain {
            self.history.push(data);
        }
        self.delivered += 1;
        if self.delivered.is_multiple_of(32) {
            // Deliberately yield. The next page should still wait for the consumer.
            tokio::task::yield_now().await;
            assert_eq!(self.calls.load(Ordering::Relaxed), self.completed + 1);
        }
        self.peak_live_bytes = self
            .peak_live_bytes
            .max(live_bytes().saturating_sub(self.start_bytes));
        Ok(())
    }
}

async fn measure_stream(
    first: &Value,
    last: &Value,
    retain: bool,
    repetitions: usize,
) -> Result<Value> {
    let calls = Arc::new(AtomicUsize::new(0));
    let rpc = RpcClient::with_transport(Archive {
        pages: [first.clone(), last.clone()],
        calls: calls.clone(),
    });
    let config = StreamConfig {
        passphrase: Some(MAINNET.into()),
        options: StreamOptions {
            archival_interval: Duration::ZERO,
            ..Default::default()
        },
        ..StreamConfig::from(rpc.clone()).with_archive(rpc)
    };
    let stream = RpcStreamer::operation(config)?;
    let mut sink = Sink {
        calls,
        retain,
        history: vec![],
        peak_pages: 0,
        completed: 0,
        last: None,
        delivered: 0,
        peak_live_bytes: 0,
        start_bytes: live_bytes(),
    };
    let started = Instant::now();
    for _ in 0..repetitions {
        stream
            .start_with(Mode::Archive, StartOptions::range(FIRST, LAST), &mut sink)
            .await?;
        assert_eq!(stream.next_ledger(), Some(LAST + 1));
    }
    let elapsed = started.elapsed();
    let final_bytes = live_bytes().saturating_sub(sink.start_bytes);
    assert_eq!(sink.calls.load(Ordering::Relaxed), 2 * repetitions);
    assert_eq!(sink.peak_pages, 1);
    assert!(sink.delivered > 0);
    assert_eq!(sink.history.len(), if retain { sink.delivered } else { 0 });
    Ok(json!({
        "retained":sink.history.len(),
        "operations":sink.delivered,
        "operationsPerSecond":(sink.delivered as f64/elapsed.as_secs_f64()).round() as u64,
        "peakPendingPages":sink.peak_pages,
        "peakSampledBytes":sink.peak_live_bytes,
        "liveBytesAfterStream":final_bytes,
    }))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let folder = args.next().expect("provide the fixture directory");
    let rounds = args.next().as_deref().unwrap_or("8").parse::<usize>()?;
    assert!((1..=128).contains(&rounds));
    let fixture = |n: &str| -> Value {
        let data = std::fs::read(Path::new(&folder).join(format!("xdr_lcm-{n}.json"))).unwrap();
        serde_json::from_slice(&data).unwrap()
    };
    let first = fixture("v2_60661500");
    let last = fixture("v2_60661501");
    let ledgers = [
        measure_ledger(&fixture("v0_30000000"), rounds)?,
        measure_ledger(&fixture("v1_55000000"), rounds)?,
        measure_ledger(&first, rounds)?,
        measure_ledger(&last, rounds)?,
    ];
    let discard = measure_stream(&first, &last, false, rounds).await?;
    let retain = measure_stream(&first, &last, true, rounds).await?;
    assert_eq!(discard["operations"], retain["operations"]);
    let expected = rounds as u64
        * (ledgers[2]["operations"].as_u64().unwrap() + ledgers[3]["operations"].as_u64().unwrap());
    assert_eq!(discard["operations"], expected);
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"rounds":rounds,"ledgers":ledgers,"discard":discard,"retain":retain})
        )?
    );
    Ok(())
}
