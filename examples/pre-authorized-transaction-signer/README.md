# Pre-authorize one exact transaction

A pre-authorized signer identifies a specific network-bound transaction hash. To use it, first prepare the future transaction with the sequence number it will need **after** the signer installation. Changing an operation, sequence, fee or time bound changes the hash.

## Install and consume the signer

Use Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). The accounts are disposable. Avoid concurrent submissions from this source while the prepared sequence is reserved.

Open [pre-authorized-transaction.rs](pre-authorized-transaction.rs). From the `examples` directory, run

```sh
cargo run --locked --bin pre-authorized-transaction
```

The example prints the signer key and installation hash. It submits the prepared payment without adding an envelope signature. A final account read confirms the signer was removed.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
