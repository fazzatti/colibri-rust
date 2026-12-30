# Changelog

## 1.1.0

- **stellar-colibri-testkit 1.1.0** adds the optional `env` feature. Test a backend on an in-memory protocol 30 ledger with real Soroban execution, classic transactions, state archival and restoration, snapshot forks, surge pricing and loopback RPC with Friendbot. Start with Quickstart, Testnet or Mainnet settings. For exact replay, import a contract and its matching TTL entry with `put_entry_with_ttl`. The library also builds for WebAssembly. Existing Quickstart and recorder users can keep their dependency settings. Use disposable test keys only. Never pass production secrets to the in-memory environment. The protocol 30 Soroban host depends on `crypto-bigint 0.5.5`, which has a [timing advisory](https://rustsec.org/advisories/RUSTSEC-2026-0387.html).
- **stellar-colibri 1.1.0** lets RPC transports supply a transaction clock for deterministic builds and polling. Existing transports continue to use system time.
- **stellar-colibri-bindgen 1.1.0** follows the runtime version for generated clients.
- **stellar-colibri-verify 1.1.0** follows the runtime and testkit versions.

## 1.0.0

First Rust release of the portable Colibri SDK and companion tools. All four packages start at version 1.0.0.

- **stellar-colibri 1.0.0** provides off-chain Stellar and Soroban clients, contract interfaces, typed XDR values, local and external signers, Convee transaction pipelines, assets, markets, event decoding, ledger history, streaming, discovery, SEP-10 and SEP-45 authentication and identicons. One dependency gives access to the runtime without feature selection.
- **stellar-colibri-testkit 1.0.0** provides `StellarQuickstart` for Docker-backed integration tests, reusable network configuration and an execution recorder with offline reports. The lifecycle API uses `StellarQuickstart` in place of the TypeScript `StellarTestLedger` name.
- **stellar-colibri-bindgen 1.0.0** generates typed Rust clients, declarations, constructors, event decoders and optional Cargo package scaffolding from local specifications or deployed contracts.
- **stellar-colibri-verify 1.0.0** supports strict SEP-58 and externally supplied build recipes, resolution of deployed code, isolated Docker builds, exact Wasm comparison and evidence export.

Rust callers can build with Rust 1.93 or newer. The workspace pins Rust 1.96.0 for development. Examples and the test commands, coverage, complexity, mutation and formal checks live in the repository. React components and browser wallet integrations remain in the TypeScript project.
