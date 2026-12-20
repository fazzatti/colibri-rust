# Deploy and invoke a counter

A Soroban Wasm file supplies executable code and a description of its methods. Upload stores the code on the network. Deployment gives a new instance its own address and state. Colibri can use the embedded interface or work directly with XDR values.

Use Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). The checked-in [Wasm](contract/counter.wasm) and [contract source](contract/src/lib.rs) are paired. Each command provisions its own instance.

## Use named arguments

Open [counter.rs](counter.rs). From the `examples` directory, run

```sh
cargo run --locked --bin counter
```

The counter starts at zero. An invocation increments it by three and a second simulated read returns three. Compare the deployment address with the hash of the state-changing transaction.

## Supply raw XDR values

Open [raw-invocation.rs](raw-invocation.rs). From the `examples` directory, run

```sh
cargo run --locked --bin raw-invocation
```

This time you supply `ScVal` values and decode the response yourself. The final count should be two. Raw calls keep the typed protocol boundary available when you already know the contract’s wire format.

## Recognize a contract error

Open [known-error.rs](known-error.rs). From the `examples` directory, run

```sh
cargo run --locked --bin known-error
```

An invalid increment produces the contract’s error code 1. The lesson checks the contract ID to distinguish this error from the same number in another contract.

## Optional guest rebuild

From `examples`, run `python3 contracts.py --check --lesson contract --setup` with the `wasm32v1-none` target installed. The [bindings lesson](../contract-bindings/README.md) demonstrates a separate, richer counter interface.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
