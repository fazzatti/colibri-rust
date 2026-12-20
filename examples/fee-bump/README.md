# Sponsor a payment fee

A fee bump wraps an already signed transaction in another envelope. The inner transaction keeps the payment source and sequence. A separate signer accepts the network fee on the outer envelope.

## Sponsor one XLM payment

Use Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). Three disposable accounts take the sender, recipient and fee-payer roles.

Open [sponsored-payment.rs](sponsored-payment.rs). From the `examples` directory, run

```sh
cargo run --locked --bin sponsored-payment
```

Inspect the payment source, fee payer, outer bid, actual charge and confirmed hash. The assertions check that the sponsor appears on the outer transaction and the sender remains the inner source.

See [reserve sponsorship](../reserve-sponsorship/README.md) for sponsoring the minimum balance required by a ledger entry.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
