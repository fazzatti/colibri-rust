# Stellar Colibri for Rust

Build off-chain Stellar and Soroban applications in Rust. Send a payment, simulate a contract call, or follow ledger events through a single client. When you need more control, customize the same [Convee](https://github.com/fazzatti/convee-rust) pipelines that the client runs.

[SDK guide](docs/README.md) · [Test a backend in memory](docs/guides/environment.md) · [API reference](docs/reference/README.md) · [Rustdoc](https://docs.rs/stellar-colibri/1.1.0/stellar_colibri/) · [Examples](examples/README.md) · [Error catalog](docs/reference/runtime/error-codes.md)

## Get started

Use Rust 1.93 or newer. Add the runtime to your application’s `Cargo.toml`.

```toml
[dependencies]
stellar-colibri = "1.1.0"
```

The runtime needs no feature selection. This program signs a message with a temporary key and verifies it without a network connection or a funded account.

```rust
use stellar_colibri::{LocalSigner, Result, signer::verify_message};

fn main() -> Result<()> {
    let signer = LocalSigner::generate_random();
    let message = b"invoice 42";
    let signature = signer.sign_message(message)?;
    assert!(verify_message(&signer.public_key(), message, &signature));
    println!("Verified a message from {}", signer.public_key());
    Ok(())
}
```

Save it as `src/main.rs` and run `cargo run`. You should see the signer’s public address. For async calls, [add Tokio](docs/guides/start.md), then [pay through a local client](docs/guides/environment.md#pay-an-account-and-check-the-ledger), [connect to Testnet](docs/guides/networks.md) or [start Stellar Quickstart](docs/guides/quickstart.md).

## Run the repository examples

The examples have their own Cargo workspace. Run these commands from the repository root with the [pinned toolchain](rust-toolchain.toml). To use the SDK directly from source in another application, see [working from source](docs/guides/start.md#work-from-source).

Run the full signing lesson.

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin sign-and-verify
```

### Test a backend without Docker

Enable `env` on the [testkit](stellar-colibri-testkit/README.md) development dependency. [Make a payment](docs/guides/environment.md) with the normal Colibri client or pass [a loopback network configuration](docs/guides/environment-rpc.md) to an existing backend. The local ledger runs Soroban Wasm in the Rust host and models classic operations, RPC submission, fees and storage. Start with empty application state and choose protocol 30 Quickstart, Testnet or Mainnet settings.

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-time
cargo run --locked --manifest-path examples/Cargo.toml --bin env-fork
cargo run --locked --manifest-path examples/Cargo.toml --bin env-restore
```

| Try a scenario | What you can verify |
| --- | --- |
| [Advance time](docs/guides/environment-time.md) or [fork a deployment](docs/guides/environment-forks.md) | Cross a deadline without waiting, or compare independent outcomes from the same setup. |
| [Save a snapshot](docs/guides/environment-snapshots.md) | Restore pending envelopes and close them under different conditions. |
| [Run a fee auction](docs/guides/environment-fees.md) | Inspect which bids were included and what each payer spent. |
| [Measure a contract](docs/guides/environment-contracts.md) | Compare the resource estimate with actual CPU and memory counters. |
| [Restore archived state](docs/guides/environment-archive.md) | Expire a key, pay rent and check the new last live ledger. |
| [Recover a submission](docs/guides/environment-recovery.md) | Resolve a lost HTTP reply by transaction hash. |

[Browse all ledger examples](examples/environment/README.md), including classic trustlines, operation rollback, event filters and paging.

Use disposable test keys only. Never pass production secrets to the in-memory environment. The protocol 30 Soroban host depends on `crypto-bigint 0.5.5`, which has a [timing advisory](https://rustsec.org/advisories/RUSTSEC-2026-0387.html).

[Run the same ledger in TypeScript](examples/environment/README.md#run-a-typescript-client) with the Wasm build.

### Test against Stellar Core

With Docker running, try three transactions on a private ledger. The first command pulls a versioned Stellar Quickstart image and waits for its services. The second discovers the running instance and reports the confirmed hashes. The last removes the container.

```sh
cd examples
export COLIBRI_QUICKSTART_IMAGE=v697-b1725.1-testing
cargo run --locked --bin start-quickstart
cargo run --locked --bin run-transactions
cargo run --locked --bin stop-quickstart -- --destroy
cd ..
```

For other write examples, copy the network export printed by `start-quickstart` before running the example. Without that setting, the transaction lessons normally use **public Testnet**. See [restart, stop and cleanup](examples/stellar-quickstart/README.md) and [the complete examples index](examples/README.md).

## Choose a package

| Package | When to use it |
| --- | --- |
| [`stellar-colibri`](stellar-colibri/README.md) | Build applications. Includes transactions, Soroban, XDR, signing, assets, markets, plugins, events, history, streams, SEP-1 discovery, SEP-10 and SEP-45 clients and identicons. |
| [`stellar-colibri-testkit`](stellar-colibri-testkit/README.md) | Use `StellarQuickstart`, observers and the `colibri-recorder` CLI. Enable `env` for an in-memory ledger with a real Soroban host. |
| [`stellar-colibri-bindgen`](stellar-colibri-bindgen/README.md) | Generate typed clients from a contract, Wasm, code hash or spec. Use the library or `colibri-bindgen`. |
| [`stellar-colibri-verify`](stellar-colibri-verify/README.md) | Reproduce contract builds with a SEP-58 or caller-supplied recipe. Use the library or `colibri-verify`. |

The package name `stellar-colibri` becomes `stellar_colibri` in Rust. Add the other packages only when you need them. Docker, the Stellar CLI and the proof tools are separate from the runtime.

Import only the APIs you use. Cargo still compiles the runtime’s dependency graph. The optimizer and linker can remove unused code from the final application. The [consumer measurements](verification/consumers/README.md) separate build cost from linked size.

## Work at the right level

- **Client.** [Transfer native XLM](examples/getting-started/native-payment/README.md) or [invoke a contract](examples/contract/README.md). A read simulates. An invocation signs and submits.
- **Pipeline.** Inspect or replace an individual typed stage, retain the run context or attach hooks for [fee sponsorship](examples/fee-bump/README.md), [channel accounts](examples/channel-accounts/README.md) or [memo requirements](examples/memo-required/README.md).
- **Process.** Use [the public processes](stellar-colibri/src/processes/mod.rs) and [step factories](stellar-colibri/src/steps.rs) independently. Supply your own transports and signing providers. The SDK re-exports `convee` and `stellar_xdr` as `convee` and `xdr`.
- **Generated client.** [Build a typed counter client](examples/contract-bindings/README.md) and keep the generated module with your application.

Keep monetary amounts exact. Parse classic decimal text into `Amount`. Supply token values in integer units. Never replay a signed transaction automatically after losing its response. Reconcile the hash before deciding whether to submit again.

## Test the SDK

Run these from the checkout root with GNU Make and Rust. The workspace selects Rust 1.96.0. For branch coverage, the runner reuses nightly Rust 2026-08-21 and LLVM tools, installing them under `.local/quality` on the first run if missing. Start Docker before running the integration suite.

**`make test-unit`, `make test-integration` and `make test` each print a fresh coverage table when the tests finish.** It lists branch, function and line percentages for every instrumented SDK file, then a weighted `All files` row. Each command measures only its own run. The combined command reuses one workspace build for both phases and merges their profiles before calculating percentages. No extra command or Python interpreter is needed.

| Command | What runs |
| --- | --- |
| `make test-unit` | Workspace tests and doctests for all four crates, without Docker |
| `make test-environment` | Run the SDK's standalone client tests against the in-memory HTTP services without Docker |
| `make test-env-wasm` | Build the [TypeScript bindings and loopback server](verification/README.md#test-the-in-memory-environment) and test them in Node and Deno |
| `make check-env-host` | Compare the embedded protocol 30 guest with the [Apple silicon release build](verification/README.md) |
| `make test-env-networks` | Compare protocol 30 settings, simulations and local replays with read-only Testnet and Mainnet RPC |
| `make test-env-replay` | Compare confirmed asset calls on both networks, including all charges and refunds for a shared fee payer |
| `make test-integration` | SDK end-to-end tests, Docker lifecycle, contract builds and verification against disposable ledgers |
| `make test` | Both suites in order, with live progress, total results and combined coverage |
| `make test-summary SUITE=test-unit` | Redisplay a saved coverage table without rerunning tests. Also accepts `test-integration` or `test`. |
| `make test-quickstart` | Just the SDK end-to-end tests on a managed Stellar Quickstart instance |
| `make test-record` | Both suites or a selected file, with a terminal summary and saved JSON and HTML [reports](verification/README.md#recorder-reports) |
| `make test-public` | Optional reads against public endpoints |
| `make help` | All development commands |

To run a single file or focus on one case, pass its path and optionally a test name.

```sh
make test-file FILE=stellar-colibri/tests/contracts/calls.rs
make test-file FILE=stellar-colibri/tests/quickstart/assets.rs FILTER=issued_lifecycle
```

The runner prepares the required images and contract sources, discovers the local endpoints, funds temporary accounts and removes its own containers. Builds need network access on a first run. The test commands do not submit to public Testnet. See [integration profiles](verification/README.md#integration-profiles) for requirements, caching and troubleshooting.

## Coverage and documentation

Find each suite’s JSON summary in `target/test-coverage/`. For branch coverage, CRAP and browsable reports, run `make coverage`. This separate check instruments the workspace suite without Docker, checks changed lines and writes `target/coverage/html/index.html` and `target/coverage/lines.lcov`. Use `make coverage-summary` to see those results again, or `make check-coverage` and `make check-crap` to recheck them. [The full coverage check](verification/README.md#coverage-and-crap) uses Python 3.9+ and the pinned nightly compiler.

`make docs` opens Rustdoc for all four crates. `make check-docs` validates the [searchable guide](verification/README.md#sdk-documentation), API reference and examples. See [verification](verification/README.md) for the release checks, dependency audits, mutation tests and formal verification.
