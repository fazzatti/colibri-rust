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

## Place and cancel an offer in a fresh order book

Use [a local test environment](environment.md#add-a-test-dependency) with a new issuer. The book has no counteroffer, so the order rests at its original size. The code obtains the identifier from the operation result before reading the stored terms.

```rust
use stellar_colibri::{
    Asset, LocalSigner, TransactionConfig, asset::issued_asset,
    xdr::{ManageOfferSuccessResultOffer, ManageSellOfferResult, OperationResultTr}
};
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let client = env.client();
    let issuer = LocalSigner::from_seed([1; 32]);
    let seller = LocalSigner::from_seed([2; 32]);
    env.fund(&issuer.public_key())?;
    env.fund(&seller.public_key())?;
    let asset = issued_asset("DEMO", issuer.public_key())?;
    let credit = client.asset(asset.clone());
    let order = || TransactionConfig::signed_by(&seller).timeout(60);
    credit.change_trust("100", order()).await?;
    credit.mint(seller.public_key(), "25",
        TransactionConfig::signed_by(&issuer).timeout(60)).await?;

    let book = client.sdex();
    let result = book.sell(asset, "10", Asset::Native, "1.25", order()).await?;
    let OperationResultTr::ManageSellOffer(ManageSellOfferResult::Success(effect)) =
        &result.operations[0].result else { return Err("Offer failed".into()) };
    let ManageOfferSuccessResultOffer::Created(created) = &effect.offer else {
        return Err("Expected a resting offer in the empty book".into());
    };
    let id = created.offer_id;
    let offer = book.get_offer(&seller.public_key(), id).await?.ok_or("Offer gone")?;
    assert_eq!(offer.amount, 100_000_000);
    assert_eq!((offer.price.n, offer.price.d), (5, 4));
    book.cancel_offer(&seller.public_key(), id, order()).await?;
    assert!(book.get_offer(&seller.public_key(), id).await?.is_none());
    Ok(())
}
```

A live book can partially or fully cross the order. Inspect the effect and the remaining amount instead of assuming the original quantity is outstanding. If a cancellation times out, reconcile the transaction and look up the offer before issuing another command.

## Set a bound on a routed payment

A customer wants to pay 2 XLM for a credit asset. A seller is offering 10 DEMO at 2 XLM per DEMO. Both the seller and recipient need a trustline. A **strict send** fixes the input and sets a minimum output. A **strict receive** fixes the output and sets a maximum input. Bounds belong in the signed operation because a quote can change before inclusion.

This [testkit](environment.md#add-a-test-dependency) program builds the order once. It forks the same book to compare asking for the exact available amount and asking for one more unit. The offer itself can convert both assets directly, so the path of intermediate assets is empty.

```rust
use stellar_colibri::{
    LocalSigner, TransactionConfig, asset::issued_asset, transaction::TransactionBuilder,
};
use stellar_colibri_testkit::env::{StellarEnv, xdr::*};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let issuer = LocalSigner::from_seed([1; 32]);
    let seller = LocalSigner::from_seed([2; 32]);
    let customer = LocalSigner::from_seed([3; 32]);
    let recipient = LocalSigner::from_seed([4; 32]);
    let tx = |key: &LocalSigner| TransactionConfig::signed_by(key).timeout(60);
    for account in [&issuer, &seller, &customer, &recipient] {
        env.fund(&account.public_key())?;
    }
    let demo = issued_asset("DEMO", issuer.public_key())?;
    let token = env.client().asset(demo.clone());
    for holder in [&seller, &recipient] {
        token.change_trust("100", tx(holder)).await?;
    }
    token.mint(seller.public_key(), "10", tx(&issuer)).await?;
    env.client().sdex().sell(demo.clone(), "10", Asset::Native, "2", tx(&seller)).await?;

    let source = env.fund(&customer.public_key())?;
    for (minimum, expected) in [(10_000_000, 10_000_000), (10_000_001, 0)] {
        let branch = env.fork();
        let payment = PathPaymentStrictSendOp {
            send_asset: Asset::Native,
            send_amount: 20_000_000,
            destination: recipient.public_key().into(),
            dest_asset: demo.clone(),
            dest_min: minimum,
            path: Default::default(),
        };
        let operation = Operation {
            source_account: None,
            body: OperationBody::PathPaymentStrictSend(payment),
        };
        let draft = TransactionBuilder::new(customer.public_key())
            .sequence(source.seq_num.0).timeout(60).operation(operation)
            .build_at(branch.header().scp_value.close_time.0)?;
        let envelope = customer.sign_envelope(&draft, &branch.config().passphrase)?;
        let receipt = branch.execute(envelope)?;
        assert_eq!(receipt.is_success(), expected > 0);
        if expected == 0 {
            let TransactionResultResult::TxFailed(results) = receipt.result.result
                else { return Err("Expected an included failure".into()) };
            assert!(matches!(results[0], OperationResult::OpInner(
                OperationResultTr::PathPaymentStrictSend(PathPaymentStrictSendResult::UnderDestmin)
            )));
        }
        let after = branch.client().asset(demo.clone());
        assert_eq!(after.balance(&recipient.public_key()).await?, expected);
        assert_eq!(after.balance(&seller.public_key()).await?, 100_000_000 - expected);
    }
    assert_eq!(token.balance(&recipient.public_key()).await?, 0);
    Ok(())
}
```

The input amount is in stroops. The output bound uses DEMO's smallest units. In the first branch the recipient gets 1 DEMO. In the second branch `UnderDestmin` rolls back the trade. As with [other included failures](environment-classic.md#check-atomic-rollback), check the source sequence and fee separately.

For a route through an intermediate asset, run the [multi-hop case](../../stellar-colibri-testkit/tests/unit/markets.rs) from the repository root. It prices XLM through USD into EUR and checks both `UnderDestmin` and `OverSendmax`.

```sh
cargo test --locked -p stellar-colibri-testkit --features env --lib env::tests::markets::paths_match_books_and_preserve_atomicity_across_hops -- --exact
```

## Check pool identity before quoting

```rust
use stellar_colibri::{Asset, Client, LocalSigner, NetworkConfig, Result, asset::issued_asset};

fn main() -> Result<()> {
    let client = Client::new(NetworkConfig::testnet())?;
    let token = issued_asset("DEMO", LocalSigner::from_seed([3; 32]).public_key())?;
    let left = client.liquidity_pool(token.clone(), Asset::Native)?;
    let right = client.liquidity_pool(Asset::Native, token.clone())?;
    assert_eq!(left.pool_id(), right.pool_id());
    assert_eq!(left.asset_a(), right.asset_a());
    let _bounds = left.price_bounds(&token, &Asset::Native, "1.9", "2.1")?;
    assert!(client.liquidity_pool(token.clone(), token).is_err());
    Ok(())
}
```

Swapping the constructor arguments preserves the pool. Quote direction still matters. Pass the pair used for the displayed price to `price_bounds`. In [the deposit and withdrawal lesson](../../examples/liquidity-pool/deposit-and-withdraw.rs) the provider opens a share trustline, specifies maximum deposits by asset, reads the resulting position and sets minimum acceptable returns for redemption.

## Reference and examples

[`stellar_colibri::markets`](../reference/runtime/markets.md)

[Work with Stellar offers](../../examples/sdex/README.md) · [Deposit into a constant-product pool](../../examples/liquidity-pool/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
