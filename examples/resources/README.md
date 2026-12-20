# Control a Soroban resource budget

Simulation estimates the work a contract will perform. Ledger state can change before submission. These lessons show how to choose additional instructions, I/O and fee headroom and inspect the final transaction. Each deploys the [counter fixture](../contract/README.md) on Testnet or [Stellar Quickstart](../stellar-quickstart/README.md).

## Pad the simulation estimate

Open [padding.rs](padding.rs). From the `examples` directory, run

```sh
cargo run --locked --bin resources-padding
```

Watch a single increment confirm. Colibri adds 10% to instructions, ten bytes to writes and 5,000 stroops to the resource fee. The unchanged fields continue to use the simulation.

## Set absolute limits

Open [override.rs](override.rs). From the `examples` directory, run

```sh
cargo run --locked --bin resources-override
```

Inspect the budgets in the confirmed envelope. The stored count must be one. Fixed values may need revision if a network upgrade changes the cost model.

## Calculate the fee explicitly

This path exposes the calculation used by the higher-level contract calls. It reads the current ledger’s resource settings for the quote.

Open [calculator.rs](calculator.rs). From the `examples` directory, run

```sh
cargo run --locked --bin resources-calculator
```

The output shows the original estimate, concrete adjustments, fee breakdown and protocol version. Follow the code from simulation through assembly and signing to the confirmed count of one.

See [transaction fee choices](../fees/README.md) for the interaction between resource fees and inclusion bids.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
