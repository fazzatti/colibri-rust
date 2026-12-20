# Sponsor fees, require memos and lease channels

Use a plugin for policy that should follow every call made through a handle. Configure it before starting the transaction. Use [stage hooks](pipelines.md) for one specific transformation.

## Check routing memos and sponsor fees

```rust
use stellar_colibri::{Client, LocalSigner, StellarAsset,
                      plugins::{FeeBumpConfig, FeeBumpPlugin, Sep29Plugin}};

fn sponsored_xlm(client: &Client, sponsor: &LocalSigner) -> StellarAsset {
    let fees = FeeBumpConfig::new(sponsor.public_key(), 200, sponsor.clone());
    client.native_xlm()
        .with_plugin(Sep29Plugin)
        .with_plugin(FeeBumpPlugin::new(fees))
}
```

`Sep29Plugin` checks memo requirements before sending. Supply the recipient’s actual memo in `TransactionConfig` before signing. A missing required memo should return the caller to data entry. Use `memo_destinations` or `check_memo_on_network` for a separate preflight.

`FeeBumpPlugin` wraps a transaction with a fee source, base bid in stroops and sponsor signers. The inner transaction still needs its own signatures. Reserve sponsorship is a [different workflow](claims.md). Keep the hash of the submitted outer envelope.

## Lease a channel for concurrent work

```no_run
use stellar_colibri::{Result, plugins::channel::ChannelPool};

async fn inspect(pool: &ChannelPool, run_id: u64) -> Result<()> {
    let lease = pool.acquire(run_id).await?;
    println!("Using {}", lease.channel().address());
    drop(lease);
    Ok(())
}
```

A channel supplies a separate sequence source. Use `ChannelAccounts` to plan account management and `ChannelAccountsPlugin` for transaction integration. Configure a pool of funded channels and use distinct run IDs. Keep the lease for the whole critical section and reconcile outstanding transactions before reusing a sequence. Check `ChannelStats` and `ChannelLimits` when callers queue.

For contract failures, attach a `ContractErrorMatcher` with a map derived from the right deployed spec. Preserve the underlying simulation failure when there is no match.

## Reference and examples

[`stellar_colibri::plugins`](../reference/runtime/plugins.md) · [`stellar_colibri::plugins::channel`](../reference/runtime/plugins-channel.md)

[Sponsor a payment fee](../../examples/fee-bump/README.md) · [Submit concurrently with channel accounts](../../examples/channel-accounts/README.md) · [Respect a recipient’s memo requirement](../../examples/memo-required/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
