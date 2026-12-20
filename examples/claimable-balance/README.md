# Use a claimable balance

A claimable balance stores funds separately until a claimant satisfies a predicate. A deadline lets the recipient claim first and the sender recover the funds afterward. The ledger’s close time determines which predicate holds.

Run each scenario independently on Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). Both use disposable keys and native test funds.

## Claim before expiry

Open [claim-before-expiry.rs](claim-before-expiry.rs). From the `examples` directory, run

```sh
cargo run --locked --bin claim-before-expiry
```

The sender creates a one-XLM balance. The recipient uses its returned ID and signs the claim while the early condition holds.

## Reclaim after expiry

Open [refund-after-expiry.rs](refund-after-expiry.rs). From the `examples` directory, run

```sh
cargo run --locked --bin refund-after-expiry
```

Watch the ledger time advance until the refund predicate holds. The sender then claims the balance. The wait is bounded, so a stopped network eventually gives an error.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
