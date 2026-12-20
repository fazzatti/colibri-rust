# Respect a recipient’s memo requirement

Some receiving services distinguish customers by a memo on payments to a shared Stellar address. Under SEP-29 an account advertises that requirement through its `config.memo_required` data entry. Colibri’s `Sep29Plugin` checks the recipient before submission.

Both exercises set up a fresh recipient on Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). Each submits the opt-in transaction first.

## Handle the missing memo

Open [missing-memo.rs](missing-memo.rs). From the `examples` directory, run

```sh
cargo run --locked --bin missing-memo
```

The plugin blocks the subsequent payment with `PLG_SEP29_004`. The lesson treats only this expected failure as success.

## Include the recipient ID

Open [payment-with-memo.rs](payment-with-memo.rs). From the `examples` directory, run

```sh
cargo run --locked --bin payment-with-memo
```

The sender supplies `Memo::Id(12345)`. This time the check passes and you should see the confirmed transaction hash.

In an application, obtain the correct memo from the receiver. The plugin checks presence and cannot confirm the intended customer.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
