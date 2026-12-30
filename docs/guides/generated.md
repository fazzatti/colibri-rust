# Call generated methods and handle ABI changes

Add the `example-counter` package from [the generation guide](bindings.md) and the runtime to your application. The generated package lives on disk. Set its path relative to your `Cargo.toml`. Here the application and the `colibri-rust` repository share a parent directory.

```toml
[dependencies]
example-counter = { path = "../colibri-rust/.local/guide-counter" }
stellar-colibri = "1.1.0"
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

Start with the [generated package](bindings.md#generate-the-bundled-counter) and the [in-memory ledger](environment.md#add-a-test-dependency). Run this test from the repository root or change the Wasm path to the copy used to generate the package. The filter asks for increments from this instance, then the transaction hash selects the exact write.

```rust
use example_counter::{Counter, events::CountChanged};
use stellar_colibri::{Event, Result};

fn change(counter: &Counter, event: &Event) -> Result<(u32, u32)> {
    let changed = CountChanged::from_event(counter, event)?;
    Ok((changed.old_count, changed.new_count))
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    use example_counter::events::CountChangedTopics;
    use stellar_colibri::{DeployOptions, LocalSigner, Symbol, TransactionConfig};
    use stellar_colibri_testkit::env::StellarEnv;

    let env = StellarEnv::new();
    let signer = LocalSigner::from_seed([1; 32]);
    env.fund(&signer.public_key())?;
    let tx = || TransactionConfig::signed_by(&signer).timeout(90);
    let wasm = std::fs::read("examples/contract-bindings/contract/counter.wasm")?;
    let mut counter = Counter::from_wasm(env.client(), &wasm)?;
    counter.upload_wasm(tx()).await?;
    counter.deploy(tx(), DeployOptions::default().salt([7; 32])).await?;
    let topics = CountChangedTopics { action: Some(Symbol::new("increment")?) };
    let filter = topics.filter(&counter)?.to_raw_event_filter()?;
    let receipt = counter.increment(5).invoke(tx()).await?.submission;
    let page = env.rpc("getEvents", serde_json::json!({
        "startLedger": receipt.ledger, "filters": [filter]
    }))?;
    let events = page["events"].as_array().ok_or("Missing events")?;
    let row = events.iter().find(|event| event["txHash"] == receipt.hash)
        .ok_or("Change event missing")?;
    let event = Event::from_json(row.clone())?;
    assert_eq!(change(&counter, &event)?, (0, 5));
    Ok(())
}
```

For events associated with a write, filter on the confirmation’s ledger and transaction hash. Event indexing may lag inclusion. Retry the event query and keep the confirmed invocation for correlation.

## Share one runtime when building from source

The generated package requests `stellar-colibri` by version. If you are testing the SDK from source, keep the versioned dependency above and add this override at the **consumer workspace root**. This makes the application and generated client use the same SDK types.

```toml
[patch.crates-io]
stellar-colibri = { path = "../colibri-rust/stellar-colibri" }
```

## Exercise generated bindings on a fresh ledger

Use the [generated counter package](bindings.md#generate-the-bundled-counter), the [testkit setup](environment.md#add-a-test-dependency) and the Wasm used to generate those bindings. The guide's tests generate this client in a temporary directory before compiling the call, so the methods have to match the actual ABI. In another project, point the file read at your local copy of that Wasm.

```rust
use example_counter::Counter;
use stellar_colibri::{DeployOptions, LocalSigner, TransactionConfig, values::AbiResult};
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let signer = LocalSigner::from_seed([6; 32]);
    env.fund(&signer.public_key())?;
    let tx = || TransactionConfig::signed_by(&signer).timeout(90);
    let wasm = std::fs::read("examples/contract-bindings/contract/counter.wasm")?;
    let mut counter = Counter::from_wasm(env.client(), &wasm)?;
    counter.upload_wasm(tx()).await?;
    counter.deploy(tx(), DeployOptions::default().salt([9; 32])).await?;

    assert_eq!(counter.get_count().read().await?, 0);
    assert_eq!(counter.increment(3).read().await?, AbiResult::Ok(3));
    assert_eq!(counter.get_count().read().await?, 0);
    let paid = counter.increment(3).invoke(tx()).await?;
    assert_eq!(paid.value, Some(AbiResult::Ok(3)));
    let id = counter.id()?.clone();
    let reopened = Counter::from_id(env.client(), id)?;
    assert_eq!(reopened.get_count().read().await?, 3);
    Ok(())
}
```

The raw counter from the [generic contract guide](contracts.md) has a different interface. For this package the getter is `get_count` and `increment` returns a guest result. Deploying unrelated Wasm under a typed client can compile and still fail at simulation or decoding.

## Keep ABI failures separate from rejected calls

The [error example](../../examples/contract-bindings/errors.rs) calls `increment(0)`. Zero fits the generated Rust argument type, but the guest rejects it. The example scopes its error map to the target contract and checks the returned error code before interpreting the message. An error from a different contract or a different SDK stage must still propagate.

For a confirmed invocation with an unexpected return layout, retain the hash, raw metadata and exact Wasm version. Regenerate against that version and retry decoding the saved data. Resubmission can execute an already successful increment a second time.

## Reference and examples

[`BoundMethod`](../reference/runtime/contract.md#struct-boundmethod) · [`AbiResult`](../reference/runtime/values.md#enum-abiresult) · [`MethodBinding`](../reference/bindings/README.md#struct-methodbinding)

[Generate a typed counter client](../../examples/contract-bindings/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
