# Expire, extend and restore contract storage

A live contract data or code entry has a separate TTL record. Its `live_until_ledger_seq` is an **inclusive ledger number**. Advancing the clock by a day leaves it live at the same height. Closing past the last live ledger changes which reads can find it.

| State | `entry` and `getLedgerEntries` | `archived_entry` | What can happen next |
| --- | --- | --- | --- |
| Live persistent or temporary data | Value present | Absent | Read it or extend its TTL |
| Expired persistent data or code | Absent | Retained locally | Restore and pay the applicable resource charges |
| Expired temporary data | Absent | Absent | The application must recreate it if needed |

## Cross the boundary

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-archive
```

```rust
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv, xdr::*};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::with_config(EnvConfig { sequence: 40, ..Default::default() })?;
    for durability in [ContractDataDurability::Temporary, ContractDataDurability::Persistent] {
        let value = LedgerEntry {
            last_modified_ledger_seq: 40,
            data: LedgerEntryData::ContractData(ContractDataEntry {
                contract: ScAddress::Contract(ContractId(Hash([7; 32]))),
                key: ScVal::U32(1),
                val: ScVal::I32(42),
                durability,
                ..Default::default()
            }),
            ..Default::default()
        };
        let case = env.fork();
        let key = value.to_key();
        case.put_entry(value.clone(), Some(42))?;
        case.advance_time(86_400)?;
        assert_eq!(case.advance_ledgers(2)?, 42);
        assert_eq!(case.entry(&key), Some(value.clone()));
        case.close_ledger()?;
        assert_eq!(case.entry(&key), None);
        let retained = durability == ContractDataDurability::Persistent;
        assert_eq!(case.archived_entry(&key), retained.then_some(value));
    }
    Ok(())
}
```

`archived_entry` is an inspection hook for the test. Reading it never makes a key live or charges rent. Account balances and trustlines are classic ledger entries and have no contract TTL.

## Replay a contract entry with its TTL

A lifetime extension changes the TTL record independently of the contract value. If you only have the last live sequence, call `put_entry(entry, Some(last_live))`. To compare the exact metadata from a later extension, supply both original ledger entries. Read their `State` changes from a closed ledger or capture them locally before the transaction.

```rust
use stellar_colibri::ledger::keys;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv, xdr::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let local = StellarEnv::with_config(EnvConfig { sequence: 40, ..Default::default() })?;
    let data = LedgerEntry {
        last_modified_ledger_seq: 17,
        data: LedgerEntryData::ContractData(ContractDataEntry {
            contract: ScAddress::Contract(ContractId(Hash([7; 32]))),
            key: ScVal::U32(1),
            val: ScVal::I32(42),
            durability: ContractDataDurability::Persistent,
            ..Default::default()
        }),
        ..Default::default()
    };
    let key = data.to_key();
    let ttl = LedgerEntry {
        last_modified_ledger_seq: 32,
        data: LedgerEntryData::Ttl(TtlEntry {
            key_hash: keys::hash_ledger_key(&key)?,
            live_until_ledger_seq: 60,
        }),
        ..Default::default()
    };
    local.put_entry_with_ttl(data.clone(), ttl.clone())?;
    assert_eq!(local.entry(&ttl.to_key()), Some(ttl));
    local.advance_ledgers(21)?;
    assert_eq!(local.archived_entry(&key), Some(data));
    Ok(())
}
```

Use `putEntryWithTtl(entryXdr, ttlXdr)` in TypeScript. Both inputs are complete base64 `LedgerEntry` values. A mismatched key hash, an invalid entry, a modification after the current ledger or an expired TTL leaves the ledger unchanged. Check the source keys and the replay sequence before retrying. Use `put_archived_entry` for an already expired persistent value.

## Extend a live value

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-extend
```

The [extension](../../examples/environment/extend.rs) starts at ledger 40 with a last live ledger of 42. It places the key in the **read-only** footprint and uses `ExtendFootprintTtl` with `extend_to = 500`. The envelope is included at ledger 41, so the new last live ledger is 541. The program advances to 43 and verifies the original value and its last modification sequence.

The offset is relative to inclusion. A shorter requested lifetime does not reduce the current TTL. Check the active maximum before signing and leave enough time for admission. An extension cannot recover an entry already in the archive.

## Restore an expired persistent value

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-restore
```

The [restoration](../../examples/environment/restore.rs) skips the long wait by inserting a persistent value last modified at 40 and live through 44 into an environment at 45. `put_archived_entry` requires the last modification to be no later than the last live ledger, and that last live ledger must precede the current height. Temporary data and duplicate keys are rejected.

1. Add the archived key to the **read-write** footprint of `RestoreFootprint`. Leave the read-only list empty.
2. [Simulate the operation and decode the resource request](../../examples/environment/support/footprint.rs). Read the returned `error` field before proceeding.
3. Include the resource fee in the transaction fee, install `TransactionExt::V1` with the returned data, then sign the final envelope.
4. Execute and check `is_success()`. Inspect the restored value, absence from the archive, rent charge and new TTL.

The last live ledger after restoration is `receipt.ledger + min_persistent_ttl - 1`. With the captured Testnet settings the example closes at 46 and the value lives through 121,005. Read the policy instead of hard-coding that height in a reusable test.

```rust
use stellar_colibri_testkit::env::{NetworkPreset, StellarEnv, xdr::*};

fn main() {
    let env = StellarEnv::for_network(NetworkPreset::Testnet);
    let Some(ConfigSettingEntry::StateArchival(policy)) =
        env.setting(ConfigSettingId::StateArchival) else { panic!("missing policy") };
    let included = 46;
    assert_eq!(included + policy.min_persistent_ttl - 1, 121_005);
}
```

A prepared host invocation can also request restoration through the archived entry indices in its Soroban transaction data. Preserve that data when assembling the envelope. If invocation fails on an archived key, inspect the footprint and restoration flags, then re-simulate against the state you intend to submit to. Use explicit restoration to test the rent and state transition separately.

Restoring a ledger **snapshot** recreates a test environment. Restoring a **footprint** is a paid operation within that environment. Only the latter changes the lifetime of an archived value.

## Reference and examples

[Expiry](../../examples/environment/archive.rs) · [Extension](../../examples/environment/extend.rs) · [Restoration](../../examples/environment/restore.rs) · [Runtime TTL lookup](ledger.md)

[Advance time, close ledgers and run a timer](environment-time.md) · [Save and replay a checkpoint](environment-snapshots.md) · [Choose a preset or import network settings](environment-networks.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
