# Claimable balances and sponsored reserves

A claimable balance separates funding from collection. Choose the claimants and the times when **each** may claim. Ledger close time governs eligibility. Arrange a return path explicitly if the recipient may miss the window.

## Divide time between two claimants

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
```

At the cutoff only the refund claimant qualifies. `between` uses an inclusive start and exclusive end. `before_relative_time` counts seconds from creation. Use `all_of` or `any_of` to combine nonempty lists within the nesting limit. Pass the result to `StellarAsset::create_claimable_balance`, keep the resulting ID, then use `claim` with an eligible source. Another claimant may already have spent the balance.

## Sponsor a reserve

```rust
use stellar_colibri::{AccountId, wrap_sponsorship, xdr::Operation};

fn sponsor(holder: AccountId, payer: AccountId, change_trust: Operation) -> Vec<Operation> {
    wrap_sponsorship(payer, holder, [change_trust])
}
```

The helper encloses the operations in begin and end sponsorship operations. Build the trustline operation with the holder as its effective source and include the required signers for both accounts. Submit the ordered batch together. Sponsorship covers ledger reserves. For transaction fees use the [fee bump plugin](plugins.md).

## Reference and examples

[`stellar_colibri::claimable_balance`](../reference/runtime/claimable-balance.md) · [`stellar_colibri::sponsorship`](../reference/runtime/sponsorship.md)

[Use a claimable balance](../../examples/claimable-balance/README.md) · [Sponsor a trustline reserve](../../examples/reserve-sponsorship/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
