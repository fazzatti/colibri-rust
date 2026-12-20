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

[Identicon test vectors](https://github.com/fazzatti/colibri/blob/1fdee8e1fa97210fdc0d58f2f4669af36ba02748/_internal/identicon/README.md) include the SEP-33 example images and independently sampled colors. Tests compare decoded pixels with an independent renderer. The [Lobstr generator](https://github.com/Lobstrco/stellar-identicon-js/blob/055bc1c5fa095e6d730ac83ec829a9278ab25cc2/index.js) is the compatibility reference.

Public Stellar ledger records include the TypeScript fixtures and additional captured archive responses. See [provenance](verification/fixtures/provenance.json) for sources and hashes. These records, the original Wasm samples, conformance manifests, example programs and local reports remain outside the published packages.
