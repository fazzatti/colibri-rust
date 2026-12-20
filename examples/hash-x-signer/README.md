# Add a Hash-X precondition

A Hash-X signer commits to a hash and later authorizes by revealing the corresponding bytes. This example requires that proof in addition to the transaction source’s signature.

## Submit with two authorizations

Use Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). The lesson generates a disposable secret. Never reuse a disclosed value for another authorization.

Open [hash-x.rs](hash-x.rs). From the `examples` directory, run

```sh
cargo run --locked --bin hash-x
```

You’ll see the public signer key, payment hash and a count of two decorated signatures. Anyone who can inspect the submitted envelope can read the disclosed preimage.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
