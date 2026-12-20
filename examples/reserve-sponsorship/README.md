# Sponsor a trustline reserve

Adding a trustline normally increases the holder’s minimum balance. Stellar allows a sponsor to cover that reserve while the holder owns the entry. This lesson combines a sponsorship scope and a classic change-trust operation in one atomic transaction.

## Create a sponsored trustline

Use Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). Both the sponsor and holder sign. The issuer acts as the sponsor here.

Open [sponsored-trustline.rs](sponsored-trustline.rs). From the `examples` directory, run

```sh
cargo run --locked --bin sponsored-trustline
```

The receipt contains three operations. After confirmation the example reads the DEMO trustline and checks its owner. The holder starts with a zero balance and a 1,000-unit limit.

The reserve remains associated with the ledger entry. For the one-time cost of submitting a transaction, see [fee bumping](../fee-bump/README.md).

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
