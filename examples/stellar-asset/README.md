# Manage an issued Stellar asset

An issuer controls policy for the asset it issues. Holders sign their own trustline and payment operations. A second asset with the same code and a different issuer has a distinct identity.

Use Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). Every run creates independent accounts and assets. The decimal strings are converted exactly to classic seven-decimal amounts.

## Issue, transfer and retire units

Open [mint-transfer-burn.rs](mint-transfer-burn.rs). From the `examples` directory, run

```sh
cargo run --locked --bin mint-transfer-burn
```

Alice receives 100 DEMO, sends 25 to Bob and Bob burns five. Their final balances should be 75 and 20.

## Authorize a trustline

Open [authorization.rs](authorization.rs). From the `examples` directory, run

```sh
cargo run --locked --bin authorization
```

The issuer requires approval before the holder can receive units. You’ll see the trustline become authorized, receive ten units and lose transfer permission while retaining its balance.

## Exercise issuer clawback

Open [clawback.rs](clawback.rs). From the `examples` directory, run

```sh
cargo run --locked --bin clawback
```

The issuer enables clawback before the trustline is created. It then issues ten RECALL and claws back three. Seven remain on the holder’s trustline.

See [issue an asset](../getting-started/issue-asset/README.md) for the relationship between classic trustlines and a Stellar Asset Contract.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
