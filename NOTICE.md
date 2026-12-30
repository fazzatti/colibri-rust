# Sources and credits

The Rust project is distributed under the [MIT license](LICENSE). The four package directories include their own notices. The original source snapshots remain distinct from the Rust implementation.

## Software

- [TypeScript Colibri, 1fdee8e](https://github.com/fazzatti/colibri/tree/1fdee8e1fa97210fdc0d58f2f4669af36ba02748) provides the reference behavior, diagnostics, test scenarios, interface catalogs and contract fixtures. The [fixture license](verification/fixtures/LICENSE) and [fixture manifest](verification/fixtures/provenance.json) travel with the repository. The [WebAuth](https://github.com/fazzatti/colibri/blob/1fdee8e1fa97210fdc0d58f2f4669af36ba02748/webauth/LICENSE) and [build verification](https://github.com/fazzatti/colibri/blob/1fdee8e1fa97210fdc0d58f2f4669af36ba02748/build-verification/LICENSE) packages have distinct copyright lines.
- [Colibri examples, d2f0ae7](https://github.com/fazzatti/colibri-examples/tree/d2f0ae7d636f31e5f7431d9427924252e73d37cf) provides the [lessons](verification/examples.json) and [contract inputs](verification/fixtures/example-fixtures.json). The guest contracts and frozen lockfiles are reproduction fixtures. Their origin and byte digests are recorded separately from the host application workspaces.
- [Convee Rust, 0582a75](https://github.com/fazzatti/convee-rust/tree/0582a7530427822ea6dd0de0f1a0fe11a90c0f9e) provides the model for the verification, coverage and mutation tooling. The Rust complexity scanner and parts of the coverage and release checks adapt its [verification code](https://github.com/fazzatti/convee-rust/tree/0582a7530427822ea6dd0de0f1a0fe11a90c0f9e/verification) under the [MIT license](https://github.com/fazzatti/convee-rust/blob/0582a7530427822ea6dd0de0f1a0fe11a90c0f9e/LICENSE). The SDK links the published `convee` crate.
- Rust dependencies, including the Stellar XDR and StrKey crates, retain their own licenses. The [workspace lockfile](Cargo.lock) identifies resolved releases.

The following notices accompany the original MIT material. The [permission notice and warranty disclaimer](LICENSE) apply to that material.

```text
Copyright (c) 2026 Fifo (Fabricius Zatti)
Copyright (c) 2025 Fifo (Fabricius Zatti)
Copyright (c) 2026 Fabricius Zatti
Copyright (c) 2025 Fabrício Zanetti
```

## Compatibility data

The [initial compatibility tables](stellar-colibri-testkit/src/env/protocol30.xdr) contain IDs 0 through 16 from Testnet ledger 6,508,333. The [Quickstart](stellar-colibri-testkit/src/env/profiles/quickstart.xdr), [Testnet](stellar-colibri-testkit/src/env/profiles/testnet.xdr) and [Mainnet](stellar-colibri-testkit/src/env/profiles/mainnet.xdr) presets contain all 19 stored protocol 30 configuration entries as base64 XDR `LedgerEntryData`. The source was the pinned standalone Stellar Quickstart image with Stellar Core 30.0.0 and Stellar RPC 30.0.1, [Testnet RPC](https://soroban-testnet.stellar.org) at ledger 6,512,468 and [Mainnet RPC](https://mainnet.sorobanrpc.com) at ledger 66,258,900. The freeze and permitted-hash settings were cross-checked against their last modification ledgers. IDs 18 and 20 are upgrade actions. Public data includes encoded network policy keys. No private keys, transaction samples from public accounts or full network state are included in the profiles.

The [embedded protocol host](stellar-colibri-testkit/src/env/soroban/invoke/protocol30.wasm) is built from [the isolated Cargo workspace](stellar-colibri-testkit/enforcing-host/Cargo.toml) using the Stellar Development Foundation's [Rust Soroban environment](https://github.com/stellar/rs-soroban-env). [Third-party notices](stellar-colibri-testkit/src/env/soroban/invoke/THIRD_PARTY.txt) accompany the Rust crate and TypeScript package. See [rebuild instructions](verification/README.md#reproduce-the-soroban-execution-host).

The [public upload quotes](stellar-colibri-testkit/tests/fixtures/public-upload.json) record an unsigned simulation of the example counter with a custom section on Testnet at ledger 6,513,491 and Mainnet at ledger 66,259,922. Each sample contains the live state-size window used to compute rent. The before and after reads of this setting agreed at both endpoints. No public transaction was submitted.

The [protocol 30 regression fixture](stellar-colibri-testkit/tests/fixtures/core-v30.json) records standalone ledger close metadata from ledgers 202 through 216 and a separate mixed fee auction at ledgers 3,709 and 3,710. The pinned Quickstart digest is in the fixture. These locally signed envelopes use disposable test accounts and the standalone network passphrase. The fixture contains no private keys.

The [shared fee payer fixture](stellar-colibri-testkit/tests/fixtures/mainnet-fee-payer.json) records Mainnet ledger 66,260,958 (hash `1a1cc3c96196e60287c401326d270ad4e654723403b8320969bbb74840ce0a87`). Its signed envelopes and processing records at zero-based positions 260 and 261 come from the public `getLedgers` result. The initial entries use recorded state changes and unchanged reads from `getLedgerEntries`. The rent input is the rolling average recorded by Core in `LedgerCloseMetaV2`. The test runs offline and never submits these transactions to a public network.

The [standalone payment](stellar-colibri-testkit/tests/fixtures/payment.json) records local Quickstart output. The [portable snapshot](stellar-colibri-testkit/tests/fixtures/portable-v1.json) comes from the TypeScript payment example before closing the ledger. The [storage guest](stellar-colibri-testkit/tests/fixtures/storage.wat) and its compiled test module exercise deletion in the Soroban host. The test fixtures stay outside the package.

[Identicon test vectors](https://github.com/fazzatti/colibri/blob/1fdee8e1fa97210fdc0d58f2f4669af36ba02748/_internal/identicon/README.md) include the SEP-33 example images and independently sampled colors. Tests compare decoded pixels with an independent renderer. The [Lobstr generator](https://github.com/Lobstrco/stellar-identicon-js/blob/055bc1c5fa095e6d730ac83ec829a9278ab25cc2/index.js) is the compatibility reference.

Public Stellar ledger records include the TypeScript fixtures and additional captured archive responses. See [provenance](verification/fixtures/provenance.json) for sources and hashes. These records, the original Wasm samples, conformance manifests, example programs and local reports remain outside the published packages.
