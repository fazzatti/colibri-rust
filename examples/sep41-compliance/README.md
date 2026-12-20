# Inspect a deployed token interface

A contract may claim SEP-41 while exposing different argument names or types. This read-only inspection compares its claims and actual Wasm interface with each version bundled in the SDK. Use a public network name and a valid contract ID. Quickstart settings have no effect on this command.

## Inspect a Mainnet contract

Open [inspect.rs](inspect.rs). From the `examples` directory, run

```sh
cargo run --locked --bin inspect -- mainnet CBIJBDNZNF4X35BJ4FFZWCDBSCKOP5NB4PLG4SNENRMLAPYG4P5FM6VN
```

Expect the observed ledger, Wasm hash and length, claims, one verdict per version and detailed differences against the latest interface. A mismatch is a completed inspection. An RPC failure gives no verdict.

Substitute `testnet` and the address of a deployed Testnet Wasm contract to inspect another instance. Run `cargo run --locked --bin inspect -- --help` for argument syntax.

Exit status 0 means the comparison completed, 1 means the code could not be inspected and 2 indicates a command usage error. See [offline metadata inspection](../contract-metadata/README.md) for fixture-based checks.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
