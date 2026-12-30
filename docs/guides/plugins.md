# Sponsor fees, require memos and lease channels

Use a plugin for policy that should follow every call made through a handle. Configure it before starting the transaction. Use [stage hooks](pipelines.md) for one specific transformation.

## Check routing memos and sponsor fees

Use [the testkit](environment.md#add-a-test-dependency) to submit through a handle with both plugins. A destination without a memo requirement passes SEP-29. The resulting envelope carries the fee sponsor outside the original payment.

```rust
use stellar_colibri::{Client, LocalSigner, StellarAsset,
                      plugins::{FeeBumpConfig, FeeBumpPlugin, Sep29Plugin}};

fn sponsored_xlm(client: &Client, sponsor: &LocalSigner) -> StellarAsset {
    let fees = FeeBumpConfig::new(sponsor.public_key(), 200, sponsor.clone());
    client.native_xlm()
        .with_plugin(Sep29Plugin)
        .with_plugin(FeeBumpPlugin::new(fees))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use stellar_colibri::{TransactionConfig, xdr::TransactionEnvelope};
    use stellar_colibri_testkit::env::StellarEnv;

    let env = StellarEnv::new();
    let sponsor = LocalSigner::from_seed([1; 32]);
    let payer = LocalSigner::from_seed([2; 32]);
    let payee = LocalSigner::from_seed([3; 32]).public_key();
    for id in [sponsor.public_key(), payer.public_key(), payee.clone()] {
        env.fund(&id)?;
    }
    let asset = sponsored_xlm(&env.client(), &sponsor);
    let payment = TransactionConfig::signed_by(&payer).timeout(60);
    let paid = asset.transfer(payee, "1", payment).await?;
    assert!(matches!(paid.submission.response.envelope_xdr, TransactionEnvelope::TxFeeBump(_)));
    Ok(())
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

## Verify who paid

Use [the testkit](environment.md#add-a-test-dependency) to separate the transfer amount from the sponsor's charge. The sponsor signs the fee-bump envelope. The sender still signs the inner transaction.

```rust
use stellar_colibri::{LocalSigner, TransactionConfig, plugins::FeeBumpPlugin,
    xdr::TransactionEnvelope};
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let sender = LocalSigner::from_seed([1; 32]);
    let sponsor = LocalSigner::from_seed([2; 32]);
    let payee = LocalSigner::from_seed([3; 32]).public_key();
    let sent = env.fund(&sender.public_key())?.balance;
    let fees = env.fund(&sponsor.public_key())?.balance;
    env.fund(&payee)?;
    let token = env.client().native_xlm()
        .with_plugin(FeeBumpPlugin::signed_by(&sponsor, 1_000));
    let tx = TransactionConfig::signed_by(&sender).timeout(60);
    let result = token.transfer(payee, "1", tx).await?;
    let TransactionEnvelope::TxFeeBump(outer) = &result.submission.response.envelope_xdr
        else { return Err("Missing sponsorship".into()) };
    assert_eq!(outer.tx.fee_source, sponsor.public_key().into());
    assert_eq!(env.balance(&sender.public_key()), Some(sent - 10_000_000));
    assert_eq!(env.balance(&sponsor.public_key()), Some(fees - result.fee_charged));
    Ok(())
}
```

If the debit lands on the wrong account, inspect the submitted envelope and the specific handle used for the transfer. Attaching a plugin to an asset handle does not alter another handle built independently from the client. A fee sponsor also does not cover the recipient's minimum balance or trustline reserve.

## Check when a channel is returned

```rust
use stellar_colibri::{LocalSigner, NativeAccount, Result, plugins::channel::ChannelPool};

#[tokio::main]
async fn main() -> Result<()> {
    let channel = NativeAccount::from_master_signer(LocalSigner::generate_random())?;
    let pool = ChannelPool::new([channel]);
    let first = pool.acquire(41).await?;
    let id = first.channel().address().clone();
    assert_eq!(pool.stats().active, 1);
    drop(first);
    assert_eq!(pool.stats().active, 0);
    let next = pool.acquire(42).await?;
    assert_eq!(next.channel().address(), &id);
    Ok(())
}
```

This test covers local lease ownership. For real submissions, register funded channel accounts with the right signers. Assign distinct run IDs to independent work. `concurrency` limits active leases and `max_pending` includes both active and waiting runs. A run holding the last lease cannot wait for another independent lease to become available unless the first can be released concurrently.

## Reference and examples

[`stellar_colibri::plugins`](../reference/runtime/plugins.md) · [`stellar_colibri::plugins::channel`](../reference/runtime/plugins-channel.md)

[Sponsor a payment fee](../../examples/fee-bump/README.md) · [Submit concurrently with channel accounts](../../examples/channel-accounts/README.md) · [Respect a recipient’s memo requirement](../../examples/memo-required/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
