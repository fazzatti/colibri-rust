# Read current state and expiration ledgers

Start with `client.ledger_entries()`. A typed key selects the response type. Decide whether absence is an expected state before choosing the read method.

```no_run
use stellar_colibri::{AccountId, Client, Result, ledger::keys};

async fn observed(client: &Client, account: &AccountId) -> Result<Option<u32>> {
    let found = client.ledger_entries().get(keys::account(account)).await?;
    Ok(found.map(|entry| entry.observation.observed_at_ledger))
}
```

`Ok(None)` means this read found no entry. A transport or decoding problem propagates through `?`. Use `require` or `account` when absence should fail the operation.

## Read a contract instance

```no_run
use stellar_colibri::{Client, ContractId, Result};

async fn lifetime(client: &Client, id: &ContractId) -> Result<Option<u32>> {
    let instance = client.ledger_entries().contract_instance(id).await?;
    Ok(instance.observation.live_until_ledger_seq)
}
```

An `Entry<T>` carries the key, decoded value and observation. `observed_at_ledger` identifies the read. `last_modified_ledger_seq` dates the last write when supplied. `live_until_ledger_seq` is expressed in ledgers. An omitted expiry gives no deadline to display. For other contract storage use `contract_data` with the exact key and durability.

## Read several keys

Use `get_many` for a heterogeneous batch, or `query_many` when you also need the response’s latest ledger. Duplicate keys are transmitted once and expanded back to their original slots. Preserve the optional positions when joining results to a request. Empty input returns an empty response with latest ledger zero. Query RPC directly for the current tip.

## Keep observation time separate from modification time

This [in-memory test](environment.md#add-a-test-dependency) creates a fixture, closes several empty ledgers and queries a batch with a repeated key. It uses an absent account to check the difference between missing state and a failed request.

```rust
use stellar_colibri::{LocalSigner, ledger::keys, xdr::LedgerKey};
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let owner = LocalSigner::from_seed([1; 32]).public_key();
    let absent = LocalSigner::from_seed([2; 32]).public_key();
    env.create_account(&owner, 50_000_000)?;
    env.advance_ledgers(3)?;

    let reader = env.client().ledger_entries();
    let account = reader.account(&owner).await?;
    assert_eq!(account.value.balance, 50_000_000);
    assert_eq!(account.observation.last_modified_ledger_seq, Some(1));
    assert_eq!(account.observation.observed_at_ledger, 4);
    assert_eq!(account.observation.live_until_ledger_seq, None);
    let known = LedgerKey::Account(keys::account(&owner));
    let missing = LedgerKey::Account(keys::account(&absent));
    let batch = reader.query_many(&[known.clone(), missing, known]).await?;
    assert_eq!(batch.latest_ledger, 4);
    assert_eq!(batch.entries.len(), 3);
    assert_eq!(batch.entries[0], batch.entries[2]);
    assert!(batch.entries[1].is_none());
    Ok(())
}
```

The account was observed at 4 and last changed at 1. Treat its balance as a reading at 4. For related entries, use the batch's observation height to keep your comparison consistent. An empty `query_many` returns no positions and a local sentinel height of zero.

## Plan a renewal

Take an entry observed at ledger 100 with `live_until_ledger_seq = Some(102)`. It can still be read at 102. There are two more live closes after the observation, including 102. A maintenance transaction that only reaches 103 is too late for an ordinary extension. Budget time for simulation, signing, queueing and inclusion.

If the entry is absent, check the full key and durability before concluding that it expired. A missing temporary value may require application logic to recreate it. A persistent value can be eligible for [a restore operation](environment-archive.md). A transport error calls for a read retry with the same key.

## Reference and examples

[`stellar_colibri::ledger`](../reference/runtime/ledger.md) · [`stellar_colibri::ledger::keys`](../reference/runtime/ledger-keys.md)

[Manage an issued Stellar asset](../../examples/stellar-asset/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
