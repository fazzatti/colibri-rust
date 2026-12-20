# Send a native payment

A Stellar payment moves an asset between two existing accounts. This example uses test XLM, so neither account needs an issued-asset trustline. Colibri handles the source sequence number, signature, submission and confirmation. You supply the payment operation, fee policy and timeout.

## Pay one XLM

Choose Testnet or export the [local Quickstart network](../../stellar-quickstart/README.md). The lesson generates both keys for this run. No wallet or saved secret is needed.

Open [payment.rs](payment.rs). From the `examples` directory, run

```sh
cargo run --locked --bin native-payment
```

First you’ll see both accounts being funded by Friendbot. The payment should report a hash, ledger number, charged fee and a `Success` result. The receiver gets one XLM and the source pays the network fee separately.

## Follow the amount

One XLM is 10,000,000 stroops. Parsing `"1"` as `Amount` and passing `.stroops()` to `PaymentOp` makes the scale explicit. The `Base(100)` bid is in stroops per operation. For the Soroban version, continue to [contract transfers](../contract-transfer/README.md).

See the [lesson setup](../../README.md) and the [Rust SDK guide](../../../stellar-colibri/README.md).
