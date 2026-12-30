# Stellar Colibri environment

Test a Stellar backend on an isolated ledger. Submit real signed XDR through a Colibri client, inspect the accounts directly, and fork a paid transaction into independent scenarios. Soroban runs the contract Wasm in the Rust host. The same ledger can run inside a TypeScript test.

Enable `env` on `stellar-colibri-testkit` under `[dev-dependencies]`. The ordinary Rust runtime stays in `stellar-colibri`. Use only disposable keys. Never use production secrets with this test environment. The protocol 30 host includes a dependency with a [timing advisory](https://rustsec.org/advisories/RUSTSEC-2026-0387.html).

## Run an in-process payment

Add `stellar-colibri = "1.1.0"` and Tokio with `macros` and `rt-multi-thread` to the same development dependencies. Save this program under `examples/local_payment.rs` in your own crate and run `cargo run --example local_payment`. The seeds below are public fixtures. The selected Testnet settings do not contact Testnet.

```rust
use stellar_colibri::{LocalSigner, TransactionConfig};
use stellar_colibri_testkit::env::{NetworkPreset, StellarEnv};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::for_network(NetworkPreset::Testnet);
    let client = env.client();
    let payer = LocalSigner::from_seed([1; 32]);
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    client.fund(&payer.public_key()).await?;
    client.fund(&payee).await?;
    let initial = env.balance(&payee).ok_or("Missing destination")?;
    let tx = TransactionConfig::signed_by(&payer).timeout(60);
    let result = client.native_xlm().transfer(payee.clone(), "1", tx).await?;
    assert_eq!(env.balance(&payee), Some(initial + 10_000_000));
    assert_eq!(env.header().ledger_seq, 2);
    println!("Confirmed payment {}", result.submission.hash);
    Ok(())
}
```

[StellarEnv::client] supplies the existing SDK client with local transports. [StellarEnv::serve] gives a separate backend an HTTP endpoint with [Server::network_config]. Keep the server guard alive and call [Server::shutdown] when the backend stops.

## Advance time without closing

```rust
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

let env = StellarEnv::with_config(EnvConfig {
    timestamp: 1_700_000_000,
    ..Default::default()
})?;
assert_eq!(env.advance_time(3_600)?, 1_700_003_600);
assert_eq!(env.header().ledger_seq, 1);
# Ok::<(), stellar_colibri_testkit::env::EnvError>(())
```

[StellarEnv::advance_time] moves Unix seconds. [StellarEnv::advance_ledgers] also closes ledgers and advances storage lifetimes. Use [StellarEnv::close_ledger] for receipts in application order. [StellarEnv::interval] starts a background closer on native Tokio. Keep the timer guard until polling finishes.

## Try a fork

`StellarEnv::clone` shares writes. [StellarEnv::fork] gives the next test an independent state. Clients built before a fork are still connected to the original.

```rust
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

let env = StellarEnv::with_config(EnvConfig {
    timestamp: 1_700_000_000,
    ..EnvConfig::default()
})?;
let id = LocalSigner::from_seed([3; 32]).public_key();
env.fund(&id)?;
let branch = env.fork();
branch.set_base_fee(350);
branch.advance_time(60)?;
branch.advance_ledgers(2)?;
assert_eq!(branch.balance(&id), Some(100_000_000_000));
assert_eq!(branch.header().ledger_seq, 3);
assert_eq!(env.header().ledger_seq, 1);
assert_eq!(env.fees().base, 100);
# Ok::<(), stellar_colibri_testkit::env::EnvError>(())
```

## Replay a checkpoint

```rust
use stellar_colibri_testkit::env::{Snapshot, StellarEnv};

let env = StellarEnv::new();
let text = env.snapshot().to_json();
env.advance_ledgers(3)?;
let checkpoint = Snapshot::from_json(&text)?;
let restored = checkpoint.restore();
assert_eq!(restored.header().ledger_seq, 1);
assert_eq!(env.header().ledger_seq, 4);
# Ok::<(), stellar_colibri_testkit::env::EnvError>(())
```

Native callers can write to a new file with [Snapshot::save] and reopen it with [Snapshot::load]. Each [Snapshot::restore] is independent. Recreate clients, timers, listeners and one-shot faults after restoring. Treat serialized state as sensitive test data.

## Pick an entry point

- Use `env.client()` to run Colibri's ordinary building, simulation, signing and polling in process. It observes the environment clock.
- Use `env.serve().await?` in a Tokio runtime and pass `server.network_config()` to your application. The listener binds only to loopback. Keep the server guard alive for the test. RPC and Friendbot share ledger state. Horizon is excluded.
- Use `env.submit(envelope)` and `env.close_ledger()` to separate admission from application in manual mode. Use `env.execute(envelope)` for a forced close. Under congestion it can return `EnvError::Deferred` while the transaction stays pending.
- Use `env.snapshot()` to capture configuration, entries, signed envelopes and retained history. Save it to a new file or exchange the versioned JSON with the TypeScript API. Treat snapshots as trusted fixtures.

## Match a network

Use `StellarEnv::for_network(NetworkPreset::Testnet)` to start with Testnet's protocol 30 settings. `NetworkPreset::Mainnet` and `NetworkPreset::Quickstart` select independent profiles. These presets contain cost tables, resource and ledger limits, rent, archival lifetimes, frozen keys and network policy. Each starts with empty application state and a standalone passphrase. The compatibility default without a preset retains the original Testnet cost tables.

Use `StellarEnv::settings_request()` with `getLedgerEntries` and pass the result to `load_settings` to capture the current rent window. A snapshot preserves the resulting rates. To test restoration, use `put_archived_entry` to supply expired persistent state and `archived_entry` to inspect it. A new ledger discards expired temporary entries. For a live contract or data entry with its original TTL record, use [StellarEnv::put_entry_with_ttl]. The two entries must match. Use [StellarEnv::put_entry] when only the expiration sequence is known.

Set `EnvConfig::mode` to `CloseMode::Manual` and customize `EnvConfig::surge` to test competing bids. Inspect `Receipt::inclusion_rate` and `Receipt::host_metrics()` after inclusion. The counters measure execution. The amounts requested during simulation include a safety margin.

The simulator models classic operations, fees, metadata, expiration and ledger closes. It omits consensus, peer propagation, physical bucket-list eviction and Horizon. Use Stellar Quickstart to verify network-specific differences.

## Find a worked example

- [Choose network settings](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-networks.md), [seed fixture accounts](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-accounts.md) and [test classic rollback](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-classic.md).
- [Advance time](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-time.md), [fork a ledger](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-forks.md) or [save a snapshot](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-snapshots.md).
- [Inspect pending work](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-submission.md), [reconcile a lost response](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-recovery.md) and [page through history](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-history.md).
- [Measure contract execution](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-contracts.md), [test surge pricing](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-fees.md) and [restore a footprint](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-archive.md).

[Testing guide](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment.md) · [Rust API](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/testkit/env.md) · [Rust and TypeScript lessons](https://github.com/fazzatti/colibri-rust/blob/main/examples/environment/README.md)
