# Create accounts and inspect ledger entries

Use fixture writes to prepare an initial state, then exercise the behavior you care about through a transaction. Calling `create_account` in setup skips authorization, fees, transaction history and events. Test account creation itself with a signed `CreateAccount` operation.

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-accounts
```

## Fund an absent account

The local Friendbot balance defaults to 100,000,000,000 stroops (10,000 XLM). Set `funding` before construction to test a smaller balance. A new, empty account needs twice the header's base reserve. With the default reserve this means 1 XLM.

```rust
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::with_config(EnvConfig {
        funding: 25_000_000,
        ..Default::default()
    })?;
    let id = LocalSigner::from_seed([4; 32]).public_key();
    assert_eq!(env.balance(&id), None);
    let first = env.fund(&id)?;
    assert_eq!(first.balance, 25_000_000);
    assert_eq!(env.fund(&id)?, first);
    assert_eq!(env.header().ledger_seq, 1);
    Ok(())
}
```

`fund` returns the current `AccountEntry` for an existing account. Repeating it never tops up a depleted balance. Use `env.client().fund(&id).await?` when the application needs to exercise Friendbot through its usual transport.

## Pin the starting balance and sequence

```rust
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv, xdr::*};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::with_config(EnvConfig { sequence: 40, ..Default::default() })?;
    let id = LocalSigner::from_seed([5; 32]).public_key();
    let minimum = 2 * i64::from(env.header().base_reserve);
    assert!(env.create_account(&id, minimum - 1).is_err());
    let account = env.create_account(&id, minimum)?;
    assert_eq!(account.seq_num.0, 40_i64 << 32);
    assert!(env.create_account(&id, minimum).is_err());

    let key = LedgerKey::Account(LedgerKeyAccount { account_id: id });
    let entry = env.entry(&key).expect("fixture exists");
    assert_eq!(entry.last_modified_ledger_seq, 40);
    assert_eq!(entry.data, LedgerEntryData::Account(account));
    Ok(())
}
```

The first ordinary transaction uses the current sequence plus 1. Re-read it after inclusion, including a failed application. An empty account with exactly its minimum has no spare XLM for a payment. Allow for fees, selling liabilities and the reserves for trustlines, offers or data. A sponsor can change which account carries those reserves.

## Replay a captured entry

```rust
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{StellarEnv, xdr::*};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let fixture = StellarEnv::new();
    let id = LocalSigner::from_seed([6; 32]).public_key();
    fixture.create_account(&id, 80_000_000)?;
    let key = LedgerKey::Account(LedgerKeyAccount { account_id: id.clone() });
    let entry = fixture.entry(&key).expect("account fixture");

    let replay = StellarEnv::new();
    replay.put_entry(entry.clone(), None)?;
    assert_eq!(replay.entry(&key), Some(entry));
    assert_eq!(replay.balance(&id), Some(80_000_000));
    Ok(())
}
```

A fixture needs the complete `LedgerEntry`, including its extension and last modification sequence. RPC separates those fields from `LedgerEntryData`. Reject a capture from a later ledger or move the replay height to the correct point. For trustlines and offers supply the related accounts, liabilities and sponsorship records as needed. Direct insertion does not reconstruct a transaction that produced the entry.

Use `None` for classic data and an explicit last live ledger for contract storage. For an exact TTL record use [paired entry replay](environment-archive.md#replay-a-contract-entry-with-its-ttl).

## Reference and examples

[Account source](../../examples/environment/accounts.rs) · [Account IDs and muxed destinations](accounts.md) · [Read live entries](ledger.md)

[Test classic operations and rollback](environment-classic.md) · [Expire, extend and restore contract storage](environment-archive.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
