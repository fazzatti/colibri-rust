# stellar_colibri::memoize

[API reference](../README.md) · [Control metadata caching](../../guides/cache.md)

Instance-owned caches for successful results, with per-call policy resolution. Use `()` for a getter, or a typed key for method arguments. Include the network identity when sharing a cache between networks. Cloning shares a cache. Independent constructors never share it. Active eviction requires a Tokio timer. `get_with` coalesces concurrent readers of the same key without holding a lock while calling user code. If an initializer is cancelled a waiter can retry.

## On this page

**Struct** [`Memoize`](#struct-memoize) · [`MemoizePolicy`](#struct-memoizepolicy)

## Struct Memoize

Concurrent keyed cache sharing an in-flight loader and cloning its result.

`pub struct Memoize<K, T>` · [Source](../../../stellar-colibri/src/memoize.rs#L78)

[Default implementation](../../../stellar-colibri/src/memoize.rs#L83) selects `Memoize::new(MemoizePolicy::default())`.

| Method | Behavior |
| --- | --- |
| [`pub fn new(policy: MemoizePolicy) -> Self`](../../../stellar-colibri/src/memoize.rs#L91) | Create an empty cache with the supplied policy. |
| [`pub fn with_clock(policy: MemoizePolicy, clock: impl Fn() -> Instant + Send + Sync + 'static) -> Self`](../../../stellar-colibri/src/memoize.rs#L97) | Use an application clock for freshness comparisons. Timed eviction uses Tokio time. |
| [`pub async fn clear(&self)`](../../../stellar-colibri/src/memoize.rs#L108) | Remove all entries. Callers already using a slot can finish. |
| [`pub async fn len(&self) -> usize`](../../../stellar-colibri/src/memoize.rs#L112) | Number of retained keys, including lazily expired or in-flight entries. |
| [`pub async fn is_empty(&self) -> bool`](../../../stellar-colibri/src/memoize.rs#L116) | Whether the cache retains no entries, including in-flight loads. |
| [`pub async fn invalidate(&self, key: &K) -> bool`](../../../stellar-colibri/src/memoize.rs#L126) | Remove a single key and indicate whether it was present. |
| [`pub async fn get<F: Future<Output = Result<T>>>(&self, key: K, load: impl FnOnce() -> F) -> Result<T>`](../../../stellar-colibri/src/memoize.rs#L131) | Obtain a cached value or initialize its slot once using the default policy. |
| [`pub async fn get_with<F: Future<Output = Result<T>>>(&self, key: K, policy: MemoizePolicy, load: impl FnOnce() -> F) -> Result<T>`](../../../stellar-colibri/src/memoize.rs#L141) | Override the freshness check for this read and the policy for any newly created slot. |

## Struct MemoizePolicy

Control reuse, lifetime and failure handling for an asynchronous lookup.

`pub struct MemoizePolicy` · [Source](../../../stellar-colibri/src/memoize.rs#L19)

[Default implementation](../../../stellar-colibri/src/memoize.rs#L31).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`enabled: bool`](../../../stellar-colibri/src/memoize.rs#L22) | `true` | Share cached and in-flight values. Disabling clears this key before running its loader. |
| [`ttl: Option<Duration>`](../../../stellar-colibri/src/memoize.rs#L25) | `None` | Maximum age since the slot was created. `None` leaves the entry without a time limit. |
| [`cache_rejected: bool`](../../../stellar-colibri/src/memoize.rs#L27) | `false` | Retain failures for later reads as well as successful results. |
| [`evict_on_expiry: bool`](../../../stellar-colibri/src/memoize.rs#L29) | `false` | Schedule removal on Tokio at expiry. Otherwise the next lookup checks freshness. |

| Method | Behavior |
| --- | --- |
| [`pub fn expires_after(ttl: Duration) -> Self`](../../../stellar-colibri/src/memoize.rs#L43) | Start with the default policy and limit the lifetime of each entry. |
| [`pub fn disabled() -> Self`](../../../stellar-colibri/src/memoize.rs#L50) | Bypass cached results and remove any previous entry for the requested key. |
