# Connect a backend through RPC or Wasm

Keep the application boundary you already have. If the function accepts a Colibri `Client`, pass the in-process client. If it creates its own client from configuration or runs as a separate local process, bind the HTTP service. For a protocol adapter, you can test individual JSON requests without a socket.

## Inject the existing Rust client

```rust
use stellar_colibri::{Client, LocalSigner};
use stellar_colibri_testkit::env::StellarEnv;

async fn height(client: &Client) -> stellar_colibri::Result<u32> {
    Ok(client.rpc().latest_ledger().await?.sequence)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let client = env.client();
    let id = LocalSigner::from_seed([1; 32]).public_key();
    client.fund(&id).await?;
    assert_eq!(env.balance(&id), Some(env.config().funding));
    env.advance_ledgers(2)?;
    assert_eq!(height(&client).await?, 3);
    Ok(())
}
```

`Client` is part of `stellar-colibri`. The testkit plugs in local RPC and HTTP transports. Requests through this client stay in the process. Its placeholder URL has no external listener. Reconstructing a new client from that URL loses the injected transports.

## Give a backend its normal network configuration

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-server
```

```rust
use stellar_colibri::Client;
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let server = env.serve().await?;
    let network = server.network_config();
    assert_eq!(network.rpc_url(), Some(server.rpc_url()));
    assert!(network.friendbot_url().is_some());
    assert!(network.horizon_url().is_none());
    let backend = Client::new(network)?;
    assert_eq!(backend.rpc().latest_ledger().await?.sequence, 1);
    env.close_ledger()?;
    assert_eq!(backend.rpc().latest_ledger().await?.sequence, 2);
    server.shutdown().await;
    Ok(())
}
```

`serve()` asks the OS for an available port. `serve_on(port)` selects a port. Both bind to `127.0.0.1`. The configuration carries the standalone passphrase and HTTP endpoints. Use `server.rpc_url()` if a service accepts only the RPC endpoint. Give any signer the matching passphrase from `server.network_config()`. The service provides Friendbot and omits Horizon. A regular HTTP client builds time bounds from its own system clock. Start near wall time or set matching explicit bounds after moving the virtual clock far ahead. The in-process client uses ledger time for its transaction builder and submission timeout.

The [backend example](../../examples/environment/server.rs) signs and pays through the loopback URL, then inspects the resulting balance through the direct handle. Keep the server alive until all requests finish. `shutdown().await` closes the server, and dropping the guard cancels it. Use an OS-assigned port to avoid collisions between parallel tests. If a configured port is busy, handle the returned I/O error. Loopback is local to the process's network namespace.

## Check the RPC response shape

Add `serde_json` to the [test dependencies](environment.md#add-a-test-dependency). Use `rpc` for the method result and `json_rpc` when an adapter needs the protocol version, request ID and error envelope.

```rust
use serde_json::json;
use stellar_colibri_testkit::env::StellarEnv;

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::new();
    let network = env.rpc("getNetwork", json!({}))?;
    assert_eq!(network["passphrase"], env.config().passphrase);
    let response = env.json_rpc(json!({
        "jsonrpc": "2.0", "id": 17, "method": "getNetwork", "params": {}
    }))?;
    assert_eq!(response["id"], 17);
    assert_eq!(response["result"], network);
    let unknown = env.json_rpc(json!({
        "jsonrpc": "2.0", "id": 18, "method": "missingMethod"
    }))?;
    assert_eq!(unknown["error"]["code"], -32601);
    Ok(())
}
```

The server accepts a single JSON-RPC 2.0 request with named parameters at `POST /rpc`. Check the JSON `error` field even on HTTP 200. Invalid requests return `-32600`, unknown methods `-32601` and invalid parameters `-32602`. An injected transport failure propagates separately as a local I/O error or HTTP 503.

| Operation | Supported methods and inputs |
| --- | --- |
| Inspect the network | `getHealth`, `getNetwork`, `getVersionInfo`, `getLatestLedger` and `getFeeStats` with `{}` |
| Read entries | `getLedgerEntries` with `keys` holding 1 to 200 base64 XDR `LedgerKey` values |
| Preview or submit | `simulateTransaction` or `sendTransaction` with `transaction` holding a base64 XDR envelope |
| Find a receipt | `getTransaction` with a hexadecimal `hash` |
| Read pages | `getTransactions`, `getLedgers` and `getEvents` with an initial height or cursor. See [history](environment-history.md). |
| Fund a test account | `GET` or `POST /friendbot?addr=G…`. The HTTP `getNetwork` result includes the Friendbot URL. |

Missing or expired entries are omitted. Match results by `key` instead of array position. The returned `xdr` encodes `LedgerEntryData`. To rebuild a full entry also read `extXdr` and `lastModifiedLedgerSeq`. For contract storage preserve `liveUntilLedgerSeq` as well. [Direct fixture writes](environment-accounts.md) can prepare this data without producing events.

The server returns 404 for Horizon routes and 405 for an unsupported HTTP method on a known endpoint. Use [Quickstart](quickstart.md) when a required external service is absent.

## Run the same ledger in TypeScript

Install the locally built package as described in the [TypeScript guide](../../stellar-colibri-testkit/typescript/README.md). The Node-compatible server loads the bundled Wasm. Its consumer does not need Deno or a custom HTTP handler.

```text
import { startStellarEnv } from "stellar-colibri-env/server"

const local = await startStellarEnv({ preset: "testnet" })
try {
  const { rpcUrl, networkPassphrase } = local.networkConfig
  console.log(rpcUrl, networkPassphrase)
  local.env.advanceLedgers(3)
} finally {
  await local.close()
}
```

Pass `createNetwork: NetworkConfig.CustomNet` to receive a Colibri TypeScript network object. Use `port` to request a fixed port or omit it for automatic allocation. [The Node lesson](../../examples/environment/server.mts) runs a client against the server and a restored snapshot. [The offline payment](../../examples/environment/payment.ts) signs an envelope and confirms only a fork. The portable module exposes `StellarEnv.create` and `StellarEnv.restore` without loading Node's HTTP library. Use `bigint` for balances and time deltas.

The package in these examples is the output of `make env-package` in this repository. See the [TypeScript API and build requirements](../../stellar-colibri-testkit/typescript/README.md) before importing it. The portable entry point can drive the ledger without opening a port. The server entry point needs a Node-compatible runtime. Neither path requires a Deno-specific handler.

## Reference and examples

[Server example](../../examples/environment/server.rs) · [HTTP and RPC transport](transport.md) · [Node payment](../../examples/environment/colibri.mts)

[Advance time, close ledgers and run a timer](environment-time.md) · [Recover a submission after a lost response](environment-recovery.md) · [Page through receipts, ledgers and events](environment-history.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
