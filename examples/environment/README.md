# Test a Stellar application in memory

Use these lessons for payment and contract tests you can repeat with a fixed starting time. They use local test accounts. No Docker daemon, public ledger, external funding or prebuilt service is required. Cargo downloads dependencies on the first build. Run the Rust commands from `examples/`.

## Pause and replay a signed payment

```sh
cargo run --locked --bin env-payment
```

[The payment](payment.rs) submits one XLM in manual mode. Look at the balance before close. A transaction can have a hash while the recipient still has the original balance. Save the pending queue, reload it in a second environment and advance only the second clock. Both confirmations cost 100 stroops. The close times differ by one hour.

The example uses a temporary directory and removes it when the program finishes. Use a new path for each checkpoint you want to keep. A snapshot contains signed transactions and account data, so handle it as a test fixture.

## Watch a payment wait for a cheaper ledger

```sh
cargo run --locked --bin env-surge
```

[The auction](surge.rs) starts from Mainnet settings and caps classic capacity at two operations. It submits 200, 900 and 500 stroop bids in that order. The higher bids clear at 500. The payment that arrived first waits and then pays 100. The program checks the recipient balance after each close and replays the auction from the pending snapshot.

## Test two fee policies on the same deployment

```sh
cargo run --locked --bin env-counter
```

[The counter](counter.rs) uploads [the example guest](../contract/contract/counter.wasm), deploys it and previews a write. A read still reports zero. Two forks run independent invocations. The first reports 3, the second 7 and the original still reads zero. The base ledger uses Testnet settings. Compare the actual CPU and memory counters from each receipt. They agree even though the second branch raises its inclusion and instruction rates and pays more.

## Point a backend at loopback RPC

```sh
cargo run --locked --bin env-server
```

[The server](server.rs) binds an ephemeral port on `127.0.0.1`. Only the test harness sees the environment. The application function accepts a normal Colibri network configuration. Look for a hash and the loopback RPC URL. The test checks the resulting balance against the same ledger and shuts down the listener. Use the default clock for a backend that calculates time bounds from system time.

## Run a TypeScript client

Build the package once as shown in the [guide](../../stellar-colibri-testkit/typescript/README.md). The consumer needs a Node-compatible runtime for the bundled server. From the **repository root**, run

```sh
make env-package
node --experimental-strip-types examples/environment/server.mts
```

[The Node server lesson](server.mts) starts with Testnet parameters on an available loopback port. The client only knows the RPC URL. It sees ledger 4 after the test advances the clock by three closes. A separate server restored from the initial snapshot reports ledger 1. Both shut down in `finally` blocks. With a Colibri TypeScript application, pass `createNetwork: NetworkConfig.CustomNet` when starting the server and give the returned `networkConfig` to the pipeline.

## Send a payment through Colibri TypeScript

[The Node payment](colibri.mts) passes `NetworkConfig.CustomNet` to the server. The application receives a real Colibri network object. Its normal transaction pipeline builds, signs, submits and confirms a payment of 1 XLM. The test checks the recipient's balance in stroops and looks up the receipt on the same ledger. The accounts are disposable and the server closes in `finally`.

Use the script in a Node project that already has the packages, or prepare an isolated project under `target`. Start at the repository root after `make env-package`. Node 22.11 and 24.1 both run this example. The registry setting below applies to this example directory only.

```sh
mkdir -p target/env-client
cp examples/environment/colibri.mts target/env-client/
(
  set -e
  cd target/env-client
  printf '{"private":true,"type":"module"}\n' > package.json
  printf '@jsr:registry=https://npm.jsr.io/\n' > .npmrc
  npm install --ignore-scripts --no-audit --no-fund ../env-web \
    '@colibri/core@npm:@jsr/colibri__core@3.0.0' '@stellar/stellar-sdk@17.5.0'
  node --experimental-strip-types colibri.mts
)
```

Expect `Payment confirmed in local ledger 2`. This example uses Node's TypeScript stripping. TypeScript 6.0.3 reports errors inside the npm declarations generated for Colibri Core 3.0.0, including computed error keys. The Wasm package's declarations pass strict checking independently. The script also type-checks against the original Colibri JSR sources.

## Sign directly with the Stellar JS SDK

For the direct Wasm example using Deno, run

```sh
deno run --check --lock=stellar-colibri-testkit/typescript/deno.lock --frozen --allow-read=target/env-web examples/environment/payment.ts
```

[The TypeScript payment](payment.ts) uses the Stellar JS SDK to read the sequence from an XDR account entry and sign an envelope. It restores the pending payment in a branch and confirms that the original queue is still intact. Deno downloads locked dependencies on first use. The program needs read permission for the generated Wasm package only.

If a submission stays pending, close a ledger in that environment. If a bid is too low, read the branch's fee schedule before rebuilding and signing. For network-level compatibility checks, repeat the scenario on [Stellar Quickstart](../stellar-quickstart/README.md).

[Environment guide](../../docs/guides/environment.md) · [Rust API](../../docs/reference/testkit/env.md) · [All examples](../README.md)
