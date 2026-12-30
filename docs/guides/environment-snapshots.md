# Save and replay a checkpoint

A snapshot freezes a point in the test. Take it after expensive setup or just before the step you need to reproduce. You can continue using the original while you serialize the checkpoint. For an immediate branch without saving a reusable checkpoint, use [`fork`](environment-forks.md).

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-snapshot
```

## Restore independent cases in memory

```rust
use stellar_colibri_testkit::env::{EnvConfig, Snapshot, StellarEnv};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let original = StellarEnv::with_config(EnvConfig {
        sequence: 50,
        timestamp: 1_700_000_000,
        ..Default::default()
    })?;
    let checkpoint = original.snapshot();
    original.advance_ledgers(4)?;

    let saved = checkpoint.to_json();
    let loaded = Snapshot::from_json(&saved)?;
    let case = loaded.restore();
    assert_eq!(case.advance_ledgers(1)?, 51);
    assert_eq!(original.header().ledger_seq, 54);
    assert_eq!(loaded.restore().header().ledger_seq, 50);
    assert!(Snapshot::from_json("{}").is_err());
    Ok(())
}
```

Capture is copy-on-write. The JSON representation materializes the data, including signed envelopes. Restore as often as needed. Create new clients and server guards for each restored environment.

## Save a fixture to disk

On native Rust, `Snapshot::save` creates a **new** file. The parent directory must exist. The example below uses a temporary directory so you can run it repeatedly. Replace the path with a fresh filename in a private test directory to keep the checkpoint.

```rust
use stellar_colibri_testkit::env::{Snapshot, StellarEnv};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("colibri-checkpoint-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let file = dir.join("fixture.json");
    let env = StellarEnv::new();
    env.snapshot().save(&file)?;
    env.advance_ledgers(3)?;
    assert!(env.snapshot().save(&file).is_err());
    let from_disk = Snapshot::load(&file)?.restore();
    assert_eq!(from_disk.header().ledger_seq, 1);
    std::fs::remove_file(file)?;
    std::fs::remove_dir(dir)?;
    Ok(())
}
```

The [file example](../../examples/environment/snapshot.rs) uses `tempfile::tempdir()` to clean up even when an assertion fails. For a Wasm consumer, persist `to_json` output with the host's storage API and pass the loaded text to the snapshot reader.

## Capture work between admission and inclusion

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-payment
```

The [payment example](../../examples/environment/payment.rs) sets manual mode and saves the signed envelope **after** `submit` returned `Pending`. The next step on each restored network is `close_ledger()`. Submitting the same bytes again would yield a duplicate. The program delays the second close by an hour. Each recipient gains 1 XLM and the receipts have different close timestamps.

| Preserved on restore | Recreate after restore |
| --- | --- |
| Current header, genesis configuration, effective prices, limits and seed | RPC clients, HTTP listeners and their ports |
| Accounts, trustlines, contracts, TTLs and archived state | Application caches, off-chain databases and external signers |
| Pending envelopes, close mode and retained receipts | Timers, in-flight tasks and injected RPC failures |

## Diagnose a failed replay

- An existing path prevents a save. Use a new name. Never assume a failed write produced a valid fixture.
- The version 1 reader checks the schema, checksum and encoded state. If loading fails, verify the writer version and recover the original file. Make changes through ledger APIs after restoration.
- A checksum helps detect corruption. It provides no confidentiality or source authentication. Only load trusted fixtures and keep them free of production data.
- If a manual-mode client blocks, restart the closer. If requests still hit the parent, rebuild the client with the restored handle.
- History already evicted before capture cannot be recovered from that snapshot. Save earlier or increase `EnvConfig::history` at genesis.

## Reference and examples

[File example](../../examples/environment/snapshot.rs) · [Queued payment](../../examples/environment/payment.rs)

[Fork a ledger and isolate test cases](environment-forks.md) · [Admit, queue and confirm a transaction](environment-submission.md) · [Page through receipts, ledgers and events](environment-history.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
