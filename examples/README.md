# Colibri Rust examples

Start with a payment or [sign a message offline](message-signing/README.md). The examples use the SDK from this repository and have their own Cargo workspace and lockfile. Cargo shows compilation progress on the first run, which can take a few minutes.

## Run your first lesson

Use the [repository’s Rust toolchain](../rust-toolchain.toml) and Cargo. From the repository root, run

```sh
cd examples
cargo run --locked --bin native-payment
```

The issuer, wallet and recipient keys used by the lessons are generated for the run. The default transaction network is **Stellar Testnet**. Friendbot creates accounts with test funds and Colibri waits for confirmation. You never need to paste an account secret. For an offline first run use `cargo run --locked --bin sign-and-verify`.

## Use an in-memory ledger

[The environment lessons](environment/README.md) need no Docker, public network or account credentials. Each Rust program creates a private ledger and checks its outcome with assertions. Run from `examples/`.

```sh
cargo run --locked --bin env-time
cargo run --locked --bin env-fork
cargo run --locked --bin env-snapshot
```

| Scenario | Start with | Then try |
| --- | --- | --- |
| Control a ledger | [Jump ahead an hour](environment/time.rs) | [Close ledgers](environment/ledgers.rs) or [run a timer](environment/timer.rs) |
| Share setup safely | [Fork a funded account](environment/fork.rs) | [Save to disk](environment/snapshot.rs) and [replay a payment](environment/payment.rs) |
| Test the application | [Use loopback RPC](environment/server.rs) | [Resolve a lost response](environment/recovery.rs) or [check rollback](environment/rollback.rs) |
| Price a transaction | [Load network settings](environment/settings.rs) | [Run a fee auction](environment/surge.rs) and [measure a counter](environment/counter.rs) |
| Recover contract state | [Reach expiry](environment/archive.rs) | [Extend the TTL](environment/extend.rs) or [restore a footprint](environment/restore.rs) |

See [all Rust commands and TypeScript lessons](environment/README.md) and [add the testkit to your project](../docs/guides/environment.md#add-a-test-dependency). The other examples below may contact Testnet unless you configure Quickstart.

## Keep transactions local

Start Docker. In `examples`, run

```sh
export COLIBRI_QUICKSTART_IMAGE=v697-b1725.1-testing
cargo run --locked --bin start-quickstart
```

Copy the printed `export COLIBRI_QUICKSTART_NETWORK=…` line into the shell you will use for the lessons. Then run `cargo run --locked --bin native-payment`. Look for the local network message before funding. The [network setup](src/lib.rs) rejects a configuration with a different passphrase. If you prefer to avoid environment variables, [run-transactions](stellar-quickstart/run-transactions.rs) borrows the saved local container directly.

When you finish, remove this lesson’s container and clear the exported network.

```sh
cargo run --locked --bin stop-quickstart -- --destroy
unset COLIBRI_QUICKSTART_NETWORK
```

The public event readers and contract inspector deliberately read Mainnet. SEP-10 uses a public demonstration anchor by default and has a `--local` option. Build verification may download public sources and images even with a local ledger. Each lesson describes its network use.

## Getting started

| Lesson | What to look for |
| --- | --- |
| [Native payment](getting-started/native-payment/README.md) | One classic payment, its hash and charged fee |
| [Contract transfer](getting-started/contract-transfer/README.md) | Simulation, signing and a confirmed balance change |
| [Issue an asset](getting-started/issue-asset/README.md) | One asset across classic trustlines and Soroban |
| [Handle errors](getting-started/handling-errors/README.md) | Stable codes and diagnostics before signing |

## Build and submit transactions

| Lesson | What to look for |
| --- | --- |
| [Fees](fees/README.md) | Per-operation bid, inclusion bid and total limit |
| [Resource budgets](resources/README.md) | Padding, absolute limits and explicit fee calculation |
| [Fee bump](fee-bump/README.md) | Independent fee payer |
| [Memo requirement](memo-required/README.md) | SEP-29 rejection and successful payment |
| [Channel accounts](channel-accounts/README.md) | Bounded concurrency and sponsored muxed destinations |
| [Reserve sponsorship](reserve-sponsorship/README.md) | A trustline reserve covered by another account |
| [Claimable balances](claimable-balance/README.md) | Conditional claims and refunds |

## Work with assets, contracts and markets

| Lesson | What to look for |
| --- | --- |
| [Classic assets](stellar-asset/README.md) | Issuance, transfers, burn, authorization and clawback |
| [SEP-41 token](sep41-token/README.md) | Allowance and delegated spending |
| [Exchange offers](sdex/README.md) | Exact prices, buy and sell offers, cancellation |
| [Liquidity pools](liquidity-pool/README.md) | Share balances, deposits and withdrawals |
| [Soroban counter](contract/README.md) | Deployment, named arguments, raw XDR and errors |
| [Rust bindings](contract-bindings/README.md) | Generate a Cargo package before running its four consumers |
| [Contract metadata](contract-metadata/README.md) | Claims and interfaces inspected offline |
| [SEP-41 inspection](sep41-compliance/README.md) | A deployed contract’s executable and ABI |

## Sign and authenticate

| Lesson | What to look for |
| --- | --- |
| [Message signing](message-signing/README.md) | SEP-53 verification offline |
| [Hash-X](hash-x-signer/README.md) | A one-use preimage |
| [Pre-authorization](pre-authorized-transaction-signer/README.md) | An exact future transaction |
| [Signed payload](signed-payload-signer/README.md) | A signature over a second transaction |
| [Delegation](delegated-signers/README.md) | Direct, recursive, nested and branching authorization |
| [WebAuth](webauth/README.md) | SEP-10 and SEP-45 with a software passkey fixture |
| [Identicons](identicon/README.md) | Local SVG and PNG output |

## Read, test and reproduce

| Lesson | What to look for |
| --- | --- |
| [Event streams](event-streamer/README.md) | Live XLM transfers and historical KALE mints |
| [Transaction streams](transaction-streamer/README.md) | Bounded transactions and successful payments |
| [Stellar Quickstart](stellar-quickstart/README.md) | Docker lifecycle, service URLs and two disposable tests |
| [Test recorder](test-recorder/README.md) | Trace, JSON, console summary and HTML |
| [Build verification](build-verification/README.md) | Pinned GitHub source and strict SEP-58 builds |

## Optional contract builds

The Soroban guests are separate from the host SDK. The included Wasm lets you run the normal lessons without a Wasm compiler. Inspect the eight fixture and interface digests with `python3 contracts.py`. To reproduce the seven local Rust guests, install the `wasm32v1-none` target for Rust 1.96.0 and run

```sh
python3 contracts.py --check --setup
```

The [builder](contracts.py) uses the original guest lockfiles and [pinned Stellar CLI downloads](stellar-cli.json) under `.local`. `--check` compares both the complete Wasm and embedded interface. `--write` explicitly replaces built fixtures and local digests. The eighth artifact is independently rebuilt by the GitHub [verification lesson](build-verification/README.md).

See the [SDK guide](../docs/README.md) and [example verification commands](../verification/README.md#examples-and-generated-clients).
