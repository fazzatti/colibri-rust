# Read, simulate and invoke a contract

Use an address-bound `Contract` for a deployment on the client’s network. Creating a handle performs no fetch. Choose an input representation and decide whether the caller is allowed to commit a change.

| Input | Preview by simulation | Sign and submit |
| --- | --- | --- |
| Ordered `Vec<ScVal>`, original value | `read_raw` | `invoke_raw` returns `Submission` |
| Ordered `Vec<ScVal>`, Rust result | `read_as::<T>` | `invoke_as::<T>` returns `Invocation<T>` |
| Named JSON, loaded spec | `read` returns JSON | `invoke` returns `Submission`. Decode with `decode_invocation_result` |
| Generated parameters | `method(...).read()` | `method(...).invoke(config)` |

## Preview a counter increment

This assumes `increment` accepts one `u32` and returns the updated count. Even a state-changing method can be simulated. The ledger stays unchanged.

```no_run
use stellar_colibri::{Client, ContractId, Result, ScVal};

async fn preview(client: &Client, id: ContractId) -> Result<u32> {
    client.contract(id).read_as("increment", vec![ScVal::U32(3)]).await
}
```

For an ABI declaring the parameter `by`, use named JSON. Load the deployed specification before encoding. If the name or type changes, inspect the new interface.

```no_run
use serde_json::{Value, json};
use stellar_colibri::{Client, ContractId, Result};

async fn named(client: &Client, id: ContractId) -> Result<Value> {
    let mut counter = client.contract(id);
    counter.load_spec_from_network().await?;
    counter.read("increment", &json!({"by": 3})).await
}
```

## Commit the change

```no_run
use stellar_colibri::{Client, ContractId, Result, ScVal, TransactionConfig};

async fn increment(client: &Client, id: ContractId, config: TransactionConfig) -> Result<()> {
    let result = client.contract(id)
        .invoke_as::<u32>("increment", vec![ScVal::U32(3)], config).await?;
    println!("{} returned {:?}", result.submission.hash, result.value);
    Ok(())
}
```

`Invocation<T>` pairs an optional decoded value with a confirmed submission. `None` and `Some(0)` differ. If decoding fails, `InvocationDecodeError` retains the method, submission and cause. Recover the receipt before retrying any work. Use `invoke_raw` when you want to store the confirmation before attempting custom decoding.

Use [authorization inspection](signing.md) for calls that require additional signing and [generated bindings](generated.md) when the ABI is known at build time.

## Reference and examples

[`stellar_colibri::contract`](../reference/runtime/contract.md)

[Deploy and invoke a counter](../../examples/contract/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
