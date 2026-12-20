# Changelog

## 1.0.0

First Rust release of the portable Colibri SDK and companion tools. All four packages start at version 1.0.0.

- **stellar-colibri 1.0.0** provides off-chain Stellar and Soroban clients, contract interfaces, typed XDR values, local and external signers, Convee transaction pipelines, assets, markets, event decoding, ledger history, streaming, discovery, SEP-10 and SEP-45 authentication and identicons. One dependency gives access to the runtime without feature selection.
- **stellar-colibri-testkit 1.0.0** provides `StellarQuickstart` for Docker-backed integration tests, reusable network configuration and an execution recorder with offline reports. The lifecycle API uses `StellarQuickstart` in place of the TypeScript `StellarTestLedger` name.
- **stellar-colibri-bindgen 1.0.0** generates typed Rust clients, declarations, constructors, event decoders and optional Cargo package scaffolding from local specifications or deployed contracts.
- **stellar-colibri-verify 1.0.0** supports strict SEP-58 and externally supplied build recipes, resolution of deployed code, isolated Docker builds, exact Wasm comparison and evidence export.

Rust callers can build with Rust 1.93 or newer. The workspace pins Rust 1.96.0 for development. Examples and the test commands, coverage, complexity, mutation and formal checks live in the repository. React components and browser wallet integrations remain in the TypeScript project.
