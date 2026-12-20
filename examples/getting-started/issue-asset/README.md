# Issue an asset

A Stellar asset is identified by its code **and** issuer. Here a newly funded issuer controls COLIBRI and a holder opts in by opening a trustline. The lesson connects classic account state to the corresponding Stellar Asset Contract.

## Mint 100 COLIBRI

Run on Testnet or a [local Quickstart network](../../stellar-quickstart/README.md). Each invocation generates a different issuer, so consecutive runs create distinct assets even with the same code.

Open [issue-asset.rs](issue-asset.rs). From the `examples` directory, run

```sh
cargo run --locked --bin issue-asset
```

The output shows the two addresses and the deployed asset contract. The balance changes from zero to 100 COLIBRI. The example checks the scaled integer returned by Soroban against the holder’s classic trustline.

## Who signs

The holder signs `change_trust` and sets the trust limit. The issuer signs deployment and minting. The contract supplies the decimal scale, so the code converts the amount once at the boundary. See [classic asset administration](../../stellar-asset/README.md) for more policies.

See the [lesson setup](../../README.md) and the [Rust SDK guide](../../../stellar-colibri/README.md).
