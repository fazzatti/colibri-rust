# Separate metadata from interface checks

A declaration in a Wasm metadata section is a statement by the author. The function specification tells you which arguments and return types a client can actually encode. These lessons examine the included contract bytes locally. Neither needs a network.

## Read declared standards

Open [claims.rs](claims.rs). From the `examples` directory, run

```sh
cargo run --locked --bin claims
```

Inspect the complete metadata, valid SEP numbers and malformed claims. The final line reports whether the contract declares SEP-41.

## Check the function interface

Open [interface.rs](interface.rs). From the `examples` directory, run

```sh
cargo run --locked --bin interface
```

The output reports the bundled SEP-41 version and any missing, incompatible or additional functions. You can inspect the result even if the contract declares no standard.

An interface match leaves runtime semantics, authorization and event behavior to be checked separately. See [a deployed contract inspection](../sep41-compliance/README.md).

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
