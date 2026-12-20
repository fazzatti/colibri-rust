use super::*;
use std::error::Error;
fn pair(client: Client) -> NativeLiquidityPool {
    client.liquidity_pool(usd(), Asset::Native).unwrap()
}
fn pool() -> NativeLiquidityPool {
    pair(client())
}
fn half() -> PoolPriceBounds {
    PoolPriceBounds::new("0.5", "0.5").unwrap()
}
fn state(shares: i64) -> LedgerEntryData {
    let p = pool();
    let ChangeTrustAsset::PoolShare(LiquidityPoolParameters::LiquidityPoolConstantProduct(params)) =
        p.pool_share_asset()
    else {
        panic!()
    };
    LedgerEntryData::LiquidityPool(LiquidityPoolEntry {
        liquidity_pool_id: p.pool_id().clone(),
        body: LiquidityPoolEntryBody::LiquidityPoolConstantProduct(
            LiquidityPoolEntryConstantProduct {
                params,
                total_pool_shares: shares,
                ..Default::default()
            },
        ),
    })
}
fn line(amount: i64) -> LedgerEntryData {
    LedgerEntryData::Trustline(TrustLineEntry {
        account_id: user().public_key(),
        asset: pool().trustline_asset(),
        balance: amount,
        ..Default::default()
    })
}

#[test]
fn reciprocal_endpoints() {
    let b = pool()
        .price_bounds(&Asset::Native, &usd(), "2", "4")
        .unwrap();
    assert_eq!(b.min_price.ratio(), (1, 4));
    assert_eq!(b.max_price.ratio(), (1, 2))
}

#[test]
fn canonical_price_pair() {
    let b = pool()
        .price_bounds(
            &usd(),
            &Asset::Native,
            Price { n: 1, d: 4 },
            Price { n: 1, d: 2 },
        )
        .unwrap();
    assert_eq!(b, PoolPriceBounds::new("0.25", "0.5").unwrap())
}

#[test]
fn equal_endpoints() {
    assert_eq!(
        pool()
            .price_bounds(&usd(), &Asset::Native, "0.5", "0.5")
            .unwrap(),
        half()
    )
}

#[test]
fn native_base_and_quote() {
    assert!(
        pool()
            .price_bounds(&Asset::Native, &Asset::Native, "1", "2")
            .unwrap_err()
            .is(NLP_011)
    )
}

#[test]
fn issued_base_and_quote() {
    assert!(
        pool()
            .price_bounds(&usd(), &usd(), "1", "2")
            .unwrap_err()
            .is(NLP_011)
    )
}

#[test]
fn unrelated_base() {
    assert!(
        pool()
            .price_bounds(
                &issued_asset("USD", user().public_key()).unwrap(),
                &usd(),
                "1",
                "2"
            )
            .unwrap_err()
            .is(NLP_011)
    )
}

#[test]
fn inverted_bounds() {
    assert!(
        pool()
            .price_bounds(&Asset::Native, &usd(), "4", "2")
            .unwrap_err()
            .is(NLP_012)
    )
}

#[test]
fn bad_minimum() {
    assert!(PoolPriceBounds::new("", "1").unwrap_err().is(PRCE_001))
}

#[test]
fn bad_maximum() {
    assert!(PoolPriceBounds::new("1", "0").unwrap_err().is(PRCE_002))
}

#[tokio::test]
async fn position_server_error() {
    let err = pair(down().client())
        .get_position(&user().public_key())
        .await
        .unwrap_err();
    assert!(err.is(NLP_015));
    assert!(err.source().is_some());
}

#[tokio::test]
async fn position_bad_key_retains_ledger_error() {
    let rpc = Rpc::new([batch([support::account(user().public_key(), 2)])]);
    assert!(
        pair(rpc.client())
            .get_position(&user().public_key())
            .await
            .unwrap_err()
            .is(LDE_010)
    )
}

#[test]
fn canonical_pool() {
    let p = pool();
    let second =
        NativeLiquidityPool::from_network(NetworkConfig::testnet(), Asset::Native, usd()).unwrap();
    assert_eq!(p.asset_a(), &Asset::Native);
    assert_eq!(p.asset_b(), &usd());
    assert_eq!(p.pool_id(), second.pool_id());
    assert_eq!(
        p.trustline_asset(),
        TrustLineAsset::PoolShare(second.pool_id().clone())
    );
    assert_eq!(
        p.transaction_pipe.client().network(),
        &NetworkConfig::testnet()
    );
}

#[test]
fn exported_pool_share_is_a_copy() {
    let p = pool();
    let ChangeTrustAsset::PoolShare(LiquidityPoolParameters::LiquidityPoolConstantProduct(
        mut params,
    )) = p.pool_share_asset()
    else {
        panic!()
    };
    params.asset_b = Asset::Native;
    assert_ne!(p.asset_b(), &params.asset_b);
    assert_eq!(p.pool_id(), pool().pool_id());
}

#[test]
fn rejects_identical_assets() {
    assert!(
        client()
            .liquidity_pool(usd(), usd())
            .err()
            .unwrap()
            .is(NLP_001)
    )
}

#[test]
fn missing_network() {
    assert!(
        NativeLiquidityPool::from_network(NetworkConfig::custom("local"), Asset::Native, usd())
            .err()
            .unwrap()
            .is(NLP_002)
    )
}

#[test]
fn trustline_operation() {
    let p = pool();
    let op = p
        .change_trust_operation(Amount::MAX, Some(user().public_key().into()))
        .unwrap();
    assert_eq!(op.source_account, Some(user().public_key().into()));
    assert_eq!(
        op.body,
        OperationBody::ChangeTrust(ChangeTrustOp {
            limit: i64::MAX,
            line: p.pool_share_asset()
        })
    )
}

#[test]
fn deposit_operation() {
    let p = pool();
    let op = p.deposit_operation("10", "20", half(), None).unwrap();
    assert_eq!(op.source_account, None);
    assert_eq!(
        op.body,
        OperationBody::LiquidityPoolDeposit(LiquidityPoolDepositOp {
            liquidity_pool_id: p.pool_id().clone(),
            max_amount_a: 100_000_000,
            max_amount_b: 200_000_000,
            min_price: Price { n: 1, d: 2 },
            max_price: Price { n: 1, d: 2 }
        })
    )
}

#[test]
fn withdraw_operation() {
    let p = pool();
    let op = p.withdraw_operation("1", "0", "0", None).unwrap();
    assert_eq!(
        op.body,
        OperationBody::LiquidityPoolWithdraw(LiquidityPoolWithdrawOp {
            liquidity_pool_id: p.pool_id().clone(),
            amount: 10_000_000,
            min_amount_a: 0,
            min_amount_b: 0
        })
    )
}

#[test]
fn negative_limit() {
    let e = pool().change_trust_operation("-1", None).unwrap_err();
    assert!(e.is(NLP_003));
    assert!(e.source().is_some())
}

#[test]
fn negative_amount_a() {
    let e = pool()
        .deposit_operation("-1", "20", half(), None)
        .unwrap_err();
    assert!(e.is(NLP_004));
    assert!(e.source().is_some())
}

#[tokio::test]
async fn zero_deposit_b() {
    assert!(
        pool()
            .deposit("10", "0", half(), cfg())
            .await
            .unwrap_err()
            .is(NLP_004)
    )
}

#[test]
fn bad_bound_pair_cannot_bypass_validation() {
    let b = PoolPriceBounds {
        min_price: "5".price().unwrap(),
        max_price: "1".price().unwrap(),
    };
    assert!(
        pool()
            .deposit_operation("1", "1", b, None)
            .unwrap_err()
            .is(NLP_012)
    )
}

#[test]
fn negative_withdrawal() {
    let e = pool().withdraw_operation("-1", "0", "0", None).unwrap_err();
    assert!(e.is(NLP_005));
    assert!(e.source().is_some())
}

#[test]
fn negative_minimum_a() {
    assert!(
        pool()
            .withdraw_operation("1", "-1", "0", None)
            .unwrap_err()
            .is(NLP_005)
    )
}

#[test]
fn negative_minimum_b() {
    assert!(
        pool()
            .withdraw_operation("1", "0", "-1", None)
            .unwrap_err()
            .is(NLP_005)
    )
}

#[tokio::test]
async fn implicit_trust_source() {
    let rpc = reject();
    let p = pair(rpc.client()).with_plugin(Track);
    assert_eq!(p.transaction_pipe.plugins().next().unwrap().id(), "track");
    assert!(
        p.change_trust(Amount::MAX, cfg())
            .await
            .unwrap_err()
            .is(STX_006)
    );
    assert_eq!(op(&rpc, 0).source_account, Some(user().public_key().into()))
}

#[tokio::test]
async fn explicit_trust_source() {
    let rpc = reject();
    let p = pair(rpc.client());
    assert!(
        p.change_trust("10", both().operation_source(issuer().public_key()))
            .await
            .unwrap_err()
            .is(STX_006)
    );
    assert_eq!(
        op(&rpc, 0).source_account,
        Some(issuer().public_key().into())
    )
}

#[tokio::test]
async fn explicit_deposit_source() {
    let rpc = reject();
    assert!(
        pair(rpc.client())
            .deposit(
                "10",
                "20",
                half(),
                both().operation_source(issuer().public_key())
            )
            .await
            .unwrap_err()
            .is(STX_006)
    );
    assert_eq!(
        op(&rpc, 0).source_account,
        Some(issuer().public_key().into())
    )
}

#[tokio::test]
async fn explicit_withdraw_source() {
    let rpc = reject();
    assert!(
        pair(rpc.client())
            .withdraw(
                "1",
                "0",
                "0",
                both().operation_source(issuer().public_key())
            )
            .await
            .unwrap_err()
            .is(STX_006)
    );
    assert_eq!(
        op(&rpc, 0).source_account,
        Some(issuer().public_key().into())
    )
}

#[tokio::test]
async fn labelled_deposit() {
    let rpc = reject();
    let p = pair(rpc.client());
    let r = p
        .deposit_by_asset(&[(&usd(), "20"), (&Asset::Native, "10")], half(), cfg())
        .await;
    assert!(r.unwrap_err().is(STX_006));
    assert_eq!(
        op(&rpc, 0),
        p.deposit_operation("10", "20", half(), Some(user().public_key().into()))
            .unwrap()
    )
}

#[tokio::test]
async fn labelled_withdrawal() {
    let rpc = reject();
    let p = pair(rpc.client());
    let r = p
        .withdraw_by_asset("2", &[(&Asset::Native, "2"), (&usd(), "4")], cfg())
        .await;
    assert!(r.unwrap_err().is(STX_006));
    assert_eq!(
        op(&rpc, 0),
        p.withdraw_operation("2", "2", "4", Some(user().public_key().into()))
            .unwrap()
    )
}

#[tokio::test]
async fn duplicate_deposit() {
    assert!(
        pool()
            .deposit_by_asset(&[(&usd(), "1"), (&usd(), "1")], half(), cfg())
            .await
            .unwrap_err()
            .is(NLP_008)
    )
}

#[tokio::test]
async fn duplicate_withdrawal() {
    assert!(
        pool()
            .withdraw_by_asset("1", &[(&Asset::Native, "0"), (&Asset::Native, "1")], cfg())
            .await
            .unwrap_err()
            .is(NLP_009)
    )
}

#[tokio::test]
async fn unrelated_withdrawal() {
    let eur = issued_asset("EUR", issuer().public_key()).unwrap();
    assert!(
        pool()
            .withdraw_by_asset("1", &[(&Asset::Native, "0"), (&eur, "1")], cfg())
            .await
            .unwrap_err()
            .is(NLP_009)
    )
}

#[tokio::test]
async fn incomplete_deposit() {
    assert!(
        pool()
            .deposit_by_asset(&[], half(), cfg())
            .await
            .unwrap_err()
            .is(NLP_008)
    )
}

#[tokio::test]
async fn state_server_error() {
    let err = pair(down().client()).get_state().await.unwrap_err();
    assert!(err.is(NLP_006));
    assert!(err.source().is_some());
}

#[tokio::test]
async fn line_server_error() {
    let err = pair(down().client())
        .get_trustline(&user().public_key())
        .await
        .unwrap_err();
    assert!(err.is(NLP_010));
    assert!(err.source().is_some());
}

#[tokio::test]
async fn state_missing() {
    assert!(
        pair(Rpc::new([batch([])]).client())
            .get_state()
            .await
            .unwrap_err()
            .is(NLP_007)
    )
}

#[tokio::test]
async fn state_found() {
    assert_eq!(
        pair(Rpc::new([batch([state(100)])]).client())
            .get_state()
            .await
            .unwrap()
            .constant_product()
            .total_pool_shares,
        100
    )
}

#[tokio::test]
async fn line_found() {
    assert_eq!(
        pair(Rpc::new([batch([line(5)])]).client())
            .get_trustline(&user().public_key())
            .await
            .unwrap()
            .balance,
        5
    )
}

#[tokio::test]
async fn line_missing() {
    assert!(
        pair(Rpc::new([batch([])]).client())
            .get_trustline(&user().public_key())
            .await
            .unwrap_err()
            .is(LDE_009)
    )
}

#[tokio::test]
async fn position_missing_pool() {
    assert!(
        pair(Rpc::new([batch([line(5)])]).client())
            .get_position(&user().public_key())
            .await
            .unwrap_err()
            .is(NLP_013)
    )
}

#[tokio::test]
async fn position_missing_line() {
    assert!(
        pair(Rpc::new([batch([state(100)])]).client())
            .get_position(&user().public_key())
            .await
            .unwrap_err()
            .is(NLP_014)
    )
}

#[tokio::test]
async fn empty_position() {
    let p = pair(Rpc::new([batch([state(0), line(0)])]).client());
    assert!(
        p.get_position(&user().public_key())
            .await
            .unwrap()
            .ownership
            .is_none()
    )
}

#[tokio::test]
async fn position_uses_one_snapshot() {
    let rpc = Rpc::new([batch([line(5), state(100)])]);
    let p = pair(rpc.client());
    let pos = p.get_position(&user().public_key()).await.unwrap();
    assert_eq!(
        pos.ownership,
        Some(Ownership {
            shares: 5,
            total_shares: 100
        })
    );
    assert_eq!(pos.observed_at_ledger, 23);
    assert_eq!(rpc.called(), ["getLedgerEntries"]);
}

#[test]
fn issuer_order_is_raw_not_strkey_order() {
    let a = issued_asset(
        "USD",
        "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF"
            .parse()
            .unwrap(),
    )
    .unwrap();
    let b = issued_asset(
        "USD",
        "GA2AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD6N"
            .parse()
            .unwrap(),
    )
    .unwrap();
    let p = client().liquidity_pool(b.clone(), a.clone()).unwrap();
    assert_eq!(p.asset_a(), &a);
    assert_eq!(p.asset_b(), &b);
    assert_eq!(
        p.pool_id().to_string(),
        "LDGVZBU5O7J7SUOMG2J6XBQI722B7VTOVJEZM7CAFUZFMEO5RFFKSNUW"
    );
    assert_eq!(
        p.price_bounds(&a, &b, "2", "4").unwrap(),
        PoolPriceBounds::new("0.25", "0.5").unwrap()
    )
}

#[test]
fn short_alphanum12_is_preserved() {
    let asset = Asset::CreditAlphanum12(AlphaNum12 {
        asset_code: AssetCode12(*b"USD\0\0\0\0\0\0\0\0\0"),
        issuer: issuer().public_key(),
    });
    let a = client().asset(asset.clone());
    assert_eq!(a.asset(), &asset);
    assert_eq!(a.to_string(), format!("USD:{}", issuer().public_key()));
    let p = client()
        .liquidity_pool(asset.clone(), Asset::Native)
        .unwrap();
    assert_eq!(p.asset_b(), &asset);
    let ChangeTrustAsset::PoolShare(LiquidityPoolParameters::LiquidityPoolConstantProduct(v)) =
        p.pool_share_asset()
    else {
        panic!()
    };
    assert_eq!(v.asset_b, asset);
    assert_ne!(p.pool_id(), pool().pool_id())
}
