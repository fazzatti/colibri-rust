# Choose a transaction fee

Classic transactions bid for inclusion. A Soroban transaction also has a resource fee. Colibri accepts a bid per operation, one inclusion bid for the envelope, or a total maximum. Each independent example uses disposable accounts on Testnet or [Stellar Quickstart](../stellar-quickstart/README.md).

## Bid per operation

Open [base.rs](base.rs). From the `examples` directory, run

```sh
cargo run --locked --bin fees-base
```

The confirmed envelope carries a 200-stroop bid because the source offers 100 stroops for each of two payments.

## Set one inclusion bid

Open [inclusion.rs](inclusion.rs). From the `examples` directory, run

```sh
cargo run --locked --bin fees-inclusion
```

The two operations share a single 205-stroop bid. Compare it to the network charge printed below it.

## Cap the whole Soroban transaction

Open [soroban-max.rs](soroban-max.rs). From the `examples` directory, run

```sh
cargo run --locked --bin fees-soroban-max
```

A contract transfer of one XLM reports a total bid of 1,000,000 stroops. Inspect the resource component and the amount charged on confirmation. The limit must cover both the resource fee and inclusion.

Use [resource adjustments](../resources/README.md) when you need to change the simulated budget and its associated fee.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
