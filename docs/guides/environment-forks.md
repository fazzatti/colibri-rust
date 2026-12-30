# Fork a ledger and isolate test cases

Fork when the next test needs the same starting ledger and must be free to modify it. A common setup funds accounts and deploys a contract once, then forks before each independent invocation. Use a clone when the test and the application should see each other's writes.

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-fork
```

## Observe shared and isolated writes

```rust
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::StellarEnv;

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let original = StellarEnv::new();
    let owner = LocalSigner::from_seed([1; 32]).public_key();
    let newcomer = LocalSigner::from_seed([2; 32]).public_key();
    original.create_account(&owner, 20_000_000)?;

    let observer = original.clone();
    let branch = original.fork();
    assert_eq!(branch.balance(&owner), Some(20_000_000));

    branch.create_account(&newcomer, 30_000_000)?;
    assert_eq!(original.balance(&newcomer), None);
    observer.create_account(&newcomer, 50_000_000)?;
    assert_eq!(original.balance(&newcomer), Some(50_000_000));
    assert_eq!(branch.balance(&newcomer), Some(30_000_000));
    Ok(())
}
```

The fork initially sees the original account. It can create the newcomer without creating that account on the parent. The clone writes to the parent, so the same ID ends up holding different balances. Neither creation requires signing or closes a ledger.

## Bind each client to its own branch

```rust
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = StellarEnv::new();
    let first = base.fork();
    let second = base.fork();
    let first_client = first.client();
    let second_client = second.client();

    first.advance_ledgers(4)?;
    second.advance_ledgers(1)?;
    assert_eq!(first_client.rpc().latest_ledger().await?.sequence, 5);
    assert_eq!(second_client.rpc().latest_ledger().await?.sequence, 2);
    assert_eq!(base.header().ledger_seq, 1);
    Ok(())
}
```

A client, contract handle or URL obtained from the parent still targets the parent. Rebuild those handles using `branch.client()` or a new `branch.serve()`. On an existing deployment, keep the contract ID and load the interface on the new client. See the [counter](../../examples/environment/counter.rs) for the complete call.

## Pick a boundary

| Operation | What the new handle sees | Use it for |
| --- | --- | --- |
| `clone()` | The current and future writes on the same state | A task driving ledger closes for a polling client |
| `fork()` | An isolated copy of the state at the call | Exploring a different fee policy, payment or storage lifetime |
| `snapshot()` then `restore()` | Independent runs from a named immutable checkpoint | Reusing the same fixture after the original has changed |
| `StellarEnv::new()` | Fresh application state | Checking first-use setup |

A fork uses copy-on-write storage. It inherits the current header, configuration, entries, archive, pending work and retained history. A timer, open server or pending transport fault stays with the original handle. If a fork appears to run a payment twice, check whether the starting queue already contained the signed envelope. Fork before submission to test different payments, or immediately after admission to compare different close conditions.

## Reference and examples

[Fork source](../../examples/environment/fork.rs) · [Replay a queued payment](../../examples/environment/payment.rs)

[Save and replay a checkpoint](environment-snapshots.md) · [Simulate and measure a contract call](environment-contracts.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
