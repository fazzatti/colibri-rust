# Follow transactions and their operations

One transaction can contain several operations, and a failed transaction can still appear in a ledger. These two examples use Colibri’s live RPC readers at different levels of detail. Each follows the current ledger and four subsequent ledgers, then exits.

By default both read Testnet. You can export a [local Quickstart network](../stellar-quickstart/README.md) and submit a payment in a second terminal while listening. Neither command submits transactions itself.

## Observe confirmed transactions

Open [transactions.rs](transactions.rs). From the `examples` directory, run

```sh
cargo run --locked --bin transactions
```

Each row identifies the ledger, network-bound transaction hash and status. The final count varies with network activity.

## Select successful payments

Open [payments.rs](payments.rs). From the `examples` directory, run

```sh
cargo run --locked --bin payments
```

The callback skips failed transactions and unrelated operations. Each match prints the operation index, destination, asset and decimal amount. A quiet range can have zero matches.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
