# Authenticate a Stellar account

A wallet can prove control of a classic account with a SEP-10 challenge, or supply the authorization required by a contract account with SEP-45. Both start with discovery through `stellar.toml` and end with a short-lived token. The examples print selected claims and keep the bearer credential out of the console.

## Authenticate an unfunded classic key

The public demonstration anchor must be reachable. The example changes the HTTP Accept header only for this anchor.

Open [sep10.rs](sep10.rs). From the `examples` directory, run

```sh
cargo run --locked --bin sep10
```

The client discovers `testanchor.stellar.org` on Testnet, checks the server signature and challenge, signs with a fresh key and exchanges the signed envelope for a token. Verify the subject matches the generated address. No payment or ledger account creation is involved.

To run the same client against the included [loopback server](server.rs) and [local SEP-10 handler](server/classic.rs), use

```sh
cargo run --locked --bin sep10 -- --local
```

## Authenticate a contract account

Choose Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). [Deployment](deploy-testnet.rs) creates disposable accounts and uploads both the [passkey account](contracts/passkey-account/src/lib.rs) and [verifier](contracts/web-auth/src/lib.rs). The [SEP-45 handler](server/contract.rs) binds to localhost.

Open [sep45.rs](sep45.rs). From the `examples` directory, run

```sh
cargo run --locked --bin sep45
```

A software P-256 key supplies a test assertion in the format expected by the guest. Both sides simulate the signed challenge. The server consumes its nonce and issues a token for the contract address. Compare the printed subject with the deployed account.

## Scope of the fixture

The authenticator’s presence and verification bits are simulated. Production passkeys require a real authenticator. Use HTTPS with deployed services, keep persistent replay protection and verify tokens at the relying service. The SDK’s decoded claims are for inspection.

## Optional guest rebuild

With `wasm32v1-none` installed, run `python3 contracts.py --check --setup --lesson webauth` from `examples`. The clients read the interface directly from each Wasm file.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
