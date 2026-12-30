# Claimable balances and sponsored reserves

A claimable balance separates funding from collection. Choose the claimants and the times when **each** may claim. Ledger close time governs eligibility. Arrange a return path explicitly if the recipient may miss the window.

## Divide time between two claimants

Use test account IDs and a fixed Unix timestamp to construct both halves of the window offline. Inspect the predicates in the XDR before putting them in a transaction.

```rust
use std::time::{Duration, UNIX_EPOCH};
use stellar_colibri::{AccountId, Result, claimable_balance as cb, xdr::Claimant};

fn claimants(recipient: AccountId, refund: AccountId, cutoff: u64) -> Result<Vec<Claimant>> {
    let boundary = UNIX_EPOCH + Duration::from_secs(cutoff);
    Ok(vec![
        cb::claimant(recipient, cb::before(boundary)?)?,
        cb::claimant(refund, cb::at_or_after(boundary)?)?,
    ])
}

fn main() -> Result<()> {
    use stellar_colibri::{LocalSigner, xdr::ClaimPredicate};

    let payee = LocalSigner::from_seed([1; 32]).public_key();
    let sender = LocalSigner::from_seed([2; 32]).public_key();
    let parties = claimants(payee, sender, 1_700_000_060)?;
    let Claimant::ClaimantTypeV0(first) = &parties[0];
    let Claimant::ClaimantTypeV0(second) = &parties[1];
    assert_eq!(first.predicate, ClaimPredicate::BeforeAbsoluteTime(1_700_000_060));
    assert_eq!(second.predicate, ClaimPredicate::Not(Some(Box::new(first.predicate.clone()))));
    Ok(())
}
```

At the cutoff only the refund claimant qualifies. `between` uses an inclusive start and exclusive end. `before_relative_time` counts seconds from creation. Use `all_of` or `any_of` to combine nonempty lists within the nesting limit. Pass the result to `StellarAsset::create_claimable_balance`, keep the resulting ID, then use `claim` with an eligible source. Another claimant may already have spent the balance.

## Sponsor a reserve

The issuer below is also the sponsor. Building the batch locally lets a wallet check the instruction order and the effective source of the trustline before it requests signatures.

```rust
use stellar_colibri::{AccountId, wrap_sponsorship, xdr::Operation};

fn sponsor(holder: AccountId, payer: AccountId, change_trust: Operation) -> Vec<Operation> {
    wrap_sponsorship(payer, holder, [change_trust])
}

fn main() -> stellar_colibri::Result<()> {
    use stellar_colibri::{Client, LocalSigner, NetworkConfig, asset::issued_asset, xdr::OperationBody};

    let payer = LocalSigner::from_seed([1; 32]).public_key();
    let holder = LocalSigner::from_seed([2; 32]).public_key();
    let client = Client::new(NetworkConfig::testnet())?;
    let asset = client.asset(issued_asset("DEMO", payer.clone())?);
    let trust = asset.change_trust_operation("1000", Some(holder.clone().into()))?;
    let ops = sponsor(holder.clone(), payer, trust);
    assert_eq!(ops.len(), 3);
    assert!(matches!(ops[0].body, OperationBody::BeginSponsoringFutureReserves(_)));
    assert_eq!(ops[1].source_account, Some(holder.into()));
    assert!(matches!(ops[2].body, OperationBody::EndSponsoringFutureReserves));
    Ok(())
}
```

The helper encloses the operations in begin and end sponsorship operations. Build the trustline operation with the holder as its effective source and include the required signers for both accounts. Submit the ordered batch together. Sponsorship covers ledger reserves. For transaction fees use the [fee bump plugin](plugins.md).

## Test who can collect at the cutoff

Use the [in-memory testkit](environment.md#add-a-test-dependency) to replay the same balance immediately before and exactly at a deadline. This example uses an absolute cutoff and a five-second close interval. Both claims start from the same snapshot of the funded balance.

```rust
use stellar_colibri::{
    LocalSigner, TransactionConfig, ledger::keys, predicates,
    xdr::{CreateClaimableBalanceResult, LedgerKey, OperationResultTr}
};
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::with_config(EnvConfig {
        timestamp: 1_700_000_000,
        close_seconds: 5,
        ..Default::default()
    })?;
    let sender = LocalSigner::from_seed([1; 32]);
    let recipient = LocalSigner::from_seed([2; 32]);
    env.fund(&sender.public_key())?;
    env.fund(&recipient.public_key())?;
    let cutoff = 1_700_000_060_u64;
    let early = predicates::before_absolute_time(cutoff)?;
    let parties = vec![
        predicates::claimant(recipient.public_key(), early.clone())?,
        predicates::claimant(sender.public_key(), predicates::not(early)?)?,
    ];
    let send = TransactionConfig::signed_by(&sender).timeout(120);
    let result = env.client().native_xlm()
        .create_claimable_balance("1", parties, send).await?;
    let OperationResultTr::CreateClaimableBalance(
        CreateClaimableBalanceResult::Success(id)
    ) = &result.operations[0].result else {
        return Err("Missing claimable balance ID".into());
    };
    let key = LedgerKey::ClaimableBalance(keys::claimable_balance(id));
    for (when, who) in [(cutoff - 1, &recipient), (cutoff, &sender)] {
        let branch = env.fork();
        let now = branch.header().scp_value.close_time.0;
        let step = u64::from(branch.config().close_seconds);
        branch.advance_time(when - now - step)?;
        let op = predicates::claim(id.clone(), who.public_key());
        let claim = TransactionConfig::signed_by(who).timeout(60).operation(op);
        branch.client().classic(claim).await?;
        assert_eq!(branch.header().scp_value.close_time.0, when);
        assert!(branch.entry(&key).is_none());
    }
    assert!(env.entry(&key).is_some());
    Ok(())
}
```

The close itself adds five seconds. Setting the clock directly to the cutoff before submitting would test a later instant. The first branch claims at 59 seconds, the refund branch at 60 seconds. Both consume their own copy of the entry. The parent keeps the original available for another case.

In a real application, decide which signer and predicate apply at **inclusion**. If the claim fails, query the balance ID before retrying. It may have been collected by another eligible claimant. For a credit asset, check trustline capacity and authorization too.

## Check the sponsor separately

Sponsoring an entry's reserve and paying a transaction fee are separate choices. In the [sponsored trustline example](../../examples/reserve-sponsorship/sponsored-trustline.rs) the sponsor authorizes the beginning of sponsorship, the holder owns the trustline and the holder ends sponsorship. Both signatures are necessary. Keep the wrapped operations together so a failure cannot leave an incomplete sponsorship sequence.

After inclusion inspect the holder's trustline and the account reserve counters on each side. If you need a different account to pay only the inclusion fee, use a [fee-bump plugin](plugins.md).

## Reference and examples

[`stellar_colibri::claimable_balance`](../reference/runtime/claimable-balance.md) · [`stellar_colibri::sponsorship`](../reference/runtime/sponsorship.md)

[Use a claimable balance](../../examples/claimable-balance/README.md) · [Sponsor a trustline reserve](../../examples/reserve-sponsorship/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
