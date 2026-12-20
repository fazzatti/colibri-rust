# Submit concurrently with channel accounts

Transactions from one Stellar account share a sequence number stream. A channel can take the envelope’s sequence while another account remains the operation source. The Colibri plugin leases channels to concurrent runs and returns them after completion.

Use Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). Both lessons open channels with disposable keys and close them after their work finishes. A run can take several ledger closes.

## Use two channels for four payments

Open [parallel-payments.rs](parallel-payments.rs). From the `examples` directory, run

```sh
cargo run --locked --bin parallel-payments
```

Watch the two channels open, four one-XLM payments confirm and the accounts close. The short pool demonstrates how later requests wait for an available channel.

## Combine sponsorship with muxed destinations

This exercise creates substantially more traffic. Use a local network to avoid relying on shared Testnet capacity.

Open [sponsored-muxed-transfers.rs](sponsored-muxed-transfers.rs). From the `examples` directory, run

```sh
cargo run --locked --bin sponsored-muxed-transfers
```

Five channels submit 30 one-XLM transfers. Each receiver has a distinct muxed ID on the same underlying account. The example reports each confirmation, waits for all requests and closes the five channels before checking failures.

Compare [fee bumping](../fee-bump/README.md) to see how fee payment can be separated from sequence management.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
