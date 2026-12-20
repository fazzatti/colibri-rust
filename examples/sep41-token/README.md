# Spend a token allowance

SEP-41 describes a token interface. An owner can authorize a spender up to a limit and an expiry ledger. Each delegated transfer reduces the available allowance. This lesson deploys a [Soroban token](contract/src/lib.rs) from its [included Wasm](contract/token.wasm).

## Approve and spend

Use Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). The owner, spender and recipient are separate generated accounts.

Open [allowance.rs](allowance.rs). From the `examples` directory, run

```sh
cargo run --locked --bin allowance
```

The owner approves ten units. The spender moves three to the recipient using `transfer_from`. Inspect the remaining allowance and recipient balance in the token’s smallest units. The assertions require seven and three whole tokens respectively.

To rebuild the guest optionally, install the `wasm32v1-none` target and run `python3 contracts.py --check --setup --lesson sep41-token` from `examples`.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
