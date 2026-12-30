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

## Replace a provider while keeping the signing domain

A provider URL determines where a request goes. A passphrase determines the network ID used in signatures. If an operator changes the provider, preserve the network identity and confirm that the new endpoint reports the intended passphrase before sending.

```rust
use stellar_colibri::{NetworkConfig, network::Endpoints};

fn main() {
    let testnet = NetworkConfig::testnet();
    let alternate = testnet.clone().with_endpoints(Endpoints {
        rpc_url: Some("https://rpc.example.org/stellar".into()),
        ..Default::default()
    });
    assert_eq!(testnet.network_id(), alternate.network_id());
    assert_eq!(testnet.friendbot_url(), alternate.friendbot_url());
    assert_ne!(testnet.rpc_url(), alternate.rpc_url());
    assert_ne!(alternate.network_id(), NetworkConfig::mainnet().network_id());
}
```

The example URL is illustrative. No request is made. Keep HTTPS for remote providers. Do not print private provider URLs containing access tokens. Use the ordinary RPC for recent state and an archive endpoint with the necessary retention when resuming older history.

## Verify the configuration a backend receives

This check needs [the testkit's `env` feature](environment.md#add-a-test-dependency). The same comparison works against your configured service. It opens a temporary loopback listener, obtains the normal client configuration, then checks the advertised signing domain before creating an account.

```rust
use stellar_colibri::{Client, LocalSigner};
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let server = env.serve().await?;
    let client = Client::new(server.network_config())?;
    let advertised = client.rpc().network().await?;
    assert_eq!(advertised.passphrase, client.network().passphrase());
    let account = LocalSigner::generate_random().public_key();
    client.fund(&account).await?;
    assert_eq!(env.balance(&account), Some(env.config().funding));
    server.shutdown().await;
    Ok(())
}
```

Stop before signing on a passphrase mismatch. A missing Friendbot URL is expected on Mainnet. Never use test seeds there. For a local connection failure check the server guard and loopback port. For a Testnet funding timeout, look up the account first and avoid creating another identity until you know which account was funded.

## Reference and examples

[`stellar_colibri::client`](../reference/runtime/client.md) · [`stellar_colibri::network`](../reference/runtime/network.md) · [`stellar_colibri::friendbot`](../reference/runtime/friendbot.md)

[Send a native payment](../../examples/getting-started/native-payment/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
