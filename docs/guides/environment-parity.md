# Compare a replay with Stellar Core

Use a local assertion for a client regression. Use a recorded Core result when the exact XDR, resource consumption or fee matters. A fresh network preset can reproduce a pricing policy, but it cannot supply the accounts, contract state and transaction order that produced a public result.

## Make a comparable run

Start with an identical snapshot, fix the inputs and vary only the property under test. In this small experiment both cases have the same ledger height and close time. Only the second case uses the higher rates.

```rust
use stellar_colibri_testkit::env::{EnvConfig, NetworkPreset, StellarEnv};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::with_config(EnvConfig {
        preset: Some(NetworkPreset::Testnet),
        timestamp: 1_700_000_000,
        seed: [9; 32],
        ..Default::default()
    })?;
    let checkpoint = env.snapshot();
    let control = checkpoint.restore();
    let experiment = checkpoint.restore();
    let mut rates = experiment.fees();
    rates.instructions *= 2;
    experiment.set_fees(&rates)?;
    control.advance_ledgers(4)?;
    experiment.advance_ledgers(4)?;
    assert_eq!(control.header().ledger_seq, experiment.header().ledger_seq);
    assert_eq!(control.header().scp_value.close_time, experiment.header().scp_value.close_time);
    assert_eq!(experiment.fees().instructions, control.fees().instructions * 2);
    Ok(())
}
```

For a complete measured pair, run [the counter comparison](../../examples/environment/counter.rs). For a public replay, gather the starting state from **before** application. Enter the original passphrase only for a deliberate isolated replay with public data. Never introduce a production signing key.

| Comparison | Match these inputs | Inspect these outputs |
| --- | --- | --- |
| Admission | Signature domain, source sequence, fee, validity bounds, signer thresholds and outstanding queue | Acknowledgement, hash and XDR rejection |
| Preflight | Protocol version, Wasm, arguments, authorization, entry values, TTLs and cost tables | Return value, transaction data, authorization, footprint, minimum fee |
| Execution | Final envelope, ledger sequence and time, seed, transaction order and other changes touching the same accounts | Result, operation metadata, events, deterministic counters and final entries |
| Cost | Prices, clearing bid, rent samples, state lifetimes and other transactions sharing a fee payer | Initial debit, refund, final charge and component breakdown |

## Run the repository comparisons

| Command from the repository root | What it checks |
| --- | --- |
| `make test-environment` | Existing SDK Quickstart cases through the simulator's loopback RPC |
| `make test-quickstart` | The same client suite against the pinned Docker ledger |
| `make test-env-networks` | Public network configuration, unsigned simulations and local replays of confirmed transactions |
| `make test-env-replay` | The public checks with a required confirmed Stellar Asset Contract replay on each network |

The in-memory suite runs without Docker. The Quickstart comparison requires the repository's pinned image and Docker. The network comparisons require read access to both RPC providers. They submit no transactions to public networks. See the [verification prerequisites](../../verification/README.md#test-the-in-memory-environment) before running those optional checks.

The [comparison program](../../stellar-colibri-testkit/examples/compare-networks.rs) checks governance settings and refreshes the state-size sample and eviction cursor. It compares resource XDR, minimum fees, authorization and return values for a counter upload, native asset reads and a TTL extension. It also replays confirmed classic transactions from ledger metadata.

The [host replay](../../stellar-colibri-testkit/examples/compare-networks/host.rs) selects successful built-in asset calls with reconstructible inputs in the current rent window. It submits the relevant calls sharing a fee payer before closing the local ledger. The initial debits affect the balance seen by the first refund. A group that depends on unavailable starting state or unsupported calls is ineligible. The ordinary run can report a skip if no qualifying group is available. The strict replay fails in that case. Wait for new ledgers before retrying. Investigate a provider error or governance change before accepting new fixture data.

## Interpret differences

An expired entry can change the footprint and rent even when the Wasm and arguments match. A higher estimated resource limit can come from a simulation margin. Compare `receipt.host_metrics()` for actual deterministic usage. Check prices and pending transactions before blaming an instruction count for a fee difference.

The environment models admission, scheduling, ledger closes, classic operations and logical archival locally. Peer consensus, gossip, physical bucket-list scanning and Horizon are outside its scope. Live relay behavior, tie-breaking, ordering of independent metadata, wall-clock timing, ledger hashes and randomness can differ. Use [Quickstart](quickstart.md) for a check against real Core and RPC services.

## Reference and examples

[Protocol 30 replay](../../stellar-colibri-testkit/tests/unit/core_v30.rs) · [Preset checks](../../stellar-colibri-testkit/tests/unit/profiles.rs)

[Choose a preset or import network settings](environment-networks.md) · [Simulate and measure a contract call](environment-contracts.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
