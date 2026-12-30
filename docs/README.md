# Stellar Colibri SDK

Build an off-chain Rust application that can read a Stellar ledger, sign transactions or interact with Soroban contracts. Start with the runtime. Add a companion crate when you need a test network, typed client generation or a reproducible build check.

**[Write your first program](guides/start.md)** · [All guides](SUMMARY.md) · [API reference](reference/README.md) · [Error catalog](reference/runtime/error-codes.md) · [Runnable examples](../examples/README.md)

## Choose a path

| You want to | Start here | Then explore |
| --- | --- | --- |
| Make a payment | [Fund a test account](guides/networks.md) | [Send XLM](guides/payments.md) and [reconcile a receipt](guides/processes.md) |
| Handle tokens | [Choose an asset](guides/assets.md) | [Scale amounts](guides/amounts.md) and [check permissions](guides/signing.md) |
| Call a contract | [Simulate a method](guides/contracts.md) | [Deploy code](guides/deploy.md) or [generate a client](guides/bindings.md) |
| Index a contract | [Select events](guides/events.md) | [Resume a stream](guides/streams.md) and [inspect history](guides/history.md) |
| Integrate an anchor | [Read stellar.toml](guides/discovery.md) | [Choose SEP-10 or SEP-45](guides/webauth.md) |
| Tailor a workflow | [Select a pipeline stage](guides/pipelines.md) | [Sponsor fees or lease a channel](guides/plugins.md) |
| Test an application | [Run an in-memory ledger](guides/environment.md) | [Start Quickstart](guides/quickstart.md) or [record test evidence](guides/recorder.md) |
| Check a deployment | [Select target and recipe](guides/verification.md) | [Limit execution](guides/isolation.md) and [interpret evidence](guides/evidence.md) |

## Test client behavior locally

The [in-memory ledger](guides/environment.md) starts with a payment you can run in your own crate. To isolate a behavior, use the [individual executable examples](../examples/environment/README.md). Choose a guide by the point at which your application meets the ledger.

- **Setup**. [Fund a fixture](guides/environment-accounts.md), [select a preset](guides/environment-networks.md) and [connect a client or backend](guides/environment-rpc.md).
- **Repeatability**. [Move the clock](guides/environment-time.md), [fork state](guides/environment-forks.md) or [save a snapshot](guides/environment-snapshots.md).
- **Submission**. [Inspect pending work](guides/environment-submission.md), [test classic rollback](guides/environment-classic.md), [reproduce surge pricing](guides/environment-fees.md) or [recover a lost response](guides/environment-recovery.md).
- **Contracts**. [Measure real host execution](guides/environment-contracts.md), [extend or restore state](guides/environment-archive.md) and [check a replay against Core](guides/environment-parity.md).
- **Indexing**. [Read receipts and events](guides/environment-history.md), then [resume a stream](guides/streams.md).

Use [Quickstart](guides/quickstart.md) when Core or a container service is part of the test. [Record execution evidence](guides/recorder.md) for either approach.

## Add the SDK to your application

Use Rust 1.93 or newer. Add `stellar-colibri = "1.1.0"` under `[dependencies]` in your application’s `Cargo.toml`. The [first program](guides/start.md) converts an amount to integer units and checks an XDR round trip. It runs without a Stellar network connection.

| Package | Add it when you need | Rustdoc |
| --- | --- | --- |
| `stellar-colibri` | Network clients, transactions, assets and contract calls | [Runtime](https://docs.rs/stellar-colibri/1.1.0/stellar_colibri/) |
| `stellar-colibri-testkit` | Quickstart and test reports. Enable `env` for [in-memory ledgers](reference/testkit/env.md), RPC, archival, [ledger entry replay](guides/environment-archive.md#replay-a-contract-entry-with-its-ttl) and snapshot forks. | [Testkit](https://docs.rs/stellar-colibri-testkit/1.1.0/stellar_colibri_testkit/) |
| `stellar-colibri-bindgen` | A generated client for a known contract interface | [Bindings](https://docs.rs/stellar-colibri-bindgen/1.1.0/stellar_colibri_bindgen/) |
| `stellar-colibri-verify` | A comparison between deployed and rebuilt Wasm | [Verifier](https://docs.rs/stellar-colibri-verify/1.1.0/stellar_colibri_verify/) |

## Run code from a guide

The Rust programs in these guides stand on their own. Look for `fn main`. Copy the complete block to `examples/lesson.rs` in a Cargo project with the dependencies listed in that guide and run `cargo run --example lesson`. For programs that open a bundled Wasm or a captured ledger, copy the linked file to the indicated path or point the program at your local copy.

The [local HTML book](../verification/README.md#sdk-documentation) labels programs that run offline and snippets that receive a compile check. A `no_run` fence in the Markdown means the checker compiles the snippet. These blocks include reusable helpers, service calls and tests with a separate test runner. Check which network a program uses before submitting anything. Use disposable accounts and keep production secrets out of test fixtures.

## Run a repository example

To try the SDK from source, run the signing lesson from the repository root. It generates a temporary key and verifies a message without contacting Stellar.

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin sign-and-verify
```

## Where execution happens

| Call | Effect |
| --- | --- |
| Build an operation or encode a value | Local computation |
| Fetch an entry or simulate a contract call | RPC request with no committed state change |
| Invoke a contract or transfer an asset | Can submit a signed transaction and charge fees |
| Generate bindings from a file | Reads the local spec and optionally writes Rust source |
| Create a `StellarEnv` | In-memory ledger. Only `serve` and `serve_on` open a loopback socket. |
| Start Docker Quickstart or reproduce a build | May pull an image and run Docker |

For a familiar workflow, start with a client method. For policy changes, attach a plugin or replace a typed stage. For an application that stores intermediate results, call the underlying processes directly. Each approach uses the same protocol values and error types.

## Find a definition

Open the [API reference](reference/README.md) for all four crate roots, nested modules, variants and re-exports. Each module links back to a worked example. The [verification guide](../verification/README.md#sdk-documentation) explains how to build the offline searchable guide and native Rust documentation.
