use super::*;
use ledger::Block;

const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    checksum: String,
    state: Image,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Image {
    config: EnvConfig,
    header: String,
    entries: Vec<String>,
    pending: Vec<String>,
    history: Vec<Closed>,
}
#[derive(Serialize, Deserialize)]
struct Closed {
    header: String,
    evicted: Vec<String>,
    transactions: Vec<(String, String)>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pricing: BTreeMap<usize, (i64, (usize, usize))>,
}

impl From<&Block> for Closed {
    fn from(b: &Block) -> Self {
        Self {
            header: b64(&b.header),
            evicted: b.evicted.iter().map(b64).collect(),
            pricing: b
                .receipts
                .iter()
                .enumerate()
                .filter(|(_, r)| {
                    r.inclusion_rate != i64::from(b.header.header.base_fee) || r.placement != (0, 0)
                })
                .map(|(i, r)| (i, (r.inclusion_rate, r.placement)))
                .collect(),
            transactions: b
                .receipts
                .iter()
                .map(|r| (b64(&r.envelope), b64(&r.processing())))
                .collect(),
        }
    }
}
impl Closed {
    fn open(self, network: [u8; 32]) -> EnvResult<Arc<Block>> {
        let header: LedgerHeaderHistoryEntry = decode(&self.header)?;
        require(hash(&header.header) == header.hash, "invalid history hash")?;
        let mut receipts = vec![];
        require(
            self.pricing.iter().all(|(i, (rate, _))| {
                *i < self.transactions.len() && *rate >= i64::from(header.header.base_fee)
            }),
            "invalid inclusion price",
        )?;
        for (env, meta) in self.transactions {
            let envelope: TransactionEnvelope = decode(&env)?;
            let p: TransactionResultMetaV1 = decode(&meta)?;
            require(
                envelope.hash(network).expect("decoded transaction XDR")
                    == p.result.transaction_hash.0,
                "invalid receipt hash",
            )?;
            require(
                matches!(p.tx_apply_processing, TransactionMeta::V4(_)),
                "wrong receipt metadata version",
            )?;
            let (inclusion_rate, placement) = self
                .pricing
                .get(&receipts.len())
                .copied()
                .unwrap_or((i64::from(header.header.base_fee), (0, 0)));
            receipts.push(Receipt {
                inclusion_rate,
                placement,
                hash: p.result.transaction_hash.0,
                envelope,
                ledger: header.header.ledger_seq,
                created_at: header.header.scp_value.close_time.0,
                index: receipts.len() as u32 + 1,
                result: p.result.result,
                meta: p.tx_apply_processing,
                fee_changes: p.fee_processing,
                refund_changes: p.post_tx_apply_fee_processing,
            });
        }
        Ok(Arc::new(Block {
            header,
            receipts,
            evicted: read_many(&self.evicted)?,
        }))
    }
}
fn read_many<T: ReadXdr>(items: &[String]) -> EnvResult<Vec<T>> {
    items.iter().map(|s| decode(s)).collect()
}
impl State {
    fn validate_snapshot(&self) -> EnvResult<()> {
        let b = &self.book;
        self.check_pending_limits(b)?;
        require(
            b.header.base_fee == self.cfg.base_fee
                && b.header.base_reserve == self.cfg.base_reserve
                && b.header.max_tx_set_size == self.cfg.operations(),
            "snapshot configuration mismatch",
        )?;
        require(
            self.queue.len() <= self.cfg.capacity as usize
                && self.chain.len() <= self.cfg.history as usize,
            "snapshot exceeds limits",
        )?;
        require(
            self.queue
                .iter()
                .all(|tx| !tx::inner(tx).tx.operations.is_empty()),
            "empty queued envelope",
        )?;
        require(
            self.chain
                .iter()
                .zip(self.chain.iter().skip(1))
                .all(|(a, b)| {
                    a.header.hash == b.header.header.previous_ledger_hash
                        && a.header.header.ledger_seq.checked_add(1)
                            == Some(b.header.header.ledger_seq)
                }),
            "discontinuous ledger history",
        )?;
        for (k, e) in b.entries.iter() {
            b.validate_entry(e)?;
            require(
                !ledger::expirable(k) || b.ttl(k).is_some(),
                "missing contract TTL",
            )?;
        }
        Ok(())
    }
}
impl EnvConfig {
    fn restore_header_limit(&mut self, header: &LedgerHeader) {
        // Early v1 snapshots used queue capacity for the classic header limit.
        if self.preset.is_none()
            && self.surge.is_default()
            && self.capacity != 100
            && header.max_tx_set_size == self.capacity
        {
            self.surge.classic_operations = Some(self.capacity);
        }
    }
}

impl Image {
    fn checksum(&self) -> String {
        hex::encode(digest(serde_json::to_vec(self).expect("snapshot fields")))
    }
    fn open(self) -> EnvResult<State> {
        let mut cfg = self.config;
        cfg.validate()?;
        let header: LedgerHeader = decode(&self.header)?;
        cfg.restore_header_limit(&header);
        require(
            header.ledger_version == 30
                && header.ledger_seq >= cfg.sequence
                && header.ledger_seq <= i32::MAX as u32,
            "invalid snapshot ledger",
        )?;
        let entries = read_many::<LedgerEntry>(&self.entries)?;
        let entries: ledger::Entries = entries.into_iter().map(|e| (e.to_key(), e)).collect();
        require(entries.len() == self.entries.len(), "duplicate ledger key")?;
        let book = Book {
            header,
            entries: Arc::new(entries),
        };
        book.validate_config()?;
        let queue = read_many(&self.pending)?;
        let network = digest(&cfg.passphrase);
        let chain: VecDeque<_> = self
            .history
            .into_iter()
            .map(|c| c.open(network))
            .collect::<EnvResult<_>>()?;
        require(
            chain.back().map(|b| b.header.header.ledger_seq) == Some(book.seq()),
            "missing snapshot tip",
        )?;
        let state = State {
            cfg,
            book,
            queue,
            chain,
            fault: None,
        };
        state.validate_snapshot()?;
        Ok(state)
    }
}

/// Copy-on-write capture of the network, ledger entries, pending envelopes and retained history.
/// Snapshots contain transaction contents. Treat files as trusted test fixtures.
#[derive(Clone)]
pub struct Snapshot(State);
impl Snapshot {
    pub(crate) fn capture(state: &State) -> Self {
        let mut copy = state.clone();
        copy.fault = None;
        Self(copy)
    }
    /// Create an independent environment. Multiple restores do not share writes.
    /// The saved close mode and queue are preserved. For manual mode schedule a closer
    /// before waiting for confirmations. Recreate listeners and client handles separately.
    pub fn restore(&self) -> StellarEnv {
        StellarEnv::from_state(self.0.clone())
    }
    /// Serialize a versioned UTF-8 document. Ledger data uses base64 XDR to preserve integer precision.
    pub fn to_json(&self) -> String {
        let s = &self.0;
        let state = Image {
            config: s.cfg.clone(),
            header: b64(&s.book.header),
            entries: s.book.entries.values().map(b64).collect(),
            pending: s.queue.iter().map(b64).collect(),
            history: s.chain.iter().map(|b| Closed::from(b.as_ref())).collect(),
        };
        serde_json::to_string(&File {
            version: VERSION,
            checksum: state.checksum(),
            state,
        })
        .expect("snapshot fields")
    }
    /// Read a version 1 snapshot. Reject corrupt, incompatible or invalid ledger data.
    /// The checksum detects accidental changes. Only read fixtures from a trusted source.
    ///
    /// ```rust
    /// use stellar_colibri_testkit::env::{Snapshot, StellarEnv};
    /// let env = StellarEnv::new();
    /// let encoded = env.snapshot().to_json();
    /// let saved = Snapshot::from_json(&encoded)?;
    /// saved.restore().advance_ledgers(5)?;
    /// assert_eq!(saved.restore().header().ledger_seq, 1);
    /// # Ok::<(), stellar_colibri_testkit::env::EnvError>(())
    /// ```
    pub fn from_json(json: &str) -> EnvResult<Self> {
        let file: File = serde_json::from_str(json)?;
        require(file.version == VERSION, "unsupported snapshot version")?;
        require(
            file.checksum == file.state.checksum(),
            "snapshot checksum mismatch",
        )?;
        Ok(Self(file.state.open()?))
    }
    /// Create a UTF-8 JSON snapshot file. The parent directory must exist.
    /// An existing file or a failed write returns an I/O error. The writer never overwrites
    /// a previous snapshot. Choose a fresh path for a retry. Contains signed transaction data.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&self, path: impl AsRef<std::path::Path>) -> EnvResult<()> {
        use std::io::Write;
        let mut file = std::fs::File::create_new(path)?;
        file.write_all(self.to_json().as_bytes())
            .map_err(Into::into)
    }
    /// Read a local UTF-8 snapshot file with the same checks as [Self::from_json].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load(path: impl AsRef<std::path::Path>) -> EnvResult<Self> {
        Self::from_json(&std::fs::read_to_string(path)?)
    }
}

#[cfg(test)]
#[path = "../../tests/unit/snapshot.rs"]
mod tests;
