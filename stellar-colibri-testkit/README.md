# Stellar Colibri testkit

Run a Stellar Quickstart network for Rust integration tests and record what happened inside a Colibri pipeline. Both tools work independently. The recorder can observe an application that already has its own network.

For repeatable tests with a controllable clock or isolated forks, see [the in-memory environment](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment.md). Keep Quickstart for integration tests that need Stellar Core or the complete services in its image.

## Install for testing

Use Rust 1.93 or newer. Add these entries to `Cargo.toml` for integration tests. If your application already depends on the runtime or Tokio, reuse those dependencies.

```toml
[dev-dependencies]
stellar-colibri = "1.1.0"
stellar-colibri-testkit = "1.1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Run an in-memory ledger

For contract execution, RPC, local Friendbot, archival and snapshot forks, change the testkit line above to `stellar-colibri-testkit = { version = "1.1.0", features = ["env"] }`. Import `stellar_colibri_testkit::env::{NetworkPreset, StellarEnv}` and create a ledger with `StellarEnv::for_network(NetworkPreset::Testnet)`. The [fork example](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment.md) shows how to restore a snapshot, change fees and advance time. Use `put_entry_with_ttl` to replay a contract entry with its recorded expiration and TTL modification sequence. The Soroban host is optional. The default build still supports Docker Quickstart and the recorder.

Use disposable test keys only. Never pass production secrets to the in-memory environment. The protocol 30 Soroban host depends on `crypto-bigint 0.5.5`, which has a [timing advisory](https://rustsec.org/advisories/RUSTSEC-2026-0387.html). This applies to native and Wasm builds with `env`. The default Testkit build excludes the host.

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

Open [the testkit reference](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/testkit/README.md). Select a type for its fields, variants and methods.

- [Start, share and remove Stellar Quickstart](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/quickstart.md)
- [Record tests and inspect execution evidence](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/recorder.md)
