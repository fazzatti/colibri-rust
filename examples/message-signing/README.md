# Sign a message

SEP-53 defines a message-signing format for Stellar keys. A recipient can verify the original bytes with the signer’s public key. This operation is independent of transaction sequence numbers, network selection and fees.

## Verify the original and an edit

Run offline after dependencies are available. The example keeps the private key in memory.

Open [sign-and-verify.rs](sign-and-verify.rs). From the `examples` directory, run

```sh
cargo run --locked --bin sign-and-verify
```

The lesson generates a fresh key, signs the message and prints the public address. The original verifies as `true`. A changed message verifies as `false`.

In a real protocol include enough application context and a fresh challenge in the signed message to distinguish separate requests.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
