# Call generated methods and handle ABI changes

Add the `example-counter` package from [the generation guide](bindings.md) and the runtime to your application. The generated package lives on disk. Set its path relative to your `Cargo.toml`. Here the application and the `colibri-rust` repository share a parent directory.

```toml
[dependencies]
example-counter = { path = "../colibri-rust/.local/guide-counter" }
stellar-colibri = "1.0.0"
```

## Separate a prediction from a write

This helper assumes the address hosts the counter ABI bundled with the repository. The two `increment` calls each prepare a fresh method value. Only the second submits a transaction.

```no_run
use example_counter::Counter;
use stellar_colibri::{Client, ContractId, Result, TransactionConfig, values::AbiResult};

async fn increase(client: Client, id: ContractId, tx: TransactionConfig) -> Result<()> {
    let counter = Counter::from_id(client, id)?;
    let initial = counter.get_count().read().await?;
    let preview = counter.increment(3).read().await?;
    println!("Stored {initial}, simulated {preview:?}");
    let confirmed = counter.increment(3).invoke(tx).await?;
    let hash = &confirmed.submission.hash;
    match confirmed.value {
        Some(AbiResult::Ok(count)) => println!("{hash} returned {count}"),
        Some(AbiResult::Err(err)) => println!("{hash} returned {err:?}"),
        None => println!("{hash} supplied no decoded value"),
    }
    Ok(())
}
```

The outer Rust `Result` covers SDK failures including failed simulation. The generated `AbiResult` represents a guest result when present. A contract can reject an invocation before submission. Handle the outer error before interpreting the guest result. State may change between the preview and inclusion.

## Review an ABI change

1. Regenerate into a fresh location and compare provenance, methods, type definitions, events and error declarations.
2. Check the generated `methods` mapping for sanitized identifiers. The ABI method name stays intact on the wire.
3. Recompile consumers and re-run record round trips and event fixtures. Check variant payload shapes as well as names.
4. Use `Counter::from_wasm` for a new deployment, `from_id` for an existing one and `from_contract` to reuse a configured handle. Inspect the underlying `contract` for raw calls and custom pipelines.

The [counter walkthrough](../../examples/contract-bindings/README.md) includes a consumer manifest, record round trips, rejected increments and typed events.

## Decode a generated event

```rust
use example_counter::{Counter, events::CountChanged};
use stellar_colibri::{Event, Result};

fn change(counter: &Counter, event: &Event) -> Result<(u32, u32)> {
    let changed = CountChanged::from_event(counter, event)?;
    Ok((changed.old_count, changed.new_count))
}
```

For events associated with a write, filter on the confirmation’s ledger and transaction hash. Event indexing may lag inclusion. Retry the event query and keep the confirmed invocation for correlation.

## Share one runtime when building from source

The generated package requests `stellar-colibri` by version. If you are testing the SDK from source, keep the versioned dependency above and add this override at the **consumer workspace root**. This makes the application and generated client use the same SDK types.

```toml
[patch.crates-io]
stellar-colibri = { path = "../colibri-rust/stellar-colibri" }
```

## Reference and examples

[`BoundMethod`](../reference/runtime/contract.md#struct-boundmethod) · [`AbiResult`](../reference/runtime/values.md#enum-abiresult) · [`MethodBinding`](../reference/bindings/README.md#struct-methodbinding)

[Generate a typed counter client](../../examples/contract-bindings/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
