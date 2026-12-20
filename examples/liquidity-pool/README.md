# Deposit into a constant-product pool

Stellar represents ownership of a liquidity pool with pool shares. Their trustline is separate from the trustline for an issued asset. Asset order is canonical in the ledger, so each minimum or maximum amount must refer to the right side of the pair.

## Provide liquidity and withdraw all shares

Use Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). An independent issuer makes the pair unique to this run.

Open [deposit-and-withdraw.rs](deposit-and-withdraw.rs). From the `examples` directory, run

```sh
cargo run --locked --bin deposit-and-withdraw
```

The provider funds a trustline, opens a pool-share trustline and offers up to ten POOL and twenty XLM. The example displays the observed ledger and ownership, withdraws the reported shares and verifies the remaining share balance is zero.

Observe how the price bounds constrain the deposit. Subsequent trades in a shared pool can change what a given number of shares will redeem.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
