# Stellar Colibri testkit

Test a Stellar backend through the same Colibri client it uses in the application. The testkit can run a local ledger in your process, manage Stellar Quickstart in Docker, or record what happened during a test.

| What you need to prove | Start with |
| --- | --- |
| A payment, contract call or retry changes exactly the expected state | [`StellarEnv`](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment.md) with the `env` feature |
| A backend can use its usual RPC URL and network configuration | [A loopback server](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-rpc.md) backed by that ledger |
| The code works with real Core and its container services | [`StellarQuickstart`](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/quickstart.md) and Docker |
| A specific pipeline stage failed or consumed resources | [`ExecutionRecorder`](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/recorder.md) with your choice of network |

## Install for testing

Use Rust 1.93 or newer. Add these entries to `Cargo.toml` for integration tests. If your application already depends on the runtime or Tokio, reuse those dependencies.

```toml
[dev-dependencies]
stellar-colibri = "1.1.0"
stellar-colibri-testkit = "1.1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Run an in-memory ledger

Enable the optional host by replacing the testkit dependency above. The default build includes Quickstart and recording on native targets. The `stellar-colibri` runtime needs no feature selection.

```toml
stellar-colibri-testkit = { version = "1.1.0", features = ["env"] }
```

Use disposable test keys only. Never pass production secrets to the in-memory environment. The protocol 30 Soroban host depends on `crypto-bigint 0.5.5`, which has a [timing advisory](https://rustsec.org/advisories/RUSTSEC-2026-0387.html). This applies to native and Wasm builds with `env`. The default Testkit build excludes the host.

### Run the client against an isolated ledger

Create `let env = StellarEnv::for_network(NetworkPreset::Testnet);` after importing `stellar_colibri_testkit::env::{NetworkPreset, StellarEnv}`. Pass `env.client()` to the same function you use on Quickstart. Here is a complete client function. It accepts funded accounts and returns the confirmed hash.

```rust
use stellar_colibri::{AccountId, Client, LocalSigner, Result, TransactionConfig};

async fn pay(client: &Client, payer: &LocalSigner, recipient: AccountId) -> Result<String> {
    let tx = TransactionConfig::signed_by(payer).timeout(60);
    let paid = client.native_xlm().transfer(recipient, "1", tx).await?;
    Ok(paid.submission.hash)
}
```

The [first payment walkthrough](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment.md#pay-an-account-and-check-the-ledger) funds both accounts, signs the transaction and checks both balances after the fee. For a backend that constructs its own client, keep `let server = env.serve().await?;` alive and pass `server.network_config()` to its constructor. Call `server.shutdown().await` when the application finishes.

Testnet here selects stored protocol 30 limits, fee settings and lifetimes. It starts with empty user state and a standalone signing domain. The Rust Soroban host executes contract Wasm. The testkit models transaction admission, classic operations, ledger closes, metadata, state archival and Stellar RPC. Horizon, peer consensus and network propagation are outside the simulator.

### Explore an individual feature

From a [source checkout](https://github.com/fazzatti/colibri-rust/blob/main/examples/environment/README.md), run these commands at the repository root.

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-time
cargo run --locked --manifest-path examples/Cargo.toml --bin env-fork
cargo run --locked --manifest-path examples/Cargo.toml --bin env-snapshot
```

| Task | What to observe |
| --- | --- |
| [Fund a fixture](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-accounts.md) | `fund` leaves existing balances unchanged. `create_account` rejects duplicates. |
| [Advance time](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-time.md) | `advance_time` moves the test clock. `advance_ledgers` also applies pending work and ages TTLs. |
| [Fork](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-forks.md) or [save to disk](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-snapshots.md) | `clone` shares writes. A fork or restored snapshot changes independently. |
| [Queue an envelope](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-submission.md) | Inspect `pending` before closing in manual mode. Check `receipt.is_success()` even when included. |
| [Test classic operations](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-classic.md) | Inspect the trustline or verify that failed operations roll back while fees and sequence changes remain. |
| [Set prices](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-fees.md) | Compare inclusion bids under congestion and the actual clearing price. |
| [Run a contract](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-contracts.md) | Compare simulation with the host counters and final fee. |
| [Extend or restore storage](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-archive.md) | Check the inclusive last live ledger and restoration rent. |
| [Recover an RPC failure](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-recovery.md) | Resolve a lost acknowledgement using the original transaction hash. |
| [Follow history](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-history.md) | Resume at the next cursor and detect when receipts age out. |

For matching network costs, read [the preset and settings guide](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-networks.md) and [the replay checklist](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-parity.md). The environment has no access to historical public ledger state unless you supply it.

On `wasm32-unknown-unknown`, build the library with `env`. The [TypeScript binding guide](https://github.com/fazzatti/colibri-rust/blob/main/stellar-colibri-testkit/typescript/README.md) explains how the JavaScript runtime supplies a loopback HTTP server. Native Docker and recorder APIs are unavailable in Wasm.

## Start a standalone ledger

The standard adapter invokes the Docker CLI and needs a reachable daemon. Save this program as `examples/ledger.rs` and run `cargo run --example ledger`. Use a distinct container name per concurrent fixture.

```no_run
use stellar_colibri::{Client, LocalSigner};
use stellar_colibri_testkit::{QuickstartOptions, StellarQuickstart};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = QuickstartOptions {
        container_name: format!("payments-{}", std::process::id()),
        container_image_version: "v697-b1725.1-testing".into(),
        ..Default::default()
    };
    let mut network = StellarQuickstart::with_options(options)?;
    let result = async {
        network.start().await?;
        let config = network.get_network_configuration().await?;
        let client = Client::new(config)?;
        let wallet = LocalSigner::generate_random();
        client.fund(&wallet.public_key()).await?;
        println!("Latest ledger {}", client.rpc().latest_ledger().await?.sequence);
        Ok::<(), Box<dyn std::error::Error>>(())
    }.await;
    let cleanup = network.destroy().await;
    result?;
    cleanup?;
    Ok(())
}
```

`StellarQuickstart::new()` selects `stellar/quickstart:latest`, standalone mode, testnet limits and ephemeral storage. This example selects the same versioned tag as the integration suite. Initial image downloads can take several minutes.

- `start()` pulls the image and waits for selected services. `pull_container_image()` and `start_without_pull()` separate preparation from startup.
- `get_network_configuration()` discovers the mapped endpoints. Pass it directly to `Client::new`. `inspect_container()` exposes Docker state. Raw `logs()` can contain credentials.
- `stop()` retains the container. `restart()` starts the same instance. `destroy()` removes an owned container and anonymous volumes. Persistent host directories remain.
- `use_running_ledger` borrows a running instance. A borrowed handle cannot restart or remove it. To resume ownership in another process, save `owner_handle()` privately and use `reopen_managed()` with matching configuration.

Cleanup is asynchronous. Always await it, including after failures. A forced process exit or panic can leave a container behind. The [lifecycle examples](https://github.com/fazzatti/colibri-rust/tree/main/examples/stellar-quickstart) show shared and disposable setups.

## Record tests

`ExecutionRecorder` collects case and hook outcomes, named pipeline stages, durations and optional transaction evidence. Use explicit `TestObserver` scopes in Rust tests. An observer can attach to a client, contract, asset, token or individual pipeline.

```rust
use stellar_colibri::{Amount, Result};
use stellar_colibri_testkit::ExecutionRecorder;

fn main() -> Result<()> {
    let recorder = ExecutionRecorder::default();
    let observer = recorder.observer("tests/payments.rs");
    let amount = observer.capture_sync("parse payment", || "1.25".parse::<Amount>())?;
    assert_eq!(amount.stroops(), 12_500_000);
    assert_eq!(recorder.report().records.len(), 1);
    Ok(())
}
```

To keep JSON and an offline HTML report for your project, install the recorder and wrap your usual test command. Ordinary Cargo tests appear under `libtest` with their native verdict even without an observer.

```sh
cargo install stellar-colibri-testkit --version 1.1.0 --locked --bin colibri-recorder
colibri-recorder run --summary --out target/recordings --html -- cargo test
```

The runner supplies native verdicts. To capture detailed execution evidence, use `ExecutionRecorder::from_runner` in the tests and attach observers before creating pipelines. [The recorder lessons](https://github.com/fazzatti/colibri-rust/tree/main/examples/test-recorder) exercise both sources of evidence. Use `colibri-recorder aggregate RUN_DIRECTORY --html` to recreate a report without another test run. Review logs, signed data and report files before sharing them.

## API reference

- [In-memory environment API](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/testkit/env.md)
- [Runnable ledger examples](https://github.com/fazzatti/colibri-rust/blob/main/examples/environment/README.md)

Open [the testkit reference](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/testkit/README.md). Select a type for its fields, variants and methods.

- [Start, share and remove Stellar Quickstart](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/quickstart.md)
- [Record tests and inspect execution evidence](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/recorder.md)
