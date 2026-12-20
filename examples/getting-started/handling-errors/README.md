# Handle a rejected transaction

Each Colibri failure has a stable code and may also contain structured input, guidance and a cause. This lesson deliberately gives a contract transfer a zero base fee. The builder rejects it before a payment can be signed or sent.

## Match the expected failure

This lesson runs offline once Cargo has downloaded dependencies. The Testnet configuration supplies the passphrase without requiring funded accounts.

Open [handling-errors.rs](handling-errors.rs). From the `examples` directory, run

```sh
cargo run --locked --bin handling-errors
```

The program succeeds only if it receives `BTX_002`. Read the printed base fee, public source account, suggestion and serialized diagnostic. Unexpected errors propagate to the caller.

## Apply it in an application

Branch on `error.is(BTX_002)`. Use the message and suggestion for display. Review diagnostic data before sending it to logs, since other calls can contain private input.

See the [lesson setup](../../README.md) and the [Rust SDK guide](../../../stellar-colibri/README.md).
