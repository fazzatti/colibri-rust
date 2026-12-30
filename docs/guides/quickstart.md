# Start, share and remove Stellar Quickstart

Use Quickstart to check against Stellar Core and container services. For deterministic clock control, forks or tests without Docker, use [an in-memory ledger](environment.md).

Add the testkit to the application from [the installation guide](start.md). These examples use `stellar-colibri` and Tokio as well. Keep the testkit under `[dev-dependencies]` so it is available to tests and Cargo examples.

```toml
[dev-dependencies]
stellar-colibri-testkit = "1.1.0"
```

The standard adapter needs the Docker CLI and a reachable daemon. Use a unique container name for each concurrent fixture. Put integration tests in `tests/` and save the standalone program below as `examples/ledger.rs` to run with `cargo run --example ledger`.

## Run a disposable ledger

The first pull can take several minutes. This example uses the test suite’s pinned tag. It reads the mapped RPC URL from Docker and propagates the original failure after attempting cleanup.

```no_run
use stellar_colibri::Client;
use stellar_colibri_testkit::{QuickstartOptions, StellarQuickstart};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ledger = StellarQuickstart::with_options(QuickstartOptions {
        container_name: format!("colibri-payments-{}", std::process::id()),
        container_image_version: "v697-b1725.1-testing".into(),
        ..Default::default()
    })?;
    let run = async {
        ledger.start().await?;
        let config = ledger.get_network_configuration().await?;
        let client = Client::new(config)?;
        println!("Ready at ledger {}", client.rpc().latest_ledger().await?.sequence);
        Ok::<_, Box<dyn std::error::Error>>(())
    }.await;
    let cleanup = ledger.destroy().await;
    run?;
    cleanup?;
    Ok(())
}
```

To keep both failures, record a failed cleanup separately before returning the original result. Cleanup requires an await. A panic or terminated process can leave the container running.

## Choose the lifecycle

| Situation | Setup | Teardown |
| --- | --- | --- |
| Fresh ledger | `start` pulls and waits for services | `destroy` removes the owned container and anonymous volumes |
| Preloaded image | `pull_container_image` once, then `start_without_pull` | Same as fresh |
| Pause a fixture | `stop` retains the container | `restart` resumes it, then `destroy` when finished |
| Shared test network | `use_running_ledger: true` attaches without ownership | The owner controls restart and removal |
| Separate owner process | Preserve `owner_handle` privately | `reopen_managed` checks the matching configuration |

`new()` selects `stellar/quickstart:latest`, local standalone mode, testnet limits and ephemeral storage. Service readiness is enabled. Pull retries default to two and continuous container logs are off. Use [image tags](../reference/testkit/image-tags.md) to pin a version. Persistent host paths outlive container removal. Inspect `inspect_container` and redacted logs when a readiness check times out. Inject `Docker` for unit tests or `QuickstartNetwork` for a read-only harness.

## Check a container plan before touching Docker

Validate names, services, storage and timeouts locally with `normalized`. The following check pins the same image as the application example, keeps RPC and Core, and demonstrates what happens to a duplicate service entry. It never contacts Docker.

```rust
use stellar_colibri_testkit::{QuickstartOptions, QuickstartService, ResourceLimits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use QuickstartService::{Core, Rpc};
    let options = QuickstartOptions {
        container_name: "colibri-local-payments".into(),
        container_image_version: "v697-b1725.1-testing".into(),
        enabled_services: vec![Core, Rpc, Rpc],
        ..Default::default()
    }.normalized()?;
    assert_eq!(options.enabled_services, [Core, Rpc]);
    assert_eq!(options.limits, Some(ResourceLimits::Testnet));
    assert_eq!(options.full_container_image_name(), "stellar/quickstart:v697-b1725.1-testing");
    let unusable = QuickstartOptions { enabled_services: vec![Core], ..options };
    assert!(unusable.normalized().is_err());
    Ok(())
}
```

The adapter requires an HTTP service. Galexie requires local mode and RPC. Explicit resource limits apply to local mode. A persistent host directory must be an absolute path. A valid plan still needs Docker, the chosen image and a working service inside the container.

## Diagnose startup without destroying shared state

| Symptom | Check first |
| --- | --- |
| Cannot reach Docker | Confirm the selected daemon, socket and permissions before retrying. |
| Image unavailable | Check repository and pinned tag. Pull separately to distinguish a download from a readiness failure. |
| Container running but client requests fail | Check the enabled services and the mapped endpoints from the running instance. `wait_for_services = false` only waits for container state. |
| Another run owns the container name | Choose a distinct name for an independent fixture. Borrow only a known shared instance. |
| Teardown failed | Keep the owner's private handle and inspect that specific container. Avoid removing anything by name alone. |

For a test that only needs a client and an isolated ledger, compare [the in-memory server](environment-rpc.md). Use the same application function with the configuration returned by each backend. Keep tests of actual Docker ownership, readiness and container services in the Quickstart suite.

## Reference and examples

[`stellar_colibri_testkit`](../reference/testkit/README.md) · [`stellar_colibri_testkit::image_tags`](../reference/testkit/image-tags.md)

[Run Stellar Quickstart in Docker](../../examples/stellar-quickstart/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
