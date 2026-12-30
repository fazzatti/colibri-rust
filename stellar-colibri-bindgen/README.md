# Stellar Colibri bindings

Generate a typed off-chain Rust client from a Soroban contract. Input can be a local Wasm, an immutable contract specification, a deployed contract ID or a Wasm hash. The generated client uses `stellar-colibri` for calls and XDR conversion. Consumer builds need no generator or server access.

## Generate files

Use Rust 1.93 or newer. Install the generator and point it at a contract Wasm that contains a Soroban specification. This example names the client `Counter` and writes a Rust module tree to `src/counter`.

```sh
cargo install stellar-colibri-bindgen --version 1.1.0 --locked --bin colibri-bindgen
colibri-bindgen --wasm counter.wasm --client-name Counter --out src/counter --non-interactive
```

For a complete example with a bundled Wasm, follow the [counter walkthrough](https://github.com/fazzatti/colibri-rust/tree/main/examples/contract-bindings).

Select `--output package --package-name counter-client` to scaffold a Cargo package. Use `--contract-id` or `--wasm-hash` with `--network testnet` for a network source. Supply an explicit passphrase and RPC URL for a custom network. `--include-provenance` records the observed source. Review the snapshot if the contract can upgrade.

## Preview before writing

To generate a client from Rust code, add these dependencies to the generator’s `Cargo.toml`. The generated client only needs `stellar-colibri`.

```toml
[dependencies]
stellar-colibri = "1.1.0"
stellar-colibri-bindgen = "1.1.0"
```

The async helper below loads the specification and prints the planned files before writing them. To preview without writing, return `Ok(())` before `write_bindings`.

```no_run
use std::path::Path;
use stellar_colibri::Result;
use stellar_colibri_bindgen::{
    BindingSource, GenerateBindingsOptions, WriteBindingsOptions, generate_bindings,
    load_binding_source, write_bindings,
};

async fn generate(wasm: &Path, out: &Path) -> Result<()> {
    let loaded = load_binding_source(BindingSource::file(wasm)?).await?;
    let options = GenerateBindingsOptions {
        client_name: "Counter".into(),
        provenance: Some(loaded.provenance),
        ..Default::default()
    };
    let plan = generate_bindings(&loaded.spec, &options)?;
    for name in plan.files.keys() {
        println!("Generating {name}");
    }
    write_bindings(&plan, &WriteBindingsOptions::new(out))?;
    Ok(())
}
```

Generated files have a marker and require `--force` for replacement. Editable scaffold files, including application-specific customizations, survive regeneration. Writes are atomic per file. Keep generated and handwritten changes separate when reviewing diffs.

### Check a package plan offline

For a first test, generate a package in memory with no contract declarations. This isolates the output layout and naming policy. It runs without Wasm, a filesystem write or a network connection.

```rust
use stellar_colibri::Result;
use stellar_colibri_bindgen::{GenerateBindingsOptions, Output, Spec, generate_bindings};

fn main() -> Result<()> {
    let spec = Spec::new(Vec::new());
    let options = GenerateBindingsOptions {
        client_name: "Counter".into(),
        output: Output::Package,
        package_name: Some("counter-client".into()),
        ..Default::default()
    };
    let plan = generate_bindings(&spec, &options)?;
    assert!(plan.scaffold.contains_key("Cargo.toml"));
    assert!(!plan.files.is_empty());
    assert_eq!(plan, generate_bindings(&spec, &options)?);

    let invalid = GenerateBindingsOptions { package_name: None, ..options };
    assert!(generate_bindings(&spec, &invalid).is_err());
    Ok(())
}
```

To generate real methods and events, replace the empty spec with `Spec::from_wasm(&bytes)?`. [Review the plan for the bundled counter](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/bindings.md) and inspect `method_bindings` for changes to Rust names. A package named `counter-client` is imported as `counter_client`.

| Output | What to check when regenerating |
| --- | --- |
| `files` | Generated code. Review ABI changes and ensure the existing files have the generator marker before replacing them. |
| `scaffold` | Editable files. When the generator changes, compare a fresh scaffold against the version already in your project. |
| `warnings` | Resolve unexpected names or omitted conveniences before updating call sites. |

## Use the client

The [runnable consumers](https://github.com/fazzatti/colibri-rust/tree/main/examples/contract-bindings) show typed records, custom errors, simulated reads, signed invocations and declared events. Method values retain their original ABI names and expose raw operations for callers composing their own transactions. Read and submit are explicit choices, including for methods that can change state.

With the [typed client on a local ledger](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/generated.md#exercise-generated-bindings-on-a-fresh-ledger), `increment(3).read()` predicts 3 while the stored count remains 0. Only `increment(3).invoke(tx)` submits the change. [Decode the resulting event](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/generated.md#decode-a-generated-event) by matching its emitting contract and transaction hash. If a confirmed call fails to decode after an upgrade, save its raw response and check the ABI before submitting anything else.

## API reference

Open [the bindings reference](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/bindings/README.md). Select a type for its fields, variants and methods.

- [Generate a module or a Cargo package](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/bindings.md)
- [Call generated methods and handle ABI changes](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/generated.md)
