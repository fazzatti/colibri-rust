# Advance time, close ledgers and run a timer

Choose the unit used by the application. A deadline expressed as a Unix timestamp can be crossed without a close. A contract storage lifetime, sequence bound or history window needs a change in ledger height. Use the [test dependencies](environment.md#add-a-test-dependency) for the Rust snippets here.

## Advance just the clock

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-time
```

```rust
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::with_config(EnvConfig {
        sequence: 7,
        timestamp: 1_700_000_000,
        ..Default::default()
    })?;
    let deadline = 1_700_003_600;
    assert_eq!(env.advance_time(3_599)?, deadline - 1);
    assert_eq!(env.advance_time(1)?, deadline);
    assert_eq!(env.header().scp_value.close_time.0, deadline);
    assert_eq!(env.header().ledger_seq, 7);
    Ok(())
}
```

`advance_time` takes a delta in whole seconds and returns the resulting Unix time. The host clock keeps running normally. This call leaves pending transactions in the queue. Contract TTLs and the history window stay at the same ledger height. If a time-bound transaction is already in the queue, drive the next close and inspect the outcome separately.

Use `header()` for the current time and sequence. `config().timestamp` and `config().sequence` retain the genesis values. Passing an absolute Unix timestamp as the delta would jump far into the future. If a case needs to travel backwards, [restore a checkpoint](environment-snapshots.md).

## Compare the working clock with the last RPC close

The direct header shows the current test clock. `getLatestLedger` reports the most recent **closed** header. A time jump alone creates no new historical record. The next close includes the jump and the configured close interval. Add `serde_json` to run this check.

```rust
use serde_json::json;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::with_config(EnvConfig {
        timestamp: 1_700_000_000,
        ..Default::default()
    })?;
    env.advance_time(10)?;
    assert_eq!(env.header().scp_value.close_time.0, 1_700_000_010);
    assert_eq!(env.rpc("getLatestLedger", json!({}))?["closeTime"], "1700000000");
    env.close_ledger()?;
    assert_eq!(env.rpc("getLatestLedger", json!({}))?["closeTime"], "1700000015");
    Ok(())
}
```

## Close a fixed number of ledgers

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-ledgers
```

```rust
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::with_config(EnvConfig {
        sequence: 40,
        timestamp: 1_700_000_000,
        close_seconds: 7,
        ..Default::default()
    })?;
    assert_eq!(env.advance_ledgers(3)?, 43);
    assert_eq!(env.header().scp_value.close_time.0, 1_700_000_021);
    let included = env.close_ledger()?;
    assert!(included.is_empty());
    assert_eq!(env.header().ledger_seq, 44);
    assert_eq!(env.header().scp_value.close_time.0, 1_700_000_028);
    Ok(())
}
```

`advance_ledgers(n)` runs each intervening close and returns the final sequence. Use `close_ledger()` in a loop when it matters which transaction entered which ledger. Each close adds `close_seconds`, including an empty close. A previous `advance_time` jump is added to this elapsed time.

Suppose a contract key is live through ledger 42. From 40, advance by 2 and check the value. Close again to exercise expiry. For long lifetimes, put the fixture near its boundary or insert an already archived value. Closing millions of empty ledgers still processes each transition.

## Drive a polling client from Tokio

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-timer
```

```rust
use stellar_colibri_testkit::env::{CloseMode, StellarEnv};
use tokio::time::{sleep, timeout, Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let timer = env.interval(Duration::from_millis(20))?;
    timeout(Duration::from_secs(5), async {
        while env.header().ledger_seq < 3 {
            sleep(Duration::from_millis(5)).await;
        }
    }).await?;
    drop(timer);
    assert_eq!(env.config().mode, CloseMode::Manual);
    env.set_mode(CloseMode::Auto);
    Ok(())
}
```

`interval` measures real elapsed time between closes. Each tick still adds five simulated seconds by default. The guard owns the background task. Keep it alive until polling finishes and drop it before resuming automatic mode. A zero period is rejected. The scheduler can deliver extra ticks, so wait for a condition with a deadline. Use explicit closes for exact-height assertions.

The in-process client reads ledger time when constructing transactions. A separate HTTP client typically reads system time. Align those clocks or set explicit bounds if you see a too-early or too-late result.

## Reference and examples

[Clock source](../../examples/environment/time.rs) · [Close source](../../examples/environment/ledgers.rs) · [Timer source](../../examples/environment/timer.rs)

[Admit, queue and confirm a transaction](environment-submission.md) · [Expire, extend and restore contract storage](environment-archive.md) · [Connect a backend through RPC or Wasm](environment-rpc.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
