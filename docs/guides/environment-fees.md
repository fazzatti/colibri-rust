# Set prices and reproduce a surge

Start with the network's prices. Change a rate only when the test needs to answer a specific question, such as whether a client will reject an excessive quote or bid high enough to clear a congested ledger.

## Separate inclusion from resources

| Quantity | Unit | Where to look |
| --- | --- | --- |
| Inclusion floor | Stroops per operation | `env.fees().base` or `env.header().base_fee` |
| Inclusion bid | Stroops offered for inclusion | Envelope fee less the declared Soroban resource fee, where applicable |
| Clearing price | Stroops per operation | `receipt.inclusion_rate` |
| Resource estimate | Stroops for the simulated work | `minResourceFee` and decoded `transactionData` |
| Settled payment | Total stroops debited after any refund | `receipt.result.fee_charged` |

A larger fee bid does not itself mean more CPU was used. Read [host counters](environment-contracts.md) and the receipt together. A classic transfer has no Soroban resource component.

## Change just the price under test

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-fees
```

```rust
use stellar_colibri_testkit::env::StellarEnv;

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let baseline = StellarEnv::new();
    let costly = baseline.fork();
    costly.set_base_fee(250);
    let mut rates = costly.fees();
    rates.instructions *= 2;
    costly.set_fees(&rates)?;
    assert_eq!(costly.header().base_fee, 250);
    assert_eq!(baseline.fees().base, 100);

    let mut invalid = rates.clone();
    invalid.base = 500;
    invalid.read_entry = -1;
    assert!(costly.set_fees(&invalid).is_err());
    assert_eq!(costly.fees(), rates);
    Ok(())
}
```

`set_fees` replaces a complete schedule in a validated update. Start with `fees()` to preserve unrelated rates. `instructions` is priced per 10,000 CPU instructions. Entry prices count disk reads and ledger writes. The byte rates for reads, writes, historical data, events and bandwidth use KiB. Storage rent depends on the active policy and state-size samples. Use `configure` for a specific XDR setting or [import the full set](environment-networks.md) first. Re-simulate and re-sign after changing inputs that affect the transaction.

## Change the archival policy separately

```rust
use stellar_colibri_testkit::env::{StellarEnv, xdr::{ConfigSettingEntry, ConfigSettingId}};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::new();
    let id = ConfigSettingId::StateArchival;
    let Some(ConfigSettingEntry::StateArchival(mut policy)) = env.setting(id) else {
        panic!("missing state archival setting")
    };
    policy.min_persistent_ttl = 500;
    env.configure(ConfigSettingEntry::StateArchival(policy.clone()))?;
    assert_eq!(env.setting(id), Some(ConfigSettingEntry::StateArchival(policy)));
    Ok(())
}
```

The minimum affects the lifetime requested on new or restored state. To change the last live ledger of an existing entry, use [a TTL extension](environment-archive.md). A zero lifetime or a minimum above the maximum causes an error.

## Reproduce surge pricing

Use manual mode to let bids compete in a single close. `capacity` controls admission to the pending queue. Set it high enough to admit the traffic you want to compare. The per-ledger limits are independent.

```rust
use stellar_colibri_testkit::env::{CloseMode, EnvConfig, NetworkPreset, StellarEnv, SurgeLimits};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::with_config(EnvConfig {
        preset: Some(NetworkPreset::Mainnet),
        mode: CloseMode::Manual,
        surge: SurgeLimits {
            classic_operations: Some(2),
            soroban_transactions: Some(3),
            ..Default::default()
        },
        ..Default::default()
    })?;
    assert_eq!(env.fees().base, 100);
    Ok(())
}
```

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-surge
```

[Run the fee auction](../../examples/environment/surge.rs) with single-operation bids of 200, 900 and 500 stroops. The ledger holds two operations. Both winning payments pay 500. The deferred payment keeps its balance and sequence until it clears for 100 in the next ledger.

- The classic phase ranks inclusion bids per operation. A fee bump adds an operation. `dex_operations` optionally limits exchange traffic. Smaller transactions can fill a remaining gap.
- Soroban bids exclude the declared resource fee. The scheduler checks transaction count, bandwidth, disk reads, writes and CPU. Overlapping writes or reads of a written key must respect dependency limits. A fee bump counts the signed inner envelope's bytes for resource pricing.
- The clearing price stays at the floor when everything fits. Under contention, inspect `Receipt::inclusion_rate` and `getFeeStats`. The final fee includes nonrefundable costs and actual rent or event costs. Unused refundable fees return to the payer.
- Identical bids keep their submission order for repeatable tests. Use the transaction hash for reconciliation because placement and execution order can differ across phases. A replacement fee bump must bid at least ten times the queued inclusion rate per operation.

Inspect fee statistics with `env.rpc("getFeeStats", serde_json::json!({}))?`. The local classic distribution samples up to 10 retained ledgers, and the Soroban distribution up to 50. Both are historical observations. For a reproducible assertion use the specific winning receipt. If every bid clears at the floor, check whether automatic mode closed after each submit or whether queue capacity prevented bids from entering.

## Reference and examples

[Price changes](../../examples/environment/fees.rs) · [Fee auction](../../examples/environment/surge.rs) · [Client fee policies](fees.md)

[Admit, queue and confirm a transaction](environment-submission.md) · [Simulate and measure a contract call](environment-contracts.md) · [Choose a preset or import network settings](environment-networks.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
