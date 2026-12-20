# Require a signature over another transaction

A signed-payload signer can bind one transaction to a signature over specific bytes. Here Bob prepares transaction C, paying Alice two XLM. Alice’s transaction D pays Bob one XLM and requires Bob’s signature over the hash of C.

## Follow the two confirmations

Use disposable accounts on Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). This example deliberately discloses a usable authorization. Both transactions and their network must be understood before consenting.

Open [signed-payload.rs](signed-payload.rs). From the `examples` directory, run

```sh
cargo run --locked --bin signed-payload
```

D confirms first. The client verifies the disclosed signature against C, restores the ordinary Ed25519 hint and submits C. Inspect the two distinct confirmations.

The validity window and source sequence are fixed when C is prepared. Changing either invalidates the authorization.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
