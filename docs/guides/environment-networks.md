# Choose a preset or import network settings

Choose a preset to test the effect of a network policy on local code. The name identifies a captured protocol 30 configuration. The new ledger has no funded user accounts, uploaded code, live contract data or historical transactions. It keeps a standalone signature domain and performs no public RPC call at startup.

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-presets
```

## Read the selected policy

```rust
use stellar_colibri_testkit::env::{NetworkPreset, StellarEnv, xdr::{ConfigSettingEntry, ConfigSettingId}};

fn main() {
    let env = StellarEnv::for_network(NetworkPreset::Mainnet);
    let Some(ConfigSettingEntry::StateArchival(policy)) =
        env.setting(ConfigSettingId::StateArchival) else { panic!("Missing archival policy") };
    assert_eq!(policy.min_persistent_ttl, 2_073_600);
    assert_eq!(env.header().max_tx_set_size, 1_000);
}
```

| Preset | Settings source | Classic operations per ledger | Minimum temporary TTL | Minimum persistent TTL |
| --- | --- | ---: | ---: | ---: |
| `Quickstart` | Standalone Core 30.0.0 | 100 | 720 | 120,960 |
| `Testnet` | Ledger 6,512,468 | 200 | 720 | 120,960 |
| `Mainnet` | Ledger 66,258,900 | 1,000 | 17,280 | 2,073,600 |

All lifetimes are in ledgers. The maximum is 3,110,400. The presets include the cost tables, rent curve, state-size window, eviction cursor, resource and execution limits, frozen ledger keys and permitted transaction hashes. See [configuration provenance](../../NOTICE.md#compatibility-data). To set time or queue options as well, supply `preset: Some(NetworkPreset::Testnet)` in `EnvConfig`. Omitting `preset` in Rust or the low-level Wasm constructor retains the original fixed Testnet 6,508,333 cost tables.

An account ID alone carries no balance or sequence. Use [fixture accounts](environment-accounts.md) and [complete storage entries](environment-archive.md#replay-a-contract-entry-with-its-ttl) to supply the state your call reads. Contract IDs, signatures and deterministic host behavior depend on more than the prices. See [replay requirements](environment-parity.md).

## Customize genesis

```rust
use stellar_colibri_testkit::env::{CloseMode, EnvConfig, NetworkPreset, StellarEnv};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::with_config(EnvConfig {
        preset: Some(NetworkPreset::Testnet),
        sequence: 40,
        timestamp: 1_700_000_000,
        close_seconds: 7,
        history: 16,
        capacity: 8,
        mode: CloseMode::Manual,
        seed: [9; 32],
        ..Default::default()
    })?;
    assert_eq!(env.header().max_tx_set_size, 200);
    assert_eq!(env.header().ledger_seq, 40);
    assert_eq!(env.config().mode, CloseMode::Manual);
    Ok(())
}
```

| Field | Default when omitted | What to decide |
| --- | --- | --- |
| `preset` | `None` | Compatibility tables from Testnet ledger 6,508,333 and 100 classic operations. Choose an explicit preset for the captures above. |
| `sequence`, `timestamp` | 1, native system time in Unix seconds | Set both for deterministic fixtures. The raw Wasm default time is 1,800,000,000. Sequence starts in `1..=i32::MAX`. |
| `close_seconds`, `mode` | 5, `Auto` | The step must be positive. Use `Manual` for queued work and explicit closes. |
| `base_fee`, `base_reserve` | 100, 5,000,000 stroops | Per-operation inclusion floor and reserve unit. Keep reserve requirements in funding tests. |
| `funding` | 100,000,000,000 stroops | A new Friendbot account must cover twice the reserve. |
| `capacity`, `surge` | 100, preset limits | Admit 1 to 4,095 pending envelopes. [Surge limits](environment-fees.md) control what fits at a close. |
| `history` | 1,024 ledgers | Keep a positive window including the latest closed ledger. |
| `passphrase`, `seed` | Quickstart standalone domain, 32 zero bytes | Keep a nonempty test domain. The seed contributes to host randomness. It does not generate signer keys. |

`with_config` returns an error for invalid input. Set these options before constructing an environment. For a change during a test, use `set_mode`, `set_base_fee`, `set_fees` or `configure` where appropriate. Mutating the copy returned by `config()` has no effect on the running ledger.

## Import a complete response offline

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-settings
```

```rust
use stellar_colibri_testkit::env::{NetworkPreset, StellarEnv, xdr::ConfigSettingId};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let capture = StellarEnv::for_network(NetworkPreset::Mainnet);
    let local = StellarEnv::for_network(NetworkPreset::Quickstart);
    let data = capture.rpc("getLedgerEntries", StellarEnv::settings_request())?;
    local.load_settings(&data)?;
    let id = ConfigSettingId::StateArchival;
    assert_eq!(local.setting(id), capture.setting(id));
    assert_eq!(local.header().max_tx_set_size, 100);
    assert_eq!(local.config().preset, Some(NetworkPreset::Quickstart));
    Ok(())
}
```

The original preset still describes how the ledger started. Read `setting` and `fees` to inspect the active values after an import. An empty, partial or mismatched set is rejected as a unit.

## Capture the current rent window

The sampled size of live state can change between closes. This changes storage prices even when the instructions and bytes are identical. Capture the settings from the same ledger window as the transaction, then save a snapshot for subsequent offline runs.

```no_run
use stellar_colibri::{Client, NetworkConfig};
use stellar_colibri_testkit::env::{NetworkPreset, StellarEnv};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rpc = Client::new(NetworkConfig::testnet())?;
    let local = StellarEnv::for_network(NetworkPreset::Testnet);
    let settings = rpc.rpc()
        .request("getLedgerEntries", StellarEnv::settings_request()).await?;
    local.load_settings(&settings)?;
    local.snapshot().save("testnet-settings.json")?;
    Ok(())
}
```

This optional call reads public configuration. `load_settings` expects the result object with base64 XDR for every stored setting. It verifies completeness and key identity, validates the new prices and limits, checks pending bids and commits the update atomically. It replaces Soroban overrides while preserving accounts, the clock, the signing domain, the classic header limits and the base fee. Reapply custom rates after importing. If an import fails, inspect the protocol version, active queue and response format before retrying.

Use a fresh path for every capture. For an ordinary offline test, load the [saved fixture](environment-snapshots.md) instead of contacting the endpoint again. Review a change in governance settings before accepting a new baseline.

## Reference and examples

[Preset source](../../examples/environment/presets.rs) · [Settings import](../../examples/environment/settings.rs) · [Connecting to an actual network](networks.md)

[Set prices and reproduce a surge](environment-fees.md) · [Compare a replay with Stellar Core](environment-parity.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
