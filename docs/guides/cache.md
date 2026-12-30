# Control metadata caching

Use `Memoize<K, T>` for repeatable, expensive asynchronous reads such as contract metadata. Concurrent callers for the same key share initialization. A clone shares entries. A separately constructed cache begins empty.

```rust
use stellar_colibri::{Result, memoize::{Memoize, MemoizePolicy}};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    let cache = Memoize::new(MemoizePolicy::expires_after(Duration::from_secs(30)));
    assert_eq!(cache.get("decimals", || async { Ok(7) }).await?, 7);
    assert_eq!(cache.get("decimals", || async { Ok(9) }).await?, 7);
    assert!(cache.invalidate(&"decimals").await);
    assert_eq!(cache.get("decimals", || async { Ok(9) }).await?, 9);
    Ok(())
}
```

## Select a lifetime

| Setting | Default | Effect |
| --- | --- | --- |
| `enabled` | `true` | Share completed and in-flight results |
| `ttl` | `None` | No time limit. A duration counts from slot creation |
| `cache_rejected` | `false` | A later caller may retry a failed load |
| `evict_on_expiry` | `false` | Check on access. Enable for scheduled removal with a Tokio timer |

Use `get_with` for a per-call policy. `disabled()` removes a previous entry for the key and runs the loader. `clear` invalidates the whole instance. A cancelled initializer leaves room for another waiter to try.

Use `()` for a single property on a handle. Across contracts, include the network identity, address and arguments in the key. Invalidate on upgrade. Account sequences, authorization nonces and submission results change independently of the cache and need a fresh source of truth.

## Exercise expiry without sleeping

A metadata cache and a Stellar ledger have independent clocks. Inject a monotonic clock for an exact freshness check. This example stores token decimals for 30 seconds and reads a changed value after 31 seconds.

```rust
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
use stellar_colibri::{Result, memoize::{Memoize, MemoizePolicy}};
use tokio::time::{Duration, Instant};

#[tokio::main]
async fn main() -> Result<()> {
    let elapsed = Arc::new(AtomicU64::new(0));
    let clock = elapsed.clone();
    let start = Instant::now();
    let policy = MemoizePolicy::expires_after(Duration::from_secs(30));
    let cache = Memoize::with_clock(policy, move || {
        start + Duration::from_secs(clock.load(Ordering::Relaxed))
    });
    let key = ("local", "token-a", "decimals");
    assert_eq!(cache.get(key, || async { Ok(7) }).await?, 7);
    elapsed.store(29, Ordering::Relaxed);
    assert_eq!(cache.get(key, || async { Ok(9) }).await?, 7);
    elapsed.store(31, Ordering::Relaxed);
    assert_eq!(cache.get(key, || async { Ok(9) }).await?, 9);
    Ok(())
}
```

The clock controls freshness on lookup. Scheduled removal with `evict_on_expiry` uses Tokio time. If testing that specific policy, drive the runtime's clock too.

## Bypass stale metadata after a deployment

```rust
use stellar_colibri::{Result, memoize::{Memoize, MemoizePolicy}};

#[tokio::main]
async fn main() -> Result<()> {
    let cache = Memoize::new(MemoizePolicy::default());
    cache.get("spec", || async { Ok("before") }).await?;
    let fresh = cache.get_with("spec", MemoizePolicy::disabled(),
        || async { Ok("after") }).await?;
    assert_eq!(fresh, "after");
    assert!(cache.is_empty().await);
    Ok(())
}
```

Disabling the cache for a call removes the previous slot and leaves the bypass result uncached. The following ordinary read will load again. Include a fork or fixture identifier when branches can diverge under the same passphrase and contract ID. Prefer independent caches for independent tests.

## Reference and examples

[`stellar_colibri::memoize`](../reference/runtime/memoize.md)

[Spend a token allowance](../../examples/sep41-token/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
