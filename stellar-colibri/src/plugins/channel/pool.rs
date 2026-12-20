use super::*;
use core::num::NonZeroUsize;
use leasing::{Admission, Release};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Mutex, MutexGuard},
};
use tokio::sync::Notify;

/// The admission limit has been reached for pending channel requests.
pub const CNC_CAPACITY: ErrorCode =
    ErrorCode::new("CNC_CAPACITY", "CAPACITY", "concurrency", "convee");
/// The requested channel concurrency or pending cap is invalid.
pub const CNC_CONFIG: ErrorCode = ErrorCode::new(
    "CNC_CONFIG",
    "INVALID_CONFIGURATION",
    "concurrency",
    "convee",
);

fn invalid_limit(value: usize) -> bool {
    !(1..=(1_u64 << 53) - 1).contains(&(value as u64))
}

/// Upper bounds on active and outstanding channel requests.
/// Present limits must be positive integers no larger than 2⁵³ − 1, so
/// configurations round-trip through the TypeScript plugin.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChannelLimits {
    /// Maximum simultaneous leases. Defaults to the size of the available pool.
    pub concurrency: Option<usize>,
    /// Counts active runs as well as waiters, even before channels are registered.
    pub max_pending: Option<usize>,
}
/// Instantaneous channel pool occupancy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelStats {
    /// Total number of registered accounts.
    pub total: usize,
    /// Distinct runs holding an allocation.
    pub active: usize,
    /// Distinct admitted runs waiting for a channel.
    pub waiting: usize,
}
struct Run {
    references: NonZeroUsize,
    channel: Option<NativeAccount>,
}
#[derive(Default)]
struct State {
    available: Vec<NativeAccount>,
    runs: BTreeMap<u64, Run>,
    waiting: VecDeque<u64>,
}
impl State {
    fn active(&self) -> usize {
        self.runs.len() - self.waiting.len()
    }
    fn all(&self) -> impl Iterator<Item = &NativeAccount> {
        self.available
            .iter()
            .chain(self.runs.values().filter_map(|r| r.channel.as_ref()))
    }
    fn register(&mut self, channel: NativeAccount) {
        if !self.all().any(|other| channel.address() == other.address()) {
            self.available.push(channel)
        }
    }
    fn admit(&mut self, run: u64, max: usize) -> Result<()> {
        let pending = self.runs.len();
        let existing = self.runs.get_mut(&run);
        match leasing::admit(existing.as_deref().map(|r| r.references), pending, max) {
            Admission::Share(count) => {
                existing.expect("existing reservation").references = count;
                return Ok(());
            }
            Admission::Full => {
                return Err(CNC_CAPACITY.data(json!({"maxPending":max})).with_cause(
                    convee::BatchError::new(CNC_CAPACITY.code, "the channel pool is at capacity"),
                ));
            }
            Admission::Queue => {}
        }
        self.waiting.push_back(run);
        self.runs.insert(
            run,
            Run {
                references: NonZeroUsize::MIN,
                channel: None,
            },
        );
        Ok(())
    }
    fn assign(&mut self, limit: usize) {
        let count = leasing::dispatch(
            self.active(),
            limit,
            self.available.len(),
            self.waiting.len(),
        );
        for _ in 0..count {
            let id = self.waiting.pop_front().expect("count bounded by queue");
            self.runs.get_mut(&id).expect("queued run").channel = self.available.pop();
        }
    }
    fn release(&mut self, id: u64) {
        let run = self.runs.get_mut(&id).expect("live lease");
        match leasing::release(run.references, run.channel.is_some()) {
            Release::Retain(next) => {
                run.references = next;
                return;
            }
            Release::Return => self
                .available
                .push(run.channel.take().expect("allocated channel")),
            Release::Cancel => self.waiting.retain(|i| *i != id),
        }
        self.runs.remove(&id);
    }
}
struct Inner {
    state: Mutex<State>,
    changed: Notify,
    limits: ChannelLimits,
}
/// Cloneable FIFO pool. Independent pipeline runs cannot hold the same channel
/// concurrently.
#[derive(Clone)]
pub struct ChannelPool(Arc<Inner>);
impl ChannelPool {
    /// Register initial accounts with concurrency limited by the pool size.
    pub fn new(channels: impl IntoIterator<Item = NativeAccount>) -> Self {
        let pool = Self::empty(ChannelLimits::default());
        pool.register(channels);
        pool
    }
    fn empty(limits: ChannelLimits) -> Self {
        Self(Arc::new(Inner {
            state: Mutex::default(),
            changed: Notify::new(),
            limits,
        }))
    }
    /// Create a pool with checked positive concurrency and admission limits.
    pub fn with_limits(
        channels: impl IntoIterator<Item = NativeAccount>,
        limits: ChannelLimits,
    ) -> Result<Self> {
        if limits.concurrency.is_some_and(invalid_limit)
            || limits.max_pending.is_some_and(invalid_limit)
        {
            return Err(CNC_CONFIG.caused_by(convee::BatchError::new(
                CNC_CONFIG.code,
                "channel limits must be positive safe integers",
            )));
        }
        let pool = Self::empty(limits);
        pool.register(channels);
        Ok(pool)
    }
    fn state(&self) -> MutexGuard<'_, State> {
        self.0
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
    pub(super) fn storage_key(&self) -> String {
        format!("{CHANNEL_ACCOUNTS_PLUGIN_ID}:{:p}", self.0)
    }
    fn dispatch(&self, mut state: MutexGuard<'_, State>) {
        state.assign(self.0.limits.concurrency.unwrap_or(usize::MAX));
        drop(state);
        self.0.changed.notify_waiters();
    }
    /// Add distinct channels and assign free accounts to waiting runs.
    pub fn register(&self, channels: impl IntoIterator<Item = NativeAccount>) {
        // Evaluate caller iterators outside the pool lock.
        let incoming = channels.into_iter().collect::<Vec<_>>();
        let mut state = self.state();
        for channel in incoming {
            state.register(channel)
        }
        self.dispatch(state)
    }
    /// Snapshot both free and leased accounts.
    pub fn channels(&self) -> Vec<NativeAccount> {
        self.state().all().cloned().collect()
    }
    /// Read occupancy under a single pool lock.
    pub fn stats(&self) -> ChannelStats {
        let s = self.state();
        let active = s.active();
        ChannelStats {
            total: active + s.available.len(),
            active,
            waiting: s.waiting.len(),
        }
    }
    fn assigned(&self, id: u64) -> Option<NativeAccount> {
        self.state().runs.get(&id).and_then(|v| v.channel.clone())
    }
    /// Look up the account already leased to a run without acquiring it.
    pub fn allocation(&self, id: u64) -> Result<NativeAccount> {
        self.assigned(id)
            .ok_or_else(|| PLG_CHA_003.data(json!({"runId":id})))
    }
    fn reserve(&self, id: u64) -> Result<Reservation> {
        let mut state = self.state();
        state.admit(id, self.0.limits.max_pending.unwrap_or(usize::MAX))?;
        self.dispatch(state);
        Ok(Reservation {
            pool: self.clone(),
            id,
        })
    }
    /// FIFO among runs. Concurrent requests for one run share one allocation.
    /// Dropping the last outstanding request or lease returns all capacity.
    pub async fn acquire(&self, id: u64) -> Result<ChannelLease> {
        let reservation = self.reserve(id)?;
        loop {
            let changed = self.0.changed.notified();
            if let Some(channel) = self.assigned(id) {
                return Ok(ChannelLease {
                    reservation,
                    channel,
                });
            }
            changed.await;
        }
    }
}
struct Reservation {
    pool: ChannelPool,
    id: u64,
}
impl Drop for Reservation {
    fn drop(&mut self) {
        let mut state = self.pool.state();
        state.release(self.id);
        self.pool.dispatch(state)
    }
}
/// Scoped allocation. Dropping the last lease or outstanding reservation releases its
/// account.
#[must_use = "the lease returns the account to the pool when dropped"]
pub struct ChannelLease {
    reservation: Reservation,
    channel: NativeAccount,
}
impl ChannelLease {
    /// Account reserved for this run.
    pub fn channel(&self) -> &NativeAccount {
        &self.channel
    }
    /// Convee run sharing this lease.
    pub fn run_id(&self) -> u64 {
        self.reservation.id
    }
}
