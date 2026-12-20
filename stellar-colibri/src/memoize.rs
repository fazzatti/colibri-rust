//! Instance-owned caches for successful results, with per-call policy resolution.
//!
//! Use `()` for a getter, or a typed key for method arguments. Include the
//! network identity when sharing a cache between networks. Cloning shares a cache.
//! Independent constructors never share it. Active eviction requires a Tokio timer.
//!
//! `get_with` coalesces concurrent readers of the same key without holding a
//! lock while calling user code. If an initializer is cancelled a waiter can retry.
use crate::Result;
use std::{collections::HashMap, hash::Hash, sync::Arc, time::Duration};
use tokio::{
    sync::{Mutex, OnceCell},
    task::AbortHandle,
    time::{Instant, sleep_until},
};

/// Control reuse, lifetime and failure handling for an asynchronous lookup.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct MemoizePolicy {
    /// Share cached and in-flight values. Disabling clears this key before running its
    /// loader.
    pub enabled: bool,
    /// Maximum age since the slot was created. `None` leaves the entry without a time
    /// limit.
    pub ttl: Option<Duration>,
    /// Retain failures for later reads as well as successful results.
    pub cache_rejected: bool,
    /// Schedule removal on Tokio at expiry. Otherwise the next lookup checks freshness.
    pub evict_on_expiry: bool,
}
impl Default for MemoizePolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            ttl: None,
            cache_rejected: false,
            evict_on_expiry: false,
        }
    }
}
impl MemoizePolicy {
    /// Start with the default policy and limit the lifetime of each entry.
    pub fn expires_after(ttl: Duration) -> Self {
        Self {
            ttl: Some(ttl),
            ..Self::default()
        }
    }
    /// Bypass cached results and remove any previous entry for the requested key.
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            ..Self::default()
        }
    }
    fn fresh(self, age: Duration) -> bool {
        self.ttl.is_none_or(|ttl| !ttl.is_zero() && age <= ttl)
    }
}

struct Slot<T> {
    created: Instant,
    result: OnceCell<Result<T>>,
    cache_rejected: bool,
    eviction: std::sync::OnceLock<AbortHandle>,
}
impl<T> Drop for Slot<T> {
    fn drop(&mut self) {
        if let Some(handle) = self.eviction.take() {
            handle.abort();
        }
    }
}
type Storage<K, T> = Mutex<HashMap<K, Arc<Slot<T>>>>;

/// Concurrent keyed cache sharing an in-flight loader and cloning its result.
#[derive(Clone)]
pub struct Memoize<K, T> {
    entries: Arc<Storage<K, T>>,
    policy: MemoizePolicy,
    clock: Arc<dyn Fn() -> Instant + Send + Sync>,
}
impl<K, T> Default for Memoize<K, T> {
    fn default() -> Self {
        Self::new(MemoizePolicy::default())
    }
}
impl<K, T> Memoize<K, T> {
    /// Create an empty cache with the supplied policy.
    #[must_use]
    pub fn new(policy: MemoizePolicy) -> Self {
        Self::with_clock(policy, Instant::now)
    }
    /// Use an application clock for freshness comparisons. Timed eviction uses Tokio
    /// time.
    #[must_use]
    pub fn with_clock(
        policy: MemoizePolicy,
        clock: impl Fn() -> Instant + Send + Sync + 'static,
    ) -> Self {
        Self {
            entries: Arc::new(Mutex::new(HashMap::new())),
            policy,
            clock: Arc::new(clock),
        }
    }
    /// Remove all entries. Callers already using a slot can finish.
    pub async fn clear(&self) {
        self.entries.lock().await.clear();
    }
    /// Number of retained keys, including lazily expired or in-flight entries.
    pub async fn len(&self) -> usize {
        self.entries.lock().await.len()
    }
    /// Whether the cache retains no entries, including in-flight loads.
    pub async fn is_empty(&self) -> bool {
        self.entries.lock().await.is_empty()
    }
}
impl<K, T> Memoize<K, T>
where
    K: Hash + Eq + Clone + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    /// Remove a single key and indicate whether it was present.
    pub async fn invalidate(&self, key: &K) -> bool {
        self.entries.lock().await.remove(key).is_some()
    }

    /// Obtain a cached value or initialize its slot once using the default policy.
    pub async fn get<F: Future<Output = Result<T>>>(
        &self,
        key: K,
        load: impl FnOnce() -> F,
    ) -> Result<T> {
        self.get_with(key, self.policy, load).await
    }

    /// Override the freshness check for this read and the policy for any newly created
    /// slot.
    pub async fn get_with<F: Future<Output = Result<T>>>(
        &self,
        key: K,
        policy: MemoizePolicy,
        load: impl FnOnce() -> F,
    ) -> Result<T> {
        if !policy.enabled {
            self.invalidate(&key).await;
            return load().await;
        }
        let slot = self.slot(&key, policy).await;
        let result = slot.result.get_or_init(load).await;
        if result.is_err() && !slot.cache_rejected {
            remove_current(&self.entries, &key, &slot).await;
        }
        result.clone()
    }
    async fn slot(&self, key: &K, policy: MemoizePolicy) -> Arc<Slot<T>> {
        let mut entries = self.entries.lock().await;
        let now = (self.clock)();
        if let Some(slot) = entries.get(key)
            && policy.fresh(now.saturating_duration_since(slot.created))
        {
            return slot.clone();
        }
        let slot = Arc::new(Slot {
            created: now,
            result: OnceCell::new(),
            cache_rejected: policy.cache_rejected,
            eviction: std::sync::OnceLock::new(),
        });
        if let Some(at) = policy
            .ttl
            .filter(|_| policy.evict_on_expiry)
            .and_then(|ttl| Instant::now().checked_add(ttl))
        {
            let timer = tokio::spawn(expire(
                Arc::downgrade(&self.entries),
                key.clone(),
                Arc::downgrade(&slot),
                at,
            ));
            slot.eviction.get_or_init(|| timer.abort_handle());
        }
        entries.insert(key.clone(), slot.clone());
        slot
    }
}
async fn remove_current<K: Hash + Eq, T>(
    entries: &Storage<K, T>,
    key: &K,
    expected: &Arc<Slot<T>>,
) {
    let mut map = entries.lock().await;
    if map
        .get(key)
        .is_some_and(|current| Arc::ptr_eq(current, expected))
    {
        map.remove(key);
    }
}

async fn expire<K: Hash + Eq, T>(
    entries: std::sync::Weak<Storage<K, T>>,
    key: K,
    expected: std::sync::Weak<Slot<T>>,
    deadline: Instant,
) {
    sleep_until(deadline).await;
    if let (Some(entries), Some(slot)) = (entries.upgrade(), expected.upgrade()) {
        remove_current(&entries, &key, &slot).await;
    }
}

#[cfg(test)]
#[path = "../tests/unit/memoize.rs"]
mod tests;
