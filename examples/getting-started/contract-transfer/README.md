# Transfer XLM through Soroban

The native Stellar Asset Contract exposes the same XLM balances that classic payments use. Here you read a balance, authorize a transfer through the contract and read the confirmed balance again.

## Transfer 50 XLM

Use Testnet or a [local Quickstart network](../../stellar-quickstart/README.md). The example creates disposable accounts and ensures the native contract exists. You can run it independently of [native payments](../native-payment/README.md).

Open [transfer.rs](transfer.rs). From the `examples` directory, run

```sh
cargo run --locked --bin contract-transfer
```

Look for the contract ID, the recipient’s two balances and a confirmed hash. The final assertion requires an increase of exactly 500,000,000 stroops. The sender pays the fee, so its decrease includes an additional amount.

## Read the transaction boundary

`balance` simulates a call. `transfer` uses the signed transaction configuration and waits for confirmation. A successful simulation alone says nothing about which ledger ultimately included a transaction.

See the [lesson setup](../../README.md) and the [Rust SDK guide](../../../stellar-colibri/README.md).
