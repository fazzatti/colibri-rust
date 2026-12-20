# Reproduce a contract build

A matching source repository name alone cannot establish which executable was deployed. The verifier resolves the exact target bytes, selects a build recipe, checks the source and image, rebuilds inside Docker and compares the resulting Wasm byte for byte.

Start Docker and allow several minutes for a cold build. Both lessons allow the **build container** network access to fetch dependencies for the pinned sources. Review the image, archive digest and arguments before adapting these examples to another project. Both print progress and an elapsed-time update every 15 seconds.

## Rebuild a known GitHub commit

Read [the supplied recipe](recipe.json). This out-of-band example checks [Hello World](contract/hello-world.wasm) against a fixed commit of Stellar’s examples. It needs GitHub and Docker access and sends no ledger transaction.

Open [verify-from-github.rs](verify-from-github.rs). From the `examples` directory, run

```sh
cargo run --locked --bin verify-from-github
```

Look for the exact target hash `ba789fe6627de52ebfbd5353f5eb6b7efef23d7e8633ab59051c1a22b2f00a88`. Inspect `build-verification/.local/verification/github-evidence.json` and `github-logs.jsonl`. A completed comparison with different bytes exits with status 2.

## Use the embedded SEP-58 recipe

Run on Testnet or [Stellar Quickstart](../stellar-quickstart/README.md). This command funds a new test account and uploads the pinned fixture. The RPC and build container make separate network requests.

Open [verify-sep58-testnet.rs](verify-sep58-testnet.rs). From the `examples` directory, run

```sh
cargo run --locked --bin verify-sep58-testnet
```

The lesson checks both downloaded digests, deploys a new contract, fetches its executable by ID and requires `Verified`. Open `build-verification/.local/verification/sep58-evidence.json` to see which bytes and recipe were compared.

## Repeat a cached build

Pass `-- --cached` to use a locally cached Docker image. For the strict example you can also run `make -C .. prepare-builds` first, then `cargo run --locked --bin verify-sep58-testnet -- --cached --prepared`. This reuses the verified source archive and bundled Wasm. GitHub, OCI or Cargo access may still be needed for other inputs.

A match establishes reproducibility for these bytes. It says nothing about the economic or authorization rules implemented by the contract. The [verification crate](../../stellar-colibri-verify/README.md) describes the policies and evidence.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
