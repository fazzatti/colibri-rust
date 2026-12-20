use super::*;
use ManageOfferSuccessResultOffer::{Created, Deleted, Updated};
use stellar_colibri::{
    ClassicOutcome, NativeAccount, asset::change_trust_asset, markets::PoolPriceBounds,
    plugins::ChannelAccountsPlugin,
};
async fn trader(c: &Client, issuer: &LocalSigner, usd: &Asset) -> SetupResult<LocalSigner> {
    let trader = LocalSigner::generate_random();
    let create = op(OperationBody::CreateAccount(CreateAccountOp {
        destination: trader.public_key(),
        starting_balance: 10_000_000_000,
    }));
    let line = Operation {
        source_account: Some(trader.public_key().into()),
        body: OperationBody::ChangeTrust(ChangeTrustOp {
            line: change_trust_asset(usd),
            limit: 100_000_000_000,
        }),
    };
    let payment = op(OperationBody::Payment(PaymentOp {
        destination: trader.public_key().into(),
        asset: usd.clone(),
        amount: 10_000_000_000,
    }));
    c.classic(jointly(issuer, &trader).operations([create, line, payment]))
        .await?;
    Ok(trader)
}
async fn market(c: &Client) -> SetupResult<(LocalSigner, Asset, LocalSigner)> {
    let issuer = funded(c).await?;
    let usd = issued_asset("USD", issuer.public_key())?;
    let maker = trader(c, &issuer, &usd).await?;
    Ok((issuer, usd, maker))
}
fn outcome(result: &ClassicOutcome) -> &ManageOfferSuccessResult {
    match &result.operations[0].result {
        OperationResultTr::ManageSellOffer(ManageSellOfferResult::Success(v))
        | OperationResultTr::ManageBuyOffer(ManageBuyOfferResult::Success(v))
        | OperationResultTr::CreatePassiveSellOffer(ManageSellOfferResult::Success(v)) => v,
        other => panic!("expected successful offer, received {other:?}"),
    }
}
fn created_id(result: &ClassicOutcome) -> i64 {
    let Created(value) = &outcome(result).offer else {
        panic!("expected a new standing offer")
    };
    value.offer_id
}
fn operation(result: &ClassicOutcome) -> &Operation {
    &tx::operations(&result.submission.response.envelope_xdr)[0]
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn pool_is_created_by_trust() -> TestResult {
    let c = client();
    let (_, usd, user) = market(&c).await?;
    let p = c.liquidity_pool(usd, Asset::Native)?;
    assert!(p.get_state().await.unwrap_err().is(NLP_007));
    let result = p.change_trust(Amount::MAX, signed(&user)).await?;
    assert!(matches!(
        operation(&result).body,
        OperationBody::ChangeTrust(_)
    ));
    assert_eq!(result.fee_charged, 100);
    let line = p.get_trustline(&user.public_key()).await?;
    assert_eq!(line.balance, 0);
    assert_eq!(line.asset, p.trustline_asset());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn empty_position_is_distinct_from_absent_pool_and_absent_trustline() -> TestResult {
    let c = client();
    let (issuer, usd, user) = market(&c).await?;
    let p = c.liquidity_pool(usd, Asset::Native)?;
    assert!(
        p.get_position(&user.public_key())
            .await
            .unwrap_err()
            .is(NLP_013)
    );
    p.change_trust(Amount::MAX, signed(&user)).await?;
    assert!(
        p.get_position(&issuer.public_key())
            .await
            .unwrap_err()
            .is(NLP_014)
    );
    let pos = p.get_position(&user.public_key()).await?;
    assert_eq!(pos.pool.constant_product().total_pool_shares, 0);
    assert_eq!(pos.trustline.balance, 0);
    assert!(pos.ownership.is_none());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn deposit_at_exact_a_per_b_price() -> TestResult {
    let c = client();
    let (_, usd, user) = market(&c).await?;
    let p = c.liquidity_pool(usd, Asset::Native)?;
    p.change_trust(Amount::MAX, signed(&user)).await?;
    let result = p
        .deposit(
            "100",
            "200",
            PoolPriceBounds::new("0.5", "0.5")?,
            signed(&user),
        )
        .await?;
    let OperationBody::LiquidityPoolDeposit(d) = &operation(&result).body else {
        panic!()
    };
    assert_eq!(
        (d.max_amount_a, d.max_amount_b),
        (1_000_000_000, 2_000_000_000)
    );
    assert_eq!(d.min_price, Price { n: 1, d: 2 });
    assert_eq!(d.max_price, d.min_price);
    assert_eq!(
        operation(&result).source_account,
        Some(user.public_key().into())
    );
    assert_eq!(result.fee_charged, 100);
    let state = p.get_state().await?;
    let b = state.constant_product();
    assert_eq!((b.reserve_a, b.reserve_b), (d.max_amount_a, d.max_amount_b));
    assert_eq!(b.params.fee, 30);
    assert!(
        state.observation.observed_at_ledger >= state.observation.last_modified_ledger_seq.unwrap()
    );
    assert!(b.total_pool_shares > 0);
    assert_eq!(
        p.get_trustline(&user.public_key()).await?.balance,
        b.total_pool_shares
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn labelled_deposit_then_withdraw_preserve_sources() -> TestResult {
    let c = client();
    let (issuer, usd, user) = market(&c).await?;
    let p = c.liquidity_pool(usd.clone(), Asset::Native)?;
    p.change_trust(Amount::MAX, signed(&user)).await?;
    let result = p
        .deposit_by_asset(
            &[(&usd, "20"), (&Asset::Native, "10")],
            PoolPriceBounds::new("0.5", "0.5")?,
            jointly(&issuer, &user).operation_source(user.public_key()),
        )
        .await?;
    assert_eq!(
        tx::source(&result.submission.response.envelope_xdr),
        issuer.public_key().into()
    );
    assert_eq!(
        operation(&result).source_account,
        Some(user.public_key().into())
    );
    let before = p.get_state().await?;
    let b = before.constant_product();
    assert_eq!((b.reserve_a, b.reserve_b), (100_000_000, 200_000_000));
    let r = p
        .withdraw_by_asset("1", &[(&usd, "0"), (&Asset::Native, "0")], signed(&user))
        .await?;
    let OperationBody::LiquidityPoolWithdraw(w) = &operation(&r).body else {
        panic!()
    };
    assert_eq!(w.amount, 10_000_000);
    let after = p.get_state().await?;
    let a = after.constant_product();
    assert!(a.reserve_a < b.reserve_a);
    assert!(a.reserve_b < b.reserve_b);
    assert_eq!(a.total_pool_shares, b.total_pool_shares - 10_000_000);
    assert_eq!(
        p.get_trustline(&user.public_key()).await?.balance,
        a.total_pool_shares
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn named_price_position_matches_independent_reads() -> TestResult {
    let c = client();
    let (_, usd, user) = market(&c).await?;
    let p = c.liquidity_pool(usd.clone(), Asset::Native)?;
    p.change_trust(Amount::MAX, signed(&user)).await?;
    let bounds = p.price_bounds(&Asset::Native, &usd, "2", "2")?;
    let r = p
        .deposit_by_asset(&[(&Asset::Native, "1"), (&usd, "2")], bounds, signed(&user))
        .await?;
    let OperationBody::LiquidityPoolDeposit(d) = &operation(&r).body else {
        panic!()
    };
    assert_eq!(d.min_price, Price { n: 1, d: 2 });
    assert_eq!(d.max_price, d.min_price);
    let pos = p.get_position(&user.public_key()).await?;
    let ownership = pos.ownership.unwrap();
    assert_eq!(ownership.shares, ownership.total_shares);
    assert_eq!(ownership.shares, pos.trustline.balance);
    assert_eq!(pos.pool.value, p.get_state().await?.value);
    assert!(pos.observed_at_ledger >= pos.pool.observation.last_modified_ledger_seq.unwrap());
    assert!(pos.observed_at_ledger >= pos.trustline.observation.last_modified_ledger_seq.unwrap());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn standing_sell_offer_lifecycle() -> TestResult {
    let c = client();
    let (issuer, usd, maker) = market(&c).await?;
    let dex = c.sdex();
    let seller = maker.public_key();
    let r = dex
        .create_sell_offer(
            usd.clone(),
            Asset::Native,
            "10",
            Price { n: 2, d: 1 },
            signed(&maker),
        )
        .await?;
    let id = created_id(&r);
    assert_eq!(r.fee_charged, 100);
    let item = dex.get_offer(&seller, id).await?.unwrap();
    assert_eq!(item.amount, 100_000_000);
    assert_eq!(item.price, Price { n: 2, d: 1 });
    let r = dex
        .update_sell_offer(id, usd, Asset::Native, "5", "2.5", signed(&maker))
        .await?;
    assert!(matches!(outcome(&r).offer, Updated(_)));
    assert_eq!(
        dex.get_offer(&seller, id).await?.unwrap().price,
        Price { n: 5, d: 2 }
    );
    let r = dex
        .cancel_offer(&seller, id, jointly(&issuer, &maker))
        .await?;
    assert_eq!(outcome(&r).offer, Deleted);
    assert!(dex.get_offer(&seller, id).await?.is_none());
    assert!(
        dex.cancel_offer(&seller, id, signed(&maker))
            .await
            .unwrap_err()
            .is(SDEX_006)
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn buy_limit_and_separate_source() -> TestResult {
    let c = client();
    let (issuer, usd, maker) = market(&c).await?;
    let dex = c.sdex();
    let seller = maker.public_key();
    let r = dex
        .create_buy_offer(
            Asset::Native,
            usd.clone(),
            "10",
            "2",
            jointly(&issuer, &maker).operation_source(seller.clone()),
        )
        .await?;
    let id = created_id(&r);
    let OperationBody::ManageBuyOffer(b) = &operation(&r).body else {
        panic!()
    };
    assert_eq!(b.buy_amount, 100_000_000);
    assert_eq!(b.price, Price { n: 2, d: 1 });
    assert_eq!(operation(&r).source_account, Some(seller.clone().into()));
    assert_eq!(
        dex.get_offer(&seller, id).await?.unwrap().price,
        Price { n: 1, d: 2 }
    );
    let changed = dex
        .update_buy_offer(id, Asset::Native, usd, "5", "1.5", signed(&maker))
        .await?;
    assert!(matches!(outcome(&changed).offer, Updated(_)));
    dex.cancel_offer(&seller, id, signed(&maker)).await?;
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn crossing_removes_maker_and_taker_offers() -> TestResult {
    let c = client();
    let (issuer, usd, maker) = market(&c).await?;
    let dex = c.sdex();
    let taker = trader(&c, &issuer, &usd).await?;
    let id = created_id(
        &dex.sell(usd.clone(), "10", Asset::Native, "2", signed(&maker))
            .await?,
    );
    let bought = dex
        .buy(usd, "10", Asset::Native, "2", signed(&taker))
        .await?;
    assert_eq!(outcome(&bought).offer, Deleted);
    assert_eq!(outcome(&bought).offers_claimed.len(), 1);
    assert!(dex.get_offer(&maker.public_key(), id).await?.is_none());
    let OperationBody::ManageBuyOffer(b) = &operation(&bought).body else {
        panic!()
    };
    assert_eq!(b.price, Price { n: 2, d: 1 });
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn partial_fill_retains_remainder() -> TestResult {
    let c = client();
    let (issuer, usd, maker) = market(&c).await?;
    let dex = c.sdex();
    let taker = trader(&c, &issuer, &usd).await?;
    let id = created_id(
        &dex.sell(usd.clone(), "10", Asset::Native, "1.25", signed(&maker))
            .await?,
    );
    let bought = dex
        .buy(usd, "4", Asset::Native, "1.25", signed(&taker))
        .await?;
    assert_eq!(outcome(&bought).offers_claimed.len(), 1);
    let rest = dex.get_offer(&maker.public_key(), id).await?.unwrap();
    assert_eq!(rest.amount, 60_000_000);
    assert_eq!(rest.price, Price { n: 5, d: 4 });
    dex.cancel_offer(&maker.public_key(), id, signed(&maker))
        .await?;
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn equal_passive_orders_do_not_cross() -> TestResult {
    let c = client();
    let (issuer, usd, maker) = market(&c).await?;
    let dex = c.sdex();
    let taker = trader(&c, &issuer, &usd).await?;
    let id = created_id(
        &dex.sell(usd.clone(), "10", Asset::Native, "2", signed(&maker))
            .await?,
    );
    let passive = dex
        .create_passive_sell_offer(Asset::Native, usd, "20", "0.5", signed(&taker))
        .await?;
    assert!(outcome(&passive).offers_claimed.is_empty());
    let other = created_id(&passive);
    assert!(dex.get_offer(&maker.public_key(), id).await?.is_some());
    assert!(dex.get_offer(&taker.public_key(), other).await?.is_some());
    dex.cancel_offer(&maker.public_key(), id, signed(&maker))
        .await?;
    dex.cancel_offer(&taker.public_key(), other, signed(&taker))
        .await?;
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn channel_offers_belong_to_trader() -> TestResult {
    let c = client();
    let (_, usd, maker) = market(&c).await?;
    let channel = funded(&c).await?;
    let dex = c
        .sdex()
        .with_plugin(ChannelAccountsPlugin::new([NativeAccount::from(
            channel.clone(),
        )]));
    let r = dex
        .sell(usd, "10", Asset::Native, "2", signed(&maker))
        .await?;
    assert_eq!(
        tx::source(&r.submission.response.envelope_xdr),
        channel.public_key().into()
    );
    let id = created_id(&r);
    assert_eq!(
        dex.get_offer(&maker.public_key(), id)
            .await?
            .unwrap()
            .seller_id,
        maker.public_key()
    );
    assert!(dex.get_offer(&channel.public_key(), id).await?.is_none());
    dex.cancel_offer(&maker.public_key(), id, signed(&maker))
        .await?;
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn named_updates_preserve_price_direction() -> TestResult {
    let c = client();
    let (_, usd, maker) = market(&c).await?;
    let dex = c.sdex();
    let seller = maker.public_key();
    let id = created_id(
        &dex.sell(usd.clone(), "7", Asset::Native, "2", signed(&maker))
            .await?,
    );
    let r = dex
        .update_sell(id, usd.clone(), "6", Asset::Native, "2.5", signed(&maker))
        .await?;
    assert!(matches!(outcome(&r).offer, Updated(_)));
    assert_eq!(
        dex.get_offer(&seller, id).await?.unwrap().price,
        Price { n: 5, d: 2 }
    );
    dex.cancel_offer(&seller, id, signed(&maker)).await?;
    let id = created_id(
        &dex.buy(usd.clone(), "7", Asset::Native, "2", signed(&maker))
            .await?,
    );
    let r = dex
        .update_buy(id, usd, "6", Asset::Native, "1.5", signed(&maker))
        .await?;
    let OperationBody::ManageBuyOffer(b) = &operation(&r).body else {
        panic!()
    };
    assert_eq!(b.price, Price { n: 3, d: 2 });
    assert_eq!(
        dex.get_offer(&seller, id).await?.unwrap().price,
        Price { n: 2, d: 3 }
    );
    dex.cancel_offer(&seller, id, signed(&maker)).await?;
    Ok(())
}
