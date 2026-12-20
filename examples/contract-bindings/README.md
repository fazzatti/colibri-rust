# Generate a typed counter client

Start with the [counter contract](contract/src/lib.rs). Look for its increment method, the summary record, error declarations and the count-change event. The [compiled Wasm](contract/counter.wasm) includes their interface, so you can generate a client before deploying the contract.

## Generate the Rust package

Run this step before opening the [consumer manifest](consumer/Cargo.toml). The consumer uses the new package as a path dependency, with this checkout providing its runtime.

Open [generate-package.rs](generate-package.rs). From the `examples` directory, run

```sh
cargo run --locked --bin generate-package
```

Inspect `package/src/lib.rs`, `package/src/generated/methods.rs`, `package/src/generated/types.rs` and `package/src/generated/events.rs`. The command replaces marked generated files and keeps editable scaffolding on later runs. This local package is ignored by Git.

## Round-trip a record offline

Open [values.rs](values.rs). From the `examples` directory, run

```sh
cargo run --locked --manifest-path contract-bindings/consumer/Cargo.toml --bin values
```

The generated Rust record becomes an XDR value and decodes back to the original. A zero increment fits its integer type even though the contract will reject it.

## Compare simulation with invocation

This and the next two commands each deploy a separate instance on Testnet or [Stellar Quickstart](../stellar-quickstart/README.md).

Open [calls.rs](calls.rs). From the `examples` directory, run

```sh
cargo run --locked --manifest-path contract-bindings/consumer/Cargo.toml --bin calls
```

Previewing an increment returns three while the stored count stays at zero. After the signed invocation it reads three. Check the typed return value, raw read and echoed summary.

## Customize a contract error

Open [errors.rs](errors.rs). From the `examples` directory, run

```sh
cargo run --locked --manifest-path contract-bindings/consumer/Cargo.toml --bin errors
```

The lesson submits zero to simulation. The error matcher for this contract recognizes code 1, applies a local explanation and verifies that the count stayed at zero.

## Filter and decode a typed event

Open [events.rs](events.rs). From the `examples` directory, run

```sh
cargo run --locked --manifest-path contract-bindings/consumer/Cargo.toml --bin events
```

The generated topic filter selects the increment event. The lesson retries the read if necessary, validates the emitting contract and prints a change from zero to five.

## Optional rebuild

Run `python3 contracts.py --check --setup --lesson contract-bindings` from `examples` with the `wasm32v1-none` target installed. See the [generator guide](../../stellar-colibri-bindgen/README.md) for generation from an RPC contract, Wasm hash or standalone file.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
