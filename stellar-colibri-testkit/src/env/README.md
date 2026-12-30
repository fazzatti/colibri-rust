# Stellar Colibri environment

Test a Stellar backend on an isolated ledger. Submit real signed XDR through a Colibri client, inspect the accounts directly, and fork a paid transaction into independent scenarios. Soroban runs the contract Wasm in the Rust host. The same ledger can run inside a TypeScript test.

## Try a fork

Add `stellar-colibri-testkit = { version = "1.1.0", features = ["env"] }` and `stellar-colibri = "1.1.0"` to `[dev-dependencies]`. The host stays out of production builds of the SDK. This example runs offline.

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

[Testing guide](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment.md) · [Rust API](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/testkit/env.md) · [Rust and TypeScript lessons](https://github.com/fazzatti/colibri-rust/blob/main/examples/environment/README.md)
