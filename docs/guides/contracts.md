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

## Check a call against a real specification offline

Before sending an invocation, verify the exact method name, argument keys and numeric widths against the deployed ABI. The [counter fixture](../../examples/contract/contract/counter.wasm) lets you test the conversion without a network. Run this example from the repository root or adjust the path to your own Wasm.

```rust
use serde_json::json;
use stellar_colibri::{ScVal, spec::Spec};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let wasm = std::fs::read("examples/contract/contract/counter.wasm")?;
    let spec = Spec::from_wasm(&wasm)?;
    let args = spec.encode_arguments("increment", &json!({"by": 3}))?;
    assert_eq!(args, [ScVal::U32(3)]);
    spec.validate_arguments("increment", &args)?;
    assert!(spec.validate_arguments("increment", &[ScVal::I32(3)]).is_err());
    assert!(spec.encode_arguments("increment", &json!({"amount": 3})).is_err());
    assert_eq!(spec.decode_result("increment", &ScVal::U32(3))?, json!(3));
    Ok(())
}
```

A successful conversion only means the interface accepts those values. A simulated call can still fail because the instance is absent, data expired, an authorization is missing or guest code rejected the request.

## Follow the call through inclusion

Run the [local counter](environment-contracts.md#deploy-preview-a-write-and-commit-it) from the checkout. It supplies the instance and funded signer required by the preceding functions.

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-counter
```

| Observation | What to check next |
| --- | --- |
| Preview returns 3 and a subsequent read returns 0 | Expected for a simulated increment. Use an invocation to persist it. |
| Invocation has a hash and a successful result | Decode the declared value, read state again and correlate emitted events. |
| The transaction succeeded but decoding failed | Keep the receipt and raw return data. Check the exact deployed interface before decoding again. |
| Simulation succeeded but execution failed | Compare account sequence, authorization lifetime, changed entries, prices and budget at inclusion. |

For an existing instance, record the network, contract ID and the Wasm hash used for decoding. A class of failures after upgrades comes from reading the correct instance with yesterday's interface. Refresh the loaded specification or regenerate the [typed client](generated.md) before retrying interpretation.

## Reference and examples

[`stellar_colibri::contract`](../reference/runtime/contract.md)

[Deploy and invoke a counter](../../examples/contract/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
