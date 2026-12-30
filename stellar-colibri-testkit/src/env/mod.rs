//! In-memory Stellar ledger for testing client applications, transaction submission and Soroban execution.
//!
//! [StellarEnv] · [EnvConfig] · [Snapshot] · [Receipt] · [WebEnv]
#![doc = include_str!("README.md")]
#![deny(missing_docs)]

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Arc, Mutex, MutexGuard},
};
pub use stellar_xdr as xdr;
use xdr::*;

mod classic;
mod fees;
pub use fees::FeeSchedule;
mod history;
mod ledger;
#[cfg(not(target_arch = "wasm32"))]
mod native;
mod profiles;
pub use profiles::{NetworkPreset, SurgeLimits};
mod rpc;
mod service;
mod snapshot;
mod soroban;
mod tx;
mod web;
use ledger::{Book, State};
#[cfg(not(target_arch = "wasm32"))]
pub use native::{LedgerTimer, Server};
pub use snapshot::Snapshot;
pub use tx::{Admission, Receipt};
pub use web::WebEnv;

/// Local environment errors. A failed *included* transaction has a receipt instead.
#[derive(Debug, thiserror::Error)]
pub enum EnvError {
    /// Invalid configuration, RPC parameters, fixture or snapshot.
    #[error("{0}")]
    Invalid(String),
    /// XDR input could not be decoded within the configured limits.
    #[error("invalid XDR: {0}")]
    Xdr(#[from] xdr::Error),
    /// A JSON document could not be decoded.
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// Filesystem or loopback server failure.
    #[error("local I/O: {0}")]
    Io(#[from] std::io::Error),
    /// The forced close filled before this transaction. Its hash remains pending for another ledger.
    #[error("transaction still pending after surge pricing: {0:?}")]
    Deferred([u8; 32]),
    /// Submission refused before inclusion. See the RPC-compatible admission result.
    #[error("transaction was not admitted: {0:?}")]
    Rejected(Box<Admission>),
}

/// Result of a local operation. RPC application errors remain in the method response.
pub type EnvResult<T> = std::result::Result<T, EnvError>;

fn invalid(reason: impl ToString) -> EnvError {
    EnvError::Invalid(reason.to_string())
}
fn require(ok: bool, reason: &str) -> EnvResult<()> {
    ok.then_some(()).ok_or_else(|| invalid(reason))
}
fn bytes(x: &impl WriteXdr) -> Vec<u8> {
    x.to_xdr(Limits::none())
        .expect("typed XDR written to memory")
}
fn b64(x: &impl WriteXdr) -> String {
    x.to_xdr_base64(Limits::none())
        .expect("typed XDR written to memory")
}
fn decode<T: ReadXdr>(s: &str) -> EnvResult<T> {
    Ok(T::from_xdr_base64(
        s,
        Limits {
            depth: 512,
            len: 16 << 20,
        },
    )?)
}
fn digest(b: impl AsRef<[u8]>) -> [u8; 32] {
    Sha256::digest(b).into()
}
fn hash(x: &impl WriteXdr) -> Hash {
    Hash(digest(bytes(x)))
}
fn list<T>(items: Vec<T>) -> VecM<T> {
    items.try_into().expect("bounded ledger vector fits XDR")
}

/// Close after each admission or wait for an explicit close or timer.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CloseMode {
    /// Close immediately, preserving the initial PENDING acknowledgement.
    #[default]
    Auto,
    /// Hold accepted envelopes until a close. Drive time from another task when polling.
    Manual,
}

/// Genesis settings for a standalone protocol 30 ledger. Monetary amounts use stroops.
///
/// Pass this to [StellarEnv::with_config]. Set `timestamp` and `sequence` explicitly for replay.
/// A preset loads network parameters without fetching accounts, changing the signature
/// domain or opening an RPC connection. See [NetworkPreset] for the captured ledgers.
///
/// ```rust
/// use stellar_colibri_testkit::env::{CloseMode, EnvConfig, NetworkPreset, StellarEnv};
///
/// let env = StellarEnv::with_config(EnvConfig {
///     preset: Some(NetworkPreset::Testnet),
///     timestamp: 1_700_000_000,
///     mode: CloseMode::Manual,
///     ..Default::default()
/// })?;
/// assert_eq!(env.header().max_tx_set_size, 200);
/// assert!(env.pending().is_empty());
/// # Ok::<(), stellar_colibri_testkit::env::EnvError>(())
/// ```
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct EnvConfig {
    /// Network parameters to copy at genesis. None keeps the original Testnet 6,508,333 tables.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<NetworkPreset>,
    /// Per-ledger capacity overrides. Defaults to the network limits.
    #[serde(skip_serializing_if = "SurgeLimits::is_default")]
    pub surge: SurgeLimits,
    /// Signature domain. Defaults to Quickstart's standalone network.
    pub passphrase: String,
    /// Unix seconds at genesis. Defaults to the native system clock or 1800000000 in raw Wasm. Set explicitly for replay.
    pub timestamp: u64,
    /// Initial closed ledger, between one and i32::MAX.
    pub sequence: u32,
    /// Seconds added by each ordinary ledger close. Defaults to five.
    pub close_seconds: u32,
    /// Minimum inclusion fee per operation in stroops. Defaults to 100.
    pub base_fee: u32,
    /// Reserve per subentry in stroops. Defaults to 0.5 XLM.
    pub base_reserve: u32,
    /// Starting balance for Friendbot in stroops. Defaults to 10,000 XLM.
    pub funding: i64,
    /// Maximum pending envelopes, 1 through 4095 so fee events fit the operation index. Defaults to 100.
    pub capacity: u32,
    /// Closed ledgers retained for transaction, event and ledger queries, including the latest.
    /// Defaults to 1,024. Must be positive. Older receipts disappear without reversing their effects.
    pub history: u32,
    /// Defaults to [CloseMode::Auto]. Select [CloseMode::Manual] to inspect the queue.
    pub mode: CloseMode,
    /// Input to deterministic host randomness. Defaults to 32 zero bytes. Independent of account keys.
    pub seed: [u8; 32],
}
fn genesis_time() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        stellar_colibri::transaction::unix_seconds()
    }
    #[cfg(target_arch = "wasm32")]
    {
        1_800_000_000
    }
}
impl Default for EnvConfig {
    fn default() -> Self {
        Self {
            preset: None,
            surge: SurgeLimits::default(),
            passphrase: "Standalone Network ; February 2017".into(),
            timestamp: genesis_time(),
            sequence: 1,
            close_seconds: 5,
            base_fee: 100,
            base_reserve: 5_000_000,
            funding: 100_000_000_000,
            capacity: 100,
            history: 1024,
            mode: CloseMode::Auto,
            seed: [0; 32],
        }
    }
}
impl EnvConfig {
    fn validate(&self) -> EnvResult<()> {
        require(
            !self.passphrase.trim().is_empty(),
            "empty network passphrase",
        )?;
        require(
            (1..=i32::MAX as u32).contains(&self.sequence),
            "invalid genesis ledger",
        )?;
        require(self.close_seconds > 0, "zero ledger interval")?;
        self.surge.validate()?;
        require(self.history > 0, "empty history window")?;
        require(
            (1..=4095).contains(&self.capacity),
            "queue must have 1 to 4095 slots",
        )?;
        require(
            self.funding >= i64::from(self.base_reserve) * 2,
            "funding below minimum reserve",
        )
    }
}

/// Inject a single RPC failure. Direct ledger controls remain available.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RpcFault {
    /// Drop the request before dispatch.
    Unavailable,
    /// Process the method, then lose its response. Reconcile submissions by hash.
    LostResponse,
}

/// In-memory network handle. Clones share state. Use [Self::fork] for isolation.
#[derive(Clone)]
pub struct StellarEnv(Arc<Mutex<State>>);
impl Default for StellarEnv {
    fn default() -> Self {
        Self::new()
    }
}
impl StellarEnv {
    /// Start at ledger 1 with no application accounts or contracts. Uses [EnvConfig::default].
    /// Use [Self::for_network] to choose an explicit profile or [Self::with_config] to fix the clock.
    pub fn new() -> Self {
        Self::with_config(EnvConfig::default()).expect("valid default network")
    }
    /// Validate the genesis policy and create a fresh ledger.
    ///
    /// Returns [EnvError::Invalid] for a blank passphrase, invalid sequence, zero close
    /// interval or history, invalid queue or surge limits, or funding below twice the base reserve.
    pub fn with_config(config: EnvConfig) -> EnvResult<Self> {
        config.validate()?;
        Ok(Self::from_state(State::new(config)))
    }
    fn from_state(state: State) -> Self {
        Self(Arc::new(Mutex::new(state)))
    }
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().expect("ledger lock poisoned")
    }

    /// Copy the running policy. `timestamp` and `sequence` retain their genesis values.
    /// Read [Self::header] for the current clock and height. Editing this copy has no effect.
    pub fn config(&self) -> EnvConfig {
        self.state().cfg.clone()
    }
    /// Copy the working XDR header including sequence, close time, reserves and fees.
    /// After [Self::advance_time], `getLatestLedger` still describes the previous close until the next one.
    pub fn header(&self) -> LedgerHeader {
        self.state().book.header.clone()
    }
    /// Switch scheduling without flushing the pending queue.
    pub fn set_mode(&self, mode: CloseMode) {
        self.state().cfg.mode = mode;
    }
    /// Change the per-operation inclusion floor in stroops for subsequent admissions and closes.
    pub fn set_base_fee(&self, fee: u32) {
        let mut s = self.state();
        s.cfg.base_fee = fee;
        s.book.header.base_fee = fee;
    }
    /// Set a protocol cost or limit entry. Invalid fee or TTL settings leave the ledger intact.
    pub fn configure(&self, setting: ConfigSettingEntry) -> EnvResult<()> {
        self.apply_settings([LedgerEntryData::ConfigSetting(setting)])
    }
    /// Create a fixture account with an XLM balance in stroops and return its stored XDR.
    /// Requires an absent account and at least twice the current base reserve. The initial
    /// sequence is the current ledger number shifted left 32 bits. No fee or event is produced.
    pub fn create_account(&self, id: &AccountId, balance: i64) -> EnvResult<AccountEntry> {
        self.state().book.create(id, balance)
    }
    /// Fund an absent account at the configured starting balance. Existing balances are unchanged.
    pub fn fund(&self, id: &AccountId) -> EnvResult<AccountEntry> {
        let mut state = self.state();
        let amount = state.cfg.funding;
        state
            .book
            .account(id)
            .map(Ok)
            .unwrap_or_else(|| state.book.create(id, amount))
    }
    /// Current XLM balance in stroops. A missing account returns None.
    pub fn balance(&self, id: &AccountId) -> Option<i64> {
        self.state().book.account(id).map(|a| a.balance)
    }
    /// Look up a live XDR entry with its last modification sequence and sponsorship extension.
    pub fn entry(&self, key: &LedgerKey) -> Option<LedgerEntry> {
        self.state().book.live(key).cloned()
    }
    /// Read the retained value of expired persistent data or contract code.
    /// Live, missing and discarded temporary keys return None. This inspection
    /// neither makes the entry live nor charges rent.
    pub fn archived_entry(&self, key: &LedgerKey) -> Option<LedgerEntry> {
        let state = self.state();
        state
            .book
            .entries
            .get(key)
            .filter(|_| state.book.archived(key))
            .cloned()
    }
    /// Seed the archive without closing ledgers. The entry must be persistent
    /// contract data or code. Its last live ledger must precede the current
    /// sequence and cannot predate its last modification. Reject duplicate keys.
    /// Use a restore operation or a host invocation to bring the value back.
    pub fn put_archived_entry(&self, entry: LedgerEntry, live_until: u32) -> EnvResult<()> {
        let key = entry.to_key();
        let mut state = self.state();
        let book = &mut state.book;
        book.validate_entry(&entry)?;
        require(
            ledger::expirable(&key) && !ledger::temporary(&key),
            "only persistent entries can be archived",
        )?;
        require(
            live_until < book.seq() && entry.last_modified_ledger_seq <= live_until,
            "invalid archive lifetime",
        )?;
        require(
            !book.entries.contains_key(&key),
            "archive key already present",
        )?;
        book.set_ttl(&key, live_until);
        Arc::make_mut(&mut book.entries).insert(key, entry);
        Ok(())
    }
    /// Insert or replace a fixture without executing a transaction.
    ///
    /// Pass `None` for classic entries. For contract data or code, supply the inclusive last
    /// live sequence, at least the current ledger. Supply a complete [LedgerEntry] with a
    /// valid modification sequence. Invalid combinations fail before insertion.
    /// Use [Self::put_entry_with_ttl] for a captured TTL record, [Self::put_archived_entry]
    /// for expired state and [Self::configure] for protocol settings.
    pub fn put_entry(&self, entry: LedgerEntry, live_until: Option<u32>) -> EnvResult<()> {
        self.state().book.put_fixture(entry, live_until)
    }
    /// Install a contract data or code entry with the complete matching TTL entry.
    /// Use this for replay when the TTL has its own modification sequence or extension.
    /// Both arguments are ledger entries, as recorded by [LedgerEntryChange::State].
    /// Replaces both values atomically. Invalid entries, a mismatched key hash, future
    /// modifications and expired lifetimes leave the ledger unchanged.
    pub fn put_entry_with_ttl(&self, entry: LedgerEntry, ttl: LedgerEntry) -> EnvResult<()> {
        let LedgerEntryData::Ttl(value) = &ttl.data else {
            return Err(invalid("expected a TTL entry"));
        };
        let key = ttl.to_key();
        require(key == ledger::ttl_key(&entry.to_key()), "wrong TTL key")?;
        let mut state = self.state();
        let book = &mut state.book;
        book.validate_entry(&ttl)?;
        book.put_fixture(entry, Some(value.live_until_ledger_seq))?;
        Arc::make_mut(&mut book.entries).insert(key, ttl);
        Ok(())
    }
    /// Add a delta in seconds and return the new Unix timestamp.
    ///
    /// Does not close a ledger, run pending work or age storage. Overflow returns
    /// [EnvError::Invalid] and leaves the clock unchanged. Use [Self::advance_ledgers]
    /// for a deadline expressed in ledger numbers.
    ///
    /// ```rust
    /// use stellar_colibri_testkit::env::StellarEnv;
    /// let env = StellarEnv::new();
    /// let start = env.header();
    /// assert_eq!(env.advance_time(60)?, start.scp_value.close_time.0 + 60);
    /// assert_eq!(env.header().ledger_seq, start.ledger_seq);
    /// # Ok::<(), stellar_colibri_testkit::env::EnvError>(())
    /// ```
    pub fn advance_time(&self, seconds: u64) -> EnvResult<u64> {
        self.state().book.advance_time(seconds)
    }
    /// Close one ledger and return receipts in application order. Bids that did not fit
    /// remain pending without a fee debit or sequence change.
    pub fn close_ledger(&self) -> EnvResult<Vec<Receipt>> {
        let mut state = self.state();
        state.check_advance(1)?;
        Ok(state.commit())
    }
    /// Close `count` consecutive ledgers and return the final sequence. Zero leaves state unchanged.
    /// Each close considers pending work, updates storage lifetimes and adds [EnvConfig::close_seconds].
    /// Rejects sequence or timestamp overflow before the first close. For each close's receipts,
    /// call [Self::close_ledger] in a loop.
    pub fn advance_ledgers(&self, count: u32) -> EnvResult<u32> {
        let mut state = self.state();
        state.check_advance(count)?;
        for _ in 0..count {
            state.commit();
        }
        Ok(state.book.seq())
    }
    /// Inspect queued envelopes in admission order.
    pub fn pending(&self) -> Vec<TransactionEnvelope> {
        self.state().queue.clone()
    }
    /// Preview a single Soroban operation without committing it. The envelope must have no memo.
    /// Invalid inputs can return an error. Inspect the successful RPC result for an `error`
    /// field before decoding `transactionData`. Requested resources include safety margins.
    /// Use [Receipt::host_metrics] for actual execution counters.
    pub fn simulate(&self, envelope: &TransactionEnvelope) -> EnvResult<Value> {
        self.state()
            .simulate(envelope, &json!({"useUpgradedAuth":true}))
    }
    /// Validate a signed envelope and return its [Admission]. Inspect that value even on `Ok`.
    /// In automatic mode a new admission closes the ledger before returning [Admission::Pending].
    /// In manual mode call [Self::close_ledger] and look up the hash with [Self::receipt].
    /// Repeating a known hash returns [Admission::Duplicate] without enqueuing another copy.
    pub fn submit(&self, envelope: TransactionEnvelope) -> EnvResult<Admission> {
        self.state().submit(envelope)
    }
    /// Submit and force a close even in manual mode. Includes previously pending work.
    /// Returns [EnvError::Deferred] with the hash if congestion delays inclusion.
    /// Admission failures return an error. Inspect [Receipt::is_success] for execution failures.
    pub fn execute(&self, envelope: TransactionEnvelope) -> EnvResult<Receipt> {
        self.state().execute(envelope)
    }
    /// Copy the receipt for a confirmed transaction by its 32-byte network hash.
    /// A fee bump uses the outer hash. Missing, pending and no-longer-retained transactions
    /// all return `None`. A receipt can represent a failure. Check [Receipt::is_success].
    pub fn receipt(&self, id: &[u8; 32]) -> Option<Receipt> {
        self.state().receipt(id).cloned()
    }
    /// Take an immutable copy-on-write snapshot including queue and history. Excludes transport faults and timers.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot::capture(&self.state())
    }
    /// Start an isolated ledger from the current state, sharing immutable data until a write.
    /// This is equivalent to `self.snapshot().restore()`. Cloning a handle instead shares writes.
    /// Build new clients from the fork. Existing clients still point at the parent.
    ///
    /// ```rust
    /// use stellar_colibri_testkit::env::StellarEnv;
    /// let original = StellarEnv::new();
    /// let shared = original.clone();
    /// let isolated = original.fork();
    /// isolated.set_base_fee(350);
    /// shared.set_base_fee(200);
    /// assert_eq!(original.fees().base, 200);
    /// assert_eq!(isolated.fees().base, 350);
    /// ```
    pub fn fork(&self) -> Self {
        self.snapshot().restore()
    }
    /// Replace any armed failure with a fault for the next RPC method on this shared ledger.
    /// Prepare the envelope before arming a submission failure. An intervening RPC read
    /// consumes it. Direct controls and inspection methods do not consume the fault.
    pub fn fail_next(&self, fault: RpcFault) {
        self.state().fault = Some(fault);
    }
}

#[cfg(test)]
#[path = "../../tests/unit/mod.rs"]
mod tests;
