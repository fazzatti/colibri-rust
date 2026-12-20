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

## Reference and examples

[`stellar_colibri::memoize`](../reference/runtime/memoize.md)

[Spend a token allowance](../../examples/sep41-token/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
