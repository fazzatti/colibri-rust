# Use RPC directly or inject a transport

Use `client.rpc().health().await?` to check readiness and `latest_ledger` for the current sequence. When a server adds a method, `call::<T>` lets you supply its JSON parameters and a deserializable response type. Use `client.http()` for services outside JSON-RPC.

## Replace RPC in an offline test

The transport sits **below** the typed method. Return the result object the method expects, without a JSON-RPC wrapper. This test exercises the SDK’s response decoder and makes no HTTP call.

```rust
use serde_json::{Value, json};
use stellar_colibri::{Result, async_trait, rpc::{RpcClient, RpcTransport}};

struct Fixture;

#[async_trait]
impl RpcTransport for Fixture {
    async fn request(&self, method: &str, _: Value) -> Result<Value> {
        assert_eq!(method, "getLatestLedger");
        Ok(json!({"sequence": 73}))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let rpc = RpcClient::with_transport(Fixture);
    let tip = rpc.latest_ledger().await?;
    assert_eq!(tip.sequence, 73);
    assert_eq!(tip.id, None);
    Ok(())
}
```

A missing optional field stays `None`. A response missing the required `sequence` fails decoding. Exercise both cases when testing a provider adapter.

An RPC transport can override `unix_seconds()` to supply the clock used by the transaction builder and submission timeout. The default remains system Unix time. The [in-memory environment](environment.md) implements this method and supplies both transports. HTTP clients built separately keep their own clock.

## Replace both transports

To see the boundary in action, add the [in-memory testkit](environment.md#add-a-test-dependency). This client reads the tip over RPC and funds a test account through the separate HTTP transport. Both requests reach the same ledger.

```rust
use stellar_colibri::{Client, NetworkConfig, http::{HttpClient, Transport},
                      rpc::{RpcClient, RpcTransport}};

fn inject(net: NetworkConfig, rpc: impl RpcTransport + 'static,
          http: impl Transport + 'static) -> Client {
    Client::with_clients(net, RpcClient::with_transport(rpc), HttpClient::with_transport(http))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use stellar_colibri::LocalSigner;
    use stellar_colibri_testkit::env::StellarEnv;

    let env = StellarEnv::new();
    let client = inject(env.client().network().clone(), env.clone(), env.clone());
    let key = LocalSigner::from_seed([1; 32]).public_key();
    assert_eq!(client.rpc().latest_ledger().await?.sequence, 1);
    assert!(env.balance(&key).is_none());
    client.fund(&key).await?;
    assert!(env.balance(&key).is_some());
    Ok(())
}
```

For the standard local setup, `env.client()` already wires these transports together. The explicit constructor is useful when the test needs to replace only one adapter.

Use `Client::new` for the shared default HTTP pool. When injecting clients you own endpoint selection, timeout policy and network consistency. Inject both to keep discovery and funding requests inside a fixture. A timeout after sending a transaction requires [reconciliation](errors.md).

## Check decoding and a provider-specific method

Use a fixture when you need a specific malformed response. Use [the in-memory RPC](environment-rpc.md) for a stateful sequence of requests. This fixture serves a made-up provider extension locally and deliberately omits the required sequence from the standard response.

```rust
use serde_json::{Value, json};
use stellar_colibri::{Result, async_trait, rpc::{RpcClient, RpcTransport}};

struct Provider;

#[async_trait]
impl RpcTransport for Provider {
    async fn request(&self, method: &str, params: Value) -> Result<Value> {
        match method {
            "getLatestLedger" => Ok(json!({"id": "missing-sequence"})),
            "exampleLedgerNumbers" => {
                assert_eq!(params["from"], 72);
                Ok(json!([72, 73]))
            }
            _ => panic!("unexpected request {method}"),
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let rpc = RpcClient::with_transport(Provider);
    assert!(rpc.latest_ledger().await.is_err());
    let numbers: Vec<u32> = rpc.call("exampleLedgerNumbers", json!({"from": 72})).await?;
    assert_eq!(numbers, [72, 73]);
    Ok(())
}
```

`request` returns a JSON value. `call` decodes that value as the requested Rust type. An HTTP success alone does not establish that decoding will succeed. When adding a provider extension, test the required fields, omitted optional fields and unexpected field types separately.

## Decide where retries belong

For a read, retry a transient transport failure with a deadline. Keep the same query and cursor. For a submission, preserve the signed envelope and its network hash before dispatch. If the response disappears, resolve the original hash before considering another write. The [lost-response exercise](environment-recovery.md) distinguishes a failed dispatch from a committed transaction whose reply disappeared.

If your test unexpectedly reaches a network, check every client created by the application. A second `Client::new` uses its own transport. Inject the client or pass a real loopback network configuration through the same constructor path.

## Reference and examples

[`stellar_colibri::rpc`](../reference/runtime/rpc.md) · [`stellar_colibri::http`](../reference/runtime/http.md)

[Authenticate a Stellar account](../../examples/webauth/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
