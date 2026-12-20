# Offers, exact prices and liquidity pools

Write down the price direction before constructing an order. If selling one unit of A must return at least 1.25 units of B, the minimum quote is 5 B for every 4 A.

```rust
use stellar_colibri::{Result, StellarPrice};

fn main() -> Result<()> {
    let quote = StellarPrice::from_decimal("1.25")?;
    assert_eq!(quote.ratio(), (5, 4));
    assert!(StellarPrice::new(1, 0).is_err());
    Ok(())
}
```

Use `new(n, d)` for an exact fraction or `from_amounts` when you have the two quantities. Components must fit the protocol’s signed 32-bit price fields. Preserve the fraction for later comparisons.

## Choose an order

```no_run
use stellar_colibri::{Asset, Client, Result, Sdex, StellarPrice, TransactionConfig};

async fn place(client: Client, a: Asset, b: Asset, config: TransactionConfig) -> Result<()> {
    let market = Sdex::new(client);
    let outcome = market.sell(a, "10", b, StellarPrice::new(5, 4)?, config).await?;
    println!("Confirmed in ledger {}", outcome.submission.ledger);
    Ok(())
}
```

`sell` takes a minimum received per unit sold. `buy` takes a maximum spent per unit bought. `passive_sell` avoids crossing at equality. An order can fill immediately. Check the confirmed result and `get_offer` before calling `update_sell`, `update_buy` or `cancel_offer`. A missing open offer alone cannot tell you how it closed.

## Use a liquidity pool

`NativeLiquidityPool::new` selects a canonical pair. Read `asset_a` and `asset_b` before using positional amounts. Prepare the pool-share trustline, build `price_bounds` for the intended base and quote, then supply maximum deposits. `deposit_by_asset` associates each amount with its asset explicitly. Withdrawals take a share amount and two minimum outputs. Recheck the pool after a rejected bound.

## Reference and examples

[`stellar_colibri::markets`](../reference/runtime/markets.md)

[Work with Stellar offers](../../examples/sdex/README.md) · [Deposit into a constant-product pool](../../examples/liquidity-pool/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
