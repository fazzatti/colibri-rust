# Run Stellar Quickstart in Docker

`StellarQuickstart` runs a private Stellar network and waits for the services you selected. Docker assigns the host port. Querying the manager for `get_network_configuration()` gives the RPC, Friendbot and Horizon URLs, network passphrase and HTTP setting for that specific instance.

Start Docker or OrbStack first. The testkit accepts standard Docker endpoints and explicit socket configuration. The commands below run from `examples`. They use a standalone ledger with test funds. The reusable workflow and disposable tests own separate containers.

## Choose an image

The testkit defaults to `stellar/quickstart:latest`. To reproduce the protocol-30 checks and run the delegated-signing lessons, select the tested tag before starting a new instance.

```sh
export COLIBRI_QUICKSTART_IMAGE=v697-b1725.1-testing
```

## Start the reusable services

The first run pulls the selected image. Use `-- --cached` if it is already available, or `-- --logs` to follow service startup. Container logs can contain sensitive information. Keep them local.

Open [start-quickstart.rs](start-quickstart.rs). From the `examples` directory, run

```sh
cargo run --locked --bin start-quickstart
```

Wait for the links to RPC, Horizon, Friendbot, Lab, the transaction explorer and ledger metadata. The script prints an `export COLIBRI_QUICKSTART_NETWORK=…` line. Copy that line into your shell to route the other transaction lessons to this instance.

The [configuration helper](src/lib.rs) remembers the selected tag, name and container identity in `stellar-quickstart/.local/owner.json`. A repeat start reopens that exact instance. If you remove it through another Docker tool, inspect the saved identity and remove the stale file before starting over.

## Borrow the network and submit three transactions

Start the reusable container first. This lesson reads its published configuration directly, so it works without exporting anything.

Open [run-transactions.rs](run-transactions.rs). From the `examples` directory, run

```sh
cargo run --locked --bin run-transactions
```

Two new accounts exchange 25 XLM and then five XLM in the other direction. The receiver sets `colibri.test` as its home domain. Inspect all three hashes in Lab. The borrowed manager leaves the network running.

## Restart in place

Open [restart-quickstart.rs](restart-quickstart.rs). From the `examples` directory, run

```sh
cargo run --locked --bin restart-quickstart
```

The manager checks the saved owner handle, restarts the same container and waits for readiness. Copy the newly printed export if you are using the network in a shell. An ephemeral ledger may reset on restart.

## Stop or destroy

Open [stop-quickstart.rs](stop-quickstart.rs). From the `examples` directory, run

```sh
cargo run --locked --bin stop-quickstart
```

Stopping preserves the container. Run `start-quickstart` again to restart it. To remove the container and its local owner record, use the cleanup commands below.

```sh
cargo run --locked --bin stop-quickstart -- --destroy
unset COLIBRI_QUICKSTART_NETWORK
```

Pass `-- --logs` to the start, transaction, restart or stop commands to follow container output. To change the reusable container’s image, destroy it first and set a different tag before starting again.

## Run the disposable integration suite

This path does not require the reusable instance. Add `-- --cached` when the image is already present.

Open [test-quickstart.rs](test-quickstart.rs). From the `examples` directory, run

```sh
cargo run --locked --bin test-quickstart
```

The harness passes a fresh network configuration to the two tests in [quickstart.rs](tests/quickstart.rs). The first confirms a payment and the second checks an account setting. Both can run independently. Cleanup stops and destroys their container after the child exits, including on assertion failure.

For lifecycle controls, injected Docker adapters and the recorder, see the [testkit guide](../../stellar-colibri-testkit/README.md).

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
