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

## Reference and examples

[`stellar_colibri::ledger`](../reference/runtime/ledger.md) · [`stellar_colibri::ledger::keys`](../reference/runtime/ledger-keys.md)

[Manage an issued Stellar asset](../../examples/stellar-asset/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
