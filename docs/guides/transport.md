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

```rust
use stellar_colibri::{Client, NetworkConfig, http::{HttpClient, Transport},
                      rpc::{RpcClient, RpcTransport}};

fn inject(net: NetworkConfig, rpc: impl RpcTransport + 'static,
          http: impl Transport + 'static) -> Client {
    Client::with_clients(net, RpcClient::with_transport(rpc), HttpClient::with_transport(http))
}
```

Use `Client::new` for the shared default HTTP pool. When injecting clients you own endpoint selection, timeout policy and network consistency. Inject both to keep discovery and funding requests inside a fixture. A timeout after sending a transaction requires [reconciliation](errors.md).

## Reference and examples

[`stellar_colibri::rpc`](../reference/runtime/rpc.md) · [`stellar_colibri::http`](../reference/runtime/http.md)

[Authenticate a Stellar account](../../examples/webauth/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
