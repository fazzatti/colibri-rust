# Connect a client and fund a test account

A `Client` ties a network passphrase to RPC and service transports. Clone it for workers that share the same network. Constructing a client validates its RPC endpoint. Reading a ledger exercises the connection.

## Fund a disposable account on Testnet

This program makes real Testnet requests. The signer exists in memory for the duration of the program. A public key alone cannot authorize later payments.

```no_run
use stellar_colibri::{Client, LocalSigner, NetworkConfig, Result};

#[tokio::main]
async fn main() -> Result<()> {
    let client = Client::new(NetworkConfig::testnet())?;
    let owner = LocalSigner::generate_random();
    client.fund(&owner.public_key()).await?;
    let ledger = client.rpc().latest_ledger().await?;
    println!("{} is funded by ledger {}", owner.public_key(), ledger.sequence);
    Ok(())
}
```

`fund` asks Friendbot to fund the address and waits for RPC visibility. If polling fails, check [current state](ledger.md) before requesting again. Use `client.friendbot()?` for direct control over the funding service.

## Choose endpoints

| Constructor | Supplied services | When to use it |
| --- | --- | --- |
| `testnet()` | RPC, Horizon and Friendbot | Shared testing |
| `futurenet()` | RPC, Horizon and Friendbot | A deployment on Futurenet |
| `mainnet()` | RPC and Horizon | Existing funded accounts on the public network |
| `custom(passphrase)` | None | A private network with known settings |

Use `with_endpoints` to replace selected preset values. The individual setters fill empty slots once. Setting one twice yields `NET_002`. `require_rpc_url` turns a missing endpoint into a configuration error. Plain HTTP is disabled unless explicitly allowed.

```rust
use stellar_colibri::{NetworkConfig, Result};

fn main() -> Result<()> {
    let mut net = NetworkConfig::custom("Isolated development network");
    net.set_allow_http(true)?;
    net.set_rpc_url("http://127.0.0.1:8000/rpc")?;
    assert_eq!(net.require_rpc_url()?.port(), Some(8000));
    assert!(net.friendbot_url().is_none());
    Ok(())
}
```

The custom settings above demonstrate URL validation only. For a managed container use its [reported configuration](quickstart.md). Changing a URL does not change the passphrase used to sign.

## Reference and examples

[`stellar_colibri::client`](../reference/runtime/client.md) · [`stellar_colibri::network`](../reference/runtime/network.md) · [`stellar_colibri::friendbot`](../reference/runtime/friendbot.md)

[Send a native payment](../../examples/getting-started/native-payment/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
