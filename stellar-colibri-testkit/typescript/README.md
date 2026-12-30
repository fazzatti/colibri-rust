# Stellar Colibri environment for TypeScript

Use a real Rust Soroban host and the same in-memory ledger as the Rust test
harness. Sign transactions with your existing Stellar client. You can keep all
calls in process, or expose a loopback RPC URL for a client that requires HTTP.

The Rust library is `stellar-colibri-testkit` with the `env` feature. The local
JavaScript package name `stellar-colibri-env` refers to the output of
`make env-package`. Its [build instructions](https://github.com/fazzatti/colibri-rust/blob/main/verification/README.md#test-the-in-memory-environment)
cover the pinned host, compiler, binding generator and dependency notices.

Use disposable test keys only. Never pass production secrets to the in-memory environment. The protocol 30 Soroban host depends on `crypto-bigint 0.5.5`, which has a [timing advisory](https://rustsec.org/advisories/RUSTSEC-2026-0387.html).

## Connect a Colibri backend

The `stellar-colibri-env/server` entry point loads the bundled Wasm and binds
to `127.0.0.1`. The OS chooses a free port unless you specify `port`.
Pass your Colibri TypeScript `NetworkConfig.CustomNet` factory to receive
the SDK's network object. This example uses the npm alias `@colibri/core`
for the JSR package `@colibri/core@3.0.0`. For exact installation commands see
[the Node payment lesson](https://github.com/fazzatti/colibri-rust/tree/main/examples/environment#send-a-payment-through-colibri-typescript).

```ts
import assert from "node:assert/strict"
import { LocalSigner } from "@colibri/core"
import { NetworkConfig } from "@colibri/core/network"
import { createClassicTransactionPipeline } from "@colibri/core/classic-transaction"
import { Asset, Operation } from "@stellar/stellar-sdk"
import { startStellarEnv } from "stellar-colibri-env/server"

const local = await startStellarEnv({
  preset: "mainnet",
  createNetwork: NetworkConfig.CustomNet,
})
try {
  const sender = LocalSigner.generateRandom()
  const recipient = LocalSigner.generateRandom().publicKey()
  local.env.fund(sender.publicKey())
  const before = local.env.fund(recipient)
  const pipeline = createClassicTransactionPipeline({
    networkConfig: local.networkConfig,
  })
  const result = await pipeline.run({
    operations: [Operation.payment({
      destination: recipient,
      asset: Asset.native(),
      amount: "1",
    })],
    config: {
      source: sender.publicKey(),
      signers: [sender],
      fee: "100",
      timeout: 30,
    },
  })
  assert.equal(local.env.balance(recipient), before + 10_000_000n)
  assert.equal(local.env.receipt(result.hash)?.status, "SUCCESS")
  console.log("Payment confirmed in local ledger", result.ledger)
} finally {
  await local.close()
}
```

The payment uses Node and the installed ES modules. TypeScript 6.0.3 can
report computed-key errors in Colibri Core 3.0.0's generated npm declarations.
The original JSR TypeScript sources and the environment's own declarations
are checked separately.

Without a factory, `networkConfig` contains `rpcUrl`, `friendbotUrl`,
`networkPassphrase` and `allowHttp`. RPC is available at `/rpc` and funding at
`/friendbot`. Horizon is excluded. `close()` is idempotent and owns the Wasm
handle. To start from a snapshot use `startStellarEnv({ snapshot })`. Omit
configuration overrides when restoring. A busy port rejects startup. Remove
the port option to request a free one. See the
[Node example](https://github.com/fazzatti/colibri-rust/blob/main/examples/environment/server.mts).

## Build and import

From the Colibri Rust checkout, use the repository Rust toolchain, Deno 2.9.6
and Node.js 22.11 or newer. Deno is used to build the local package and run repository checks. Consumers can run the installed server in Node without Deno.

```sh
rustup target add wasm32-unknown-unknown
rustup component add rust-src
cargo install --locked wasm-bindgen-cli --version 0.2.131
make env-package
```

The generated `target/env-web` directory is a local ES module package containing
JavaScript, declarations, the TypeScript source and the Wasm binary. Install it
into a test project with
`npm install --save-dev /path/to/colibri-rust/target/env-web`. You can also
import `mod.ts` directly from Deno. The package is private and builds from
source.

Here is a complete Node ES module test after local installation. The Wasm file
is read once before the first test. Each environment owns separate ledger state.

```js
import assert from "node:assert/strict"
import { readFileSync } from "node:fs"
import { test } from "node:test"
import { initSync, StellarEnv } from "stellar-colibri-env"

const wasm = new URL(import.meta.resolve("stellar-colibri-env/wasm"))
initSync({ module: readFileSync(wasm) })

test("a fee change stays in its fork", () => {
  const env = StellarEnv.create({ timestamp: 1_700_000_000 })
  const copy = StellarEnv.restore(env.snapshot())
  try {
    copy.setFees({ base: 400 })
    copy.advanceTime(300n)
    assert.equal(copy.advanceLedgers(2), 3)
    assert.equal(copy.fees.base, 400)
    assert.equal(env.fees.base, 100)
    assert.equal(env.rpc("getLatestLedger").sequence, 1)
  } finally {
    copy.free()
    env.free()
  }
})
```

In a browser, serve the generated directory with the Wasm file beside its
JavaScript loader. Call `await initialize()` once before `StellarEnv.create()`.
For a bundler that relocates assets, pass the Wasm bytes to
`initSync({ module: bytes })`. With TypeScript, enable the DOM and
`ESNext.Disposable` libraries. When the runtime supports explicit resource
management you can use `using env = StellarEnv.create()`.

## Test a transaction

[The payment example](https://github.com/fazzatti/colibri-rust/blob/main/examples/environment/payment.ts)
reads the XDR source account, signs with the Stellar JS SDK and submits a real
envelope.
[The test suite](https://github.com/fazzatti/colibri-rust/blob/main/stellar-colibri-testkit/typescript/env_test.ts)
also uploads and invokes a Wasm contract through a regular RPC client. Run
`make test-env-wasm` to execute the suite, the example and both Node entry
points.

| Goal                | Call                                                                                                                                                       |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Start predictably   | `StellarEnv.create({ timestamp: 1700000000, mode: "manual" })`. Defaults use the current Unix time and automatic closes.                                   |
| Fund a fixture      | `env.fund(publicKey)` creates a missing account with 10,000 XLM by default. `env.createAccount(publicKey, stroops)` requires a new account.                |
| Read data           | `env.balance(publicKey)` returns `bigint` stroops or `undefined`. `env.entry(keyXdr)` returns base64 XDR for a complete live ledger entry.                 |
| Replay an entry     | `env.putEntryWithTtl(entryXdr, ttlXdr)` installs matching contract and TTL entries from full base64 XDR. A rejected pair leaves both entries unchanged.     |
| Preview a contract  | `env.simulate(envelopeXdr)` reports resources, authorization and state changes without committing. Check `error` before assembling the signed transaction. |
| Control inclusion   | `env.submit(signedXdr)` returns an admission result. Inspect `env.pending`, call `env.closeLedger()`, then use `env.receipt(hash)`.                        |
| Force a close | `env.execute(signedXdr)` attempts inclusion. If deferred, check the pending queue and close another ledger.                                               |
| Move time           | `env.advanceTime(60n)` adds seconds. `env.advanceLedgers(4)` processes four closes and advances entry TTLs.                                                |
| Change rates        | `env.setFees({ base: 250, instructions: 50 })` patches the active schedule. `env.configure(settingXdr)` applies a full protocol setting.                   |
| Save and reuse      | `env.fork()` starts an isolated copy. Write `env.snapshot()` as UTF-8 without parsing or rewriting it. Restore the string in Rust or TypeScript.           |
| Retry safely        | `env.failNext(true)` loses the response after dispatch. Query by hash before sending again. `env.failNext()` fails before dispatch.                        |

Use whole safe integers for JSON configuration and `bigint` for direct balance
and clock methods. Use `env.raw` only when you need the underlying wasm-bindgen
interface. RPC argument errors throw `RpcError` with the numeric code. A failed
transaction can have a valid receipt and consume its fee.

## Network settings and actual resource use

Set `preset` to `"testnet"`, `"mainnet"` or `"quickstart"`. The server defaults
to Quickstart. Direct `StellarEnv.create()` retains the early standalone cost
tables when you omit the preset. All presets start empty, with a standalone
signature domain. They copy protocol parameters, including rent, state
archival policy and the recorded state-size window. They do not contact
public RPC or copy public accounts or contract state.

After initializing the portable module, you can copy a complete set of
settings between ledgers without any HTTP dependency.

```ts
const source = StellarEnv.create({ preset: "testnet" })
const target = StellarEnv.create({ preset: "testnet" })
try {
  const rows = source.rpc<{ entries: { key: string; xdr: string }[] }>(
    "getLedgerEntries", StellarEnv.settingsRequest(),
  )
  target.loadSettings(rows)
  const saved = target.snapshot()
  console.log(saved.length)
} finally {
  target.free()
  source.free()
}
```

A public RPC result in the same base64 format also works. The import requires
all 19 stored settings. Missing or duplicate entries leave the environment
unchanged. The signing domain, header fields and existing accounts are
preserved. Save a snapshot after import to reuse the same rent sample.

Use `env.putArchivedEntry(entryXdr, lastLiveLedger)` to seed expired persistent
storage. `env.archivedEntry(keyXdr)` returns the retained value until a restore.
Expired temporary values are discarded. Use `env.hostMetrics(hash)` to read
the execution counters after an invocation. For example, `cpu_insn` counts
instructions and `mem_byte` counts metered memory bytes. A pending or unknown
hash returns `undefined`. A classic payment returns an empty object.

To fill a ledger, start with `mode: "manual"` and
`surge: { classicOperations: 2, sorobanTransactions: 3 }`.
`dexOperations` is an additional optional exchange limit. Bids compete for
space at close. The queue's `capacity` controls admission separately. A
deferred bid remains pending and is charged only on inclusion.

The portable module supports browsers and direct Rust-compatible snapshots.
Use `env.handle(request)` for a fetch-compatible adapter if your runtime
already provides an HTTP server. Time bounds created by an external SDK use
its own clock. Start near wall time or set the transaction bounds explicitly.

[Environment guide](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment.md) · [Rust API](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/testkit/env.md)
