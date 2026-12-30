use super::*;
use soroban_env_host::{HostError, storage::SnapshotSource};
use soroban_simulation::NetworkConfig;
use std::{collections::BTreeSet, rc::Rc};

pub(crate) type Entries = BTreeMap<LedgerKey, LedgerEntry>;

#[derive(Clone)]
pub(crate) struct Book {
    pub header: LedgerHeader,
    pub entries: Arc<Entries>,
}

#[derive(Clone)]
pub(crate) struct Block {
    pub header: LedgerHeaderHistoryEntry,
    pub receipts: Vec<Receipt>,
    pub evicted: Vec<LedgerKey>,
}

#[derive(Clone)]
pub(crate) struct State {
    pub cfg: EnvConfig,
    pub book: Book,
    pub queue: Vec<TransactionEnvelope>,
    pub chain: VecDeque<Arc<Block>>,
    pub fault: Option<RpcFault>,
}

impl State {
    pub fn new(cfg: EnvConfig) -> Self {
        let header = LedgerHeader {
            ledger_version: 30,
            ledger_seq: cfg.sequence,
            base_fee: cfg.base_fee,
            base_reserve: cfg.base_reserve,
            max_tx_set_size: cfg.operations(),
            scp_value: StellarValue {
                close_time: TimePoint(cfg.timestamp),
                ..Default::default()
            },
            ..Default::default()
        };
        let mut book = Book {
            header,
            entries: Default::default(),
        };
        cfg.install(&mut book);
        let genesis = Block {
            header: book.history_entry(),
            receipts: Vec::new(),
            evicted: Vec::new(),
        };
        Self {
            cfg,
            book,
            queue: Vec::new(),
            chain: VecDeque::from([Arc::new(genesis)]),
            fault: None,
        }
    }
    pub fn network_id(&self) -> [u8; 32] {
        digest(self.cfg.passphrase.as_bytes())
    }
    pub fn check_advance(&self, count: u32) -> EnvResult<()> {
        require(
            count <= i32::MAX as u32 - self.book.seq(),
            "ledger sequence exhausted",
        )?;
        self.book
            .now()
            .checked_add(u64::from(count) * u64::from(self.cfg.close_seconds))
            .ok_or_else(|| invalid("ledger time overflow"))?;
        Ok(())
    }
    pub fn receipt(&self, id: &[u8; 32]) -> Option<&Receipt> {
        self.chain
            .iter()
            .rev()
            .flat_map(|b| &b.receipts)
            .find(|r| &r.hash == id)
    }
    // Callers reserve the entire advance before mutating the queue or clock.
    pub fn commit(&mut self) -> Vec<Receipt> {
        let prev = self.chain.back().expect("genesis").header.hash.clone();
        self.book.header.previous_ledger_hash = prev;
        self.book.header.ledger_seq += 1;
        self.book.header.scp_value.close_time.0 += u64::from(self.cfg.close_seconds);
        let evicted = self.book.expire();
        let receipts = self.apply_queue();
        self.finish_block(&receipts, evicted);
        receipts
    }
}

pub(crate) fn ttl_key(key: &LedgerKey) -> LedgerKey {
    LedgerKeyTtl {
        key_hash: hash(key),
    }
    .into()
}
pub(crate) fn expirable(key: &LedgerKey) -> bool {
    matches!(key, LedgerKey::ContractCode(_) | LedgerKey::ContractData(_))
}
pub(crate) fn temporary(key: &LedgerKey) -> bool {
    matches!(
        key,
        LedgerKey::ContractData(LedgerKeyContractData {
            durability: ContractDataDurability::Temporary,
            ..
        })
    )
}
pub(crate) fn account_key(id: &AccountId) -> LedgerKey {
    LedgerKeyAccount {
        account_id: id.clone(),
    }
    .into()
}

impl Book {
    pub fn history_entry(&self) -> LedgerHeaderHistoryEntry {
        LedgerHeaderHistoryEntry {
            hash: hash(&self.header),
            header: self.header.clone(),
            ..Default::default()
        }
    }
    pub fn seq(&self) -> u32 {
        self.header.ledger_seq
    }
    pub fn now(&self) -> u64 {
        self.header.scp_value.close_time.0
    }
    pub fn advance_time(&mut self, seconds: u64) -> EnvResult<u64> {
        let time = self
            .now()
            .checked_add(seconds)
            .ok_or_else(|| invalid("ledger time overflow"))?;
        self.header.scp_value.close_time = TimePoint(time);
        Ok(time)
    }
    pub fn account(&self, id: &AccountId) -> Option<AccountEntry> {
        match self.entries.get(&account_key(id)).map(|e| &e.data) {
            Some(LedgerEntryData::Account(a)) => Some(a.clone()),
            _ => None,
        }
    }
    pub fn create(&mut self, id: &AccountId, balance: i64) -> EnvResult<AccountEntry> {
        require(self.account(id).is_none(), "account exists")?;
        require(
            balance >= 2 * i64::from(self.header.base_reserve),
            "balance below reserve",
        )?;
        let account = self.new_account(id, balance);
        self.put(LedgerEntryData::Account(account.clone()));
        self.header.total_coins = self.header.total_coins.saturating_add(balance);
        Ok(account)
    }
    pub fn new_account(&self, id: &AccountId, balance: i64) -> AccountEntry {
        AccountEntry {
            account_id: id.clone(),
            balance,
            thresholds: Thresholds([1, 0, 0, 0]),
            seq_num: SequenceNumber(i64::from(self.seq()) << 32),
            ..Default::default()
        }
    }
    pub fn put(&mut self, data: LedgerEntryData) {
        let key = data.to_key();
        let ext = self
            .entries
            .get(&key)
            .map(|e| e.ext.clone())
            .unwrap_or_default();
        let entry = LedgerEntry {
            last_modified_ledger_seq: self.seq(),
            data,
            ext,
        };
        Arc::make_mut(&mut self.entries).insert(key, entry);
    }
    pub fn remove(&mut self, key: &LedgerKey) {
        Arc::make_mut(&mut self.entries).remove(key);
    }
    pub fn validate_entry(&self, entry: &LedgerEntry) -> EnvResult<()> {
        require(
            entry.last_modified_ledger_seq <= self.seq(),
            "future modification",
        )?;
        let valid = match &entry.data {
            LedgerEntryData::Account(a) => a.balance >= 0,
            LedgerEntryData::Trustline(t) => (0..=t.limit).contains(&t.balance),
            LedgerEntryData::Offer(o) => o.price.n.min(o.price.d) > 0 && o.amount > 0,
            LedgerEntryData::LiquidityPool(p) => {
                let LiquidityPoolEntryBody::LiquidityPoolConstantProduct(v) = &p.body;
                v.reserve_a.min(v.reserve_b).min(v.total_pool_shares) >= 0
            }
            LedgerEntryData::ContractCode(c) => c.hash.0 == digest(&c.code),
            _ => true,
        };
        require(valid, "invalid ledger entry")
    }
    pub fn put_fixture(&mut self, entry: LedgerEntry, until: Option<u32>) -> EnvResult<()> {
        let key = entry.to_key();
        require(
            !matches!(key, LedgerKey::Ttl(_) | LedgerKey::ConfigSetting(_)),
            "use configure or supply live-until with the entry",
        )?;
        self.validate_entry(&entry)?;
        require(expirable(&key) == until.is_some(), "wrong TTL for key")?;
        if let Some(end) = until {
            require(end >= self.seq(), "expired fixture")?;
            self.set_ttl(&key, end);
        }
        Arc::make_mut(&mut self.entries).insert(key, entry);
        Ok(())
    }
    pub fn set_ttl(&mut self, key: &LedgerKey, end: u32) {
        if self.archived(key) {
            Arc::make_mut(&mut self.entries)
                .get_mut(key)
                .expect("archived contract entry")
                .last_modified_ledger_seq = self.header.ledger_seq;
        }
        self.put(LedgerEntryData::Ttl(TtlEntry {
            key_hash: hash(key),
            live_until_ledger_seq: end,
        }));
    }
    pub fn ttl(&self, key: &LedgerKey) -> Option<u32> {
        if !expirable(key) {
            return None;
        }
        match self.entries.get(&ttl_key(key)).map(|e| &e.data) {
            Some(LedgerEntryData::Ttl(a)) => Some(a.live_until_ledger_seq),
            _ => None,
        }
    }
    pub fn archived(&self, key: &LedgerKey) -> bool {
        self.ttl(key).is_some_and(|end| end < self.seq())
    }
    pub fn live(&self, key: &LedgerKey) -> Option<&LedgerEntry> {
        let entry = self.entries.get(key)?;
        let live = match &entry.data {
            LedgerEntryData::Ttl(ttl) => ttl.live_until_ledger_seq >= self.seq(),
            _ => !self.archived(key),
        };
        live.then_some(entry)
    }
    fn expire(&mut self) -> Vec<LedgerKey> {
        let keys: Vec<_> = self
            .entries
            .keys()
            .filter(|k| self.ttl(k) == Some(self.seq() - 1))
            .cloned()
            .collect();
        for key in &keys {
            if temporary(key) {
                self.remove(key);
                self.remove(&ttl_key(key));
            }
        }
        keys
    }
    pub fn validate_config(&self) -> EnvResult<()> {
        self.validate_prices()?;
        let n = NetworkConfig::load_from_snapshot(self).map_err(invalid)?;
        soroban::budget(&n, 1).map_err(invalid)?;
        let f = n.fee_configuration;
        let r = n.rent_fee_configuration;
        require(
            n.min_temp_entry_ttl > 0
                && n.min_persistent_entry_ttl > 0
                && n.max_entry_ttl >= n.min_persistent_entry_ttl.max(n.min_temp_entry_ttl)
                && n.max_entry_ttl <= i32::MAX as u32,
            "bad TTL limits",
        )?;
        require(
            (1..=i64::from(u32::MAX)).contains(&n.tx_max_instructions) && n.tx_memory_limit > 0,
            "bad execution limits",
        )?;
        require(
            r.persistent_rent_rate_denominator > 0 && r.temporary_rent_rate_denominator > 0,
            "bad rent divisor",
        )?;
        require(
            [
                f.fee_per_instruction_increment,
                f.fee_per_disk_read_entry,
                f.fee_per_write_entry,
                f.fee_per_disk_read_1kb,
                f.fee_per_write_1kb,
                f.fee_per_historical_1kb,
                f.fee_per_contract_event_1kb,
                f.fee_per_transaction_size_1kb,
            ]
            .iter()
            .all(|v| *v >= 0),
            "negative fee",
        )
    }
    pub fn changes(&self, previous: &Self) -> LedgerEntryChanges {
        let mut out = vec![];
        for k in previous
            .entries
            .keys()
            .chain(self.entries.keys())
            .collect::<BTreeSet<_>>()
        {
            let old = previous.entries.get(k);
            let new = self.entries.get(k);
            if old == new {
                continue;
            }
            if previous.archived(k) && self.live(k).is_some() {
                let mut restored = old.expect("archived entry").clone();
                restored.last_modified_ledger_seq = self.seq();
                out.push(LedgerEntryChange::Restored(restored.clone()));
                let current = new.expect("now live");
                if current != &restored {
                    out.push(LedgerEntryChange::Updated(current.clone()))
                }
            } else if let Some(e) = old {
                out.push(LedgerEntryChange::State(e.clone()));
                out.push(
                    new.cloned()
                        .map(LedgerEntryChange::Updated)
                        .unwrap_or_else(|| LedgerEntryChange::Removed(k.clone())),
                );
            } else {
                out.push(LedgerEntryChange::Created(new.expect("union").clone()));
            }
        }
        LedgerEntryChanges(list(out))
    }
}

impl SnapshotSource for Book {
    fn get(
        &self,
        key: &Rc<LedgerKey>,
    ) -> Result<Option<(Rc<LedgerEntry>, Option<u32>)>, HostError> {
        Ok(self
            .entries
            .get(key.as_ref())
            .map(|e| (Rc::new(e.clone()), self.ttl(key))))
    }
}
