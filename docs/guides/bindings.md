# Generate a module or a Cargo package

Use `stellar-colibri-bindgen` to turn a Soroban spec into typed Rust source. The generator belongs in your development workflow. Consumer code uses the runtime and the generated files.

## Generate from your own Wasm

Install the generator once, then run it from your application directory with a Wasm file that contains a Soroban spec.

```sh
cargo install stellar-colibri-bindgen --version 1.1.0 --locked --bin colibri-bindgen
colibri-bindgen --wasm counter.wasm --client-name Counter --out src/counter --non-interactive
```

Add `mod counter;` to your crate root and import `counter::Counter`. The generated module uses `stellar-colibri = "1.1.0"`. To call the generator itself from a Rust program, also add `stellar-colibri-bindgen = "1.1.0"` to that program’s dependencies.

## Generate the bundled counter

Run from the repository root. This reads the supplied Wasm offline and writes a new Cargo package. Use an empty output directory for the first run.

```sh
cargo run --locked -p stellar-colibri-bindgen --bin colibri-bindgen -- \
  --wasm examples/contract-bindings/contract/counter.wasm \
  --client-name Counter --output package --package-name example-counter \
  --out .local/guide-counter --non-interactive
```

For a module tree, omit `--output package` and `--package-name` and choose another directory. Use `--contract-id` for the code observed at an address or `--wasm-hash` for a specific executable. Network sources require the correct network or explicit custom endpoint and passphrase. Use `--include-provenance` to record the source you observed.

See [all bindings flags](../reference/bindings/cli.md#command-line) for custom networks, output defaults and interactive mode.

## Preview the write plan

```no_run
use std::path::Path;
use stellar_colibri::Result;
use stellar_colibri_bindgen::{BindingSource, GenerateBindingsOptions, generate_bindings,
                               load_binding_source};

async fn preview(file: &Path) -> Result<()> {
    let loaded = load_binding_source(BindingSource::file(file)?).await?;
    let options = GenerateBindingsOptions {
        client_name: "Counter".into(),
        provenance: Some(loaded.provenance),
        ..Default::default()
    };
    let plan = generate_bindings(&loaded.spec, &options)?;
    for name in plan.files.keys() {
        println!("Generated {name}");
    }
    for name in plan.scaffold.keys() {
        println!("Create once {name}");
    }
    Ok(())
}
```

`GenerateBindingsOptions::default()` selects `ContractClient`, `Output::Files`, no package name, the Colibri re-export and no provenance. `Output::Package` adds Cargo scaffolding. Validate names before generation. Review warnings for resolved Rust name collisions and `method_bindings` for the ABI mapping.

`write_bindings` with `WriteBindingsOptions::new(out)` performs the write. Replacement requires an explicitly forced write and a generated-file marker. Editable scaffolding survives regeneration. Writes are atomic per file, so review the entire diff after an interrupted run. Continue with [the generated client](generated.md).

## Review an actual package without writing it

Use an in-memory plan for code review or a CI check. The example reads the repository's [binding fixture](../../examples/contract-bindings/contract/counter.wasm), checks its Rust names and verifies that the Cargo manifest belongs to the editable scaffold.

```rust
use stellar_colibri_bindgen::{
    GenerateBindingsOptions, Output, Spec, generate_bindings, method_bindings
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let wasm = std::fs::read("examples/contract-bindings/contract/counter.wasm")?;
    let spec = Spec::from_wasm(&wasm)?;
    let options = GenerateBindingsOptions {
        client_name: "Counter".into(),
        output: Output::Package,
        package_name: Some("example-counter".into()),
        ..Default::default()
    };
    let plan = generate_bindings(&spec, &options)?;
    assert!(plan.scaffold.contains_key("Cargo.toml"));
    assert!(!plan.files.is_empty());
    assert_eq!(plan, generate_bindings(&spec, &options)?);
    let methods = method_bindings(&spec)?;
    let increment = methods.iter().find(|m| m.name == "increment")
        .ok_or("No increment method in this ABI")?;
    assert_eq!(increment.method, "increment");
    assert!(!methods.iter().any(|m| m.name == "__constructor"));
    Ok(())
}
```

The input Wasm determines the ABI. `client_name` determines the Rust client type. A package called `example-counter` is imported as `example_counter`. The generated Rust name can change when an ABI symbol conflicts with another identifier. Use `method_bindings` and inspect `collision` before updating consumers. Constructor parameters belong to deployment.

## Regenerate without losing local edits

| Situation | What to review |
| --- | --- |
| First generation | Start in an empty directory. Review names, runtime version and the manifest before introducing a path dependency. |
| Same ABI, changed generator | Generate into a fresh directory and compare the plan. Separate generator changes from any contract change. |
| New deployed Wasm | Keep the observed hash, compare signatures and custom types, then compile and run the [consumer tests](generated.md). |
| Existing unmarked file | Preserve it. Move handwritten code into the editable scaffold or choose another output directory. |
| Interrupted write | Inspect all files. A successful write of an individual file does not mean the package was completely refreshed. |

A recorded source observation helps identify the input that generated an interface. To answer whether published source builds the observed Wasm, use [build verification](verification.md).

## Reference and examples

[`stellar_colibri_bindgen`](../reference/bindings/README.md) · [`stellar_colibri_bindgen::cli`](../reference/bindings/cli.md)

[Generate a typed counter client](../../examples/contract-bindings/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
