use super::*;
use Asset::Native;
use LiquidityPoolDepositResult as D;
use LiquidityPoolWithdrawResult as W;
use ManageSellOfferResult as M;
use PathPaymentStrictReceiveResult as V;
use PathPaymentStrictSendResult as S;

fn price(n: i32, d: i32) -> Price {
    Price { n, d }
}
fn sell(selling: Asset, buying: Asset, amount: i64, price: Price, offer_id: i64) -> Op {
    Op::ManageSellOffer(ManageSellOfferOp {
        selling,
        buying,
        amount,
        price,
        offer_id,
    })
}
fn buy(buy_amount: i64, price: Price, offer_id: i64) -> Op {
    Op::ManageBuyOffer(ManageBuyOfferOp {
        selling: Native,
        buying: usd(),
        buy_amount,
        price,
        offer_id,
    })
}
fn offer_key(n: u8, offer_id: i64) -> LedgerKey {
    LedgerKeyOffer {
        seller_id: id(n),
        offer_id,
    }
    .into()
}
fn offer(e: &StellarEnv, n: u8, offer_id: i64) -> OfferEntry {
    let LedgerEntryData::Offer(o) = e.entry(&offer_key(n, offer_id)).unwrap().data else {
        panic!()
    };
    o
}
fn send(to: u8, send_asset: Asset, dest_asset: Asset, send_amount: i64, dest_min: i64) -> Op {
    Op::PathPaymentStrictSend(PathPaymentStrictSendOp {
        send_asset,
        send_amount,
        destination: id(to).into(),
        dest_asset,
        dest_min,
        ..Default::default()
    })
}
fn receive(to: u8, send_asset: Asset, dest_asset: Asset, send_max: i64, dest_amount: i64) -> Op {
    Op::PathPaymentStrictReceive(PathPaymentStrictReceiveOp {
        send_asset,
        send_max,
        destination: id(to).into(),
        dest_asset,
        dest_amount,
        ..Default::default()
    })
}
fn pool() -> LiquidityPoolParameters {
    LiquidityPoolParameters::LiquidityPoolConstantProduct(LiquidityPoolConstantProductParameters {
        asset_a: Native,
        asset_b: usd(),
        fee: 30,
    })
}
fn pool_id() -> PoolId {
    PoolId(hash(&pool()))
}
fn shares(limit: i64) -> Op {
    Op::ChangeTrust(ChangeTrustOp {
        line: ChangeTrustAsset::PoolShare(pool()),
        limit,
    })
}
fn pool_row(e: &StellarEnv) -> LiquidityPoolEntryConstantProduct {
    let LedgerEntryData::LiquidityPool(row) = e
        .entry(
            &LedgerKeyLiquidityPool {
                liquidity_pool_id: pool_id(),
            }
            .into(),
        )
        .unwrap()
        .data
    else {
        panic!()
    };
    let LiquidityPoolEntryBody::LiquidityPoolConstantProduct(p) = row.body;
    p
}
fn deposit(a: i64, b: i64) -> Op {
    Op::LiquidityPoolDeposit(LiquidityPoolDepositOp {
        liquidity_pool_id: pool_id(),
        max_amount_a: a,
        max_amount_b: b,
        min_price: price(1, 2),
        max_price: price(2, 1),
    })
}
fn withdraw(n: i64, min: i64) -> Op {
    Op::LiquidityPoolWithdraw(LiquidityPoolWithdrawOp {
        liquidity_pool_id: pool_id(),
        amount: n,
        min_amount_a: min,
        min_amount_b: min,
    })
}

#[test]
fn limit_order_liabilities_crossing_partial_fills_and_cancel() {
    let e = env();
    issue(&e, 2, usd(), 10_000);
    issue(&e, 3, usd(), 10_000);
    ok(&e, 4, change(usd(), 50_000));
    ok(&e, 2, sell(usd(), Native, 5000, price(2, 1), 0));
    assert_eq!(offer(&e, 2, 1).amount, 5000);
    assert_eq!(tx::liabilities(&account(&e, 2)).buying, 10_000);
    assert_eq!(
        failed(&e, 2, pay(3, usd(), 5001)),
        R::Payment(PaymentResult::Underfunded)
    );
    ok(&e, 2, revoke(offer_key(2, 1)));
    ok(&e, 3, sell(usd(), Native, 1500, price(1, 1), 0));
    ok(&e, 2, sell(usd(), Native, 4000, price(2, 1), 1));
    let result = ok(&e, 4, buy(2000, price(2, 1), 0));
    assert_eq!(result.meta_v4().unwrap().operations[0].events.len(), 4);
    let R::ManageBuyOffer(ManageBuyOfferResult::Success(r)) = first(&result) else {
        panic!()
    };
    assert_eq!(r.offers_claimed.len(), 2);
    assert!(matches!(&r.offers_claimed[0],ClaimAtom::OrderBook(c) if c.offer_id==2));
    assert!(e.entry(&offer_key(3, 2)).is_none());
    assert_eq!(offer(&e, 2, 1).amount, 3500);
    assert_eq!(credit(&e, 4, usd()), 2000);
    assert_eq!(tx::liabilities(&account(&e, 2)).buying, 7000);
    ok(&e, 2, sell(usd(), Native, 0, price(2, 1), 1));
    assert!(e.entry(&offer_key(2, 1)).is_none());
    assert_eq!(tx::liabilities(&account(&e, 2)).buying, 0);
    assert_eq!(account(&e, 2).num_sub_entries, 1);
    assert_eq!(
        failed(&e, 2, sell(usd(), Native, 1, price(1, 1), 99)),
        R::ManageSellOffer(M::NotFound)
    );
}

#[test]
fn passive_price_boundaries_and_self_cross() {
    let e = env();
    issue(&e, 2, usd(), 200);
    issue(&e, 3, usd(), 500);
    ok(&e, 2, sell(usd(), Native, 100, price(2, 1), 0));
    let passive = Op::CreatePassiveSellOffer(CreatePassiveSellOfferOp {
        selling: Native,
        buying: usd(),
        amount: 200,
        price: price(1, 2),
    });
    ok(&e, 3, passive);
    assert_eq!(offer(&e, 3, 2).flags, 1);
    assert_eq!(offer(&e, 2, 1).amount, 100);
    ok(&e, 3, sell(Native, usd(), 0, price(1, 2), 2));
    assert_eq!(
        failed(&e, 2, buy(10, price(2, 1), 0)),
        R::ManageBuyOffer(ManageBuyOfferResult::CrossSelf)
    );
    ok(&e, 3, buy(10, price(1, 1), 0));
    assert_eq!(offer(&e, 3, 3).amount, 10);
    assert_eq!(tx::liabilities(&account(&e, 3)).selling, 10);
    ok(&e, 3, sell(usd(), Native, 1, price(2, 1), 3));
    assert_eq!(tx::liabilities(&account(&e, 3)).selling, 0);
    ok(&e, 4, change(usd(), 1000));
    ok(&e, 4, sell(Native, usd(), 1, price(1, 2), 0));
    assert_eq!(offer(&e, 2, 1).amount, 100);
    ok(&e, 4, sell(Native, usd(), 200, price(1, 2), 4));
    assert!(e.entry(&offer_key(2, 1)).is_none());
    assert_eq!(credit(&e, 4, usd()), 100);
}

#[test]
fn malformed_offers_and_unavailable_assets() {
    let e = env();
    for op in [
        sell(Native, usd(), -1, price(1, 1), 0),
        sell(Native, usd(), 1, price(1, 1), -1),
        sell(Native, Native, 1, price(1, 1), 0),
        sell(Native, usd(), 1, price(0, 1), 0),
        sell(Native, usd(), 1, price(1, 0), 0),
    ] {
        assert_eq!(failed(&e, 1, op), R::ManageSellOffer(M::Malformed));
    }
    assert_eq!(
        failed(&e, 2, sell(usd(), Native, 0, price(1, 1), 0)),
        R::ManageSellOffer(M::NotFound)
    );
    let s = sell(usd(), Native, 1, price(1, 1), 0);
    let b = sell(Native, usd(), 10, price(1, 1), 0);
    assert_eq!(failed(&e, 2, s.clone()), R::ManageSellOffer(M::SellNoTrust));
    assert_eq!(failed(&e, 2, b.clone()), R::ManageSellOffer(M::BuyNoTrust));
    ok(&e, 1, set_flags(3));
    ok(&e, 2, change(usd(), 5));
    assert_eq!(
        failed(&e, 2, s.clone()),
        R::ManageSellOffer(M::SellNotAuthorized)
    );
    assert_eq!(
        failed(&e, 2, b.clone()),
        R::ManageSellOffer(M::BuyNotAuthorized)
    );
    ok(&e, 1, allow(2, usd(), 1));
    assert_eq!(failed(&e, 2, s.clone()), R::ManageSellOffer(M::Underfunded));
    assert_eq!(failed(&e, 2, b), R::ManageSellOffer(M::LineFull));
    ok(&e, 1, s);
    assert_eq!(tx::liabilities(&account(&e, 1)).buying, 1);
}

#[test]
fn paths_match_books_and_preserve_atomicity_across_hops() {
    let e = env();
    issue(&e, 2, usd(), 1000);
    issue(&e, 3, eur(), 1000);
    ok(&e, 3, change(usd(), 5000));
    ok(&e, 4, change(eur(), 5000));
    ok(&e, 2, sell(usd(), Native, 500, price(2, 1), 0));
    ok(&e, 3, sell(eur(), usd(), 500, price(1, 1), 0));
    let path = |amount| {
        Op::PathPaymentStrictSend(PathPaymentStrictSendOp {
            send_asset: Native,
            send_amount: 100,
            destination: id(4).into(),
            dest_asset: eur(),
            dest_min: amount,
            path: vec![usd()].try_into().unwrap(),
        })
    };
    assert_eq!(
        failed(&e, 1, path(51)),
        R::PathPaymentStrictSend(S::UnderDestmin)
    );
    assert_eq!(credit(&e, 2, usd()), 1000);
    let r = ok(&e, 1, path(50));
    assert_eq!(r.meta_v4().unwrap().operations[0].events.len(), 5);
    assert_eq!(credit(&e, 4, eur()), 50);
    assert_eq!(credit(&e, 3, usd()), 50);
    let reverse = |limit| {
        Op::PathPaymentStrictReceive(PathPaymentStrictReceiveOp {
            send_asset: Native,
            send_max: limit,
            destination: id(4).into(),
            dest_asset: eur(),
            dest_amount: 50,
            path: vec![usd()].try_into().unwrap(),
        })
    };
    assert_eq!(
        failed(&e, 1, reverse(99)),
        R::PathPaymentStrictReceive(V::OverSendmax)
    );
    ok(&e, 1, reverse(100));
    assert_eq!(credit(&e, 4, eur()), 100);
    assert_eq!(credit(&e, 2, usd()), 900);
    assert_eq!(
        failed(&e, 2, send(3, Native, usd(), 1, 1)),
        R::PathPaymentStrictSend(S::OfferCrossSelf)
    );
    assert_eq!(
        failed(&e, 1, receive(4, Native, eur(), 100, 1)),
        R::PathPaymentStrictReceive(V::TooFewOffers)
    );
    ok(&e, 2, send(3, Native, Native, 50, 5));
    ok(&e, 2, receive(3, Native, Native, 50, 5));
}

#[test]
fn path_errors_report_the_side_at_fault() {
    let e = env();
    for (body, reason) in [
        (send(2, Native, Native, 0, 1), S::Malformed),
        (send(2, Native, Native, 1, 0), S::Malformed),
        (send(99, Native, Native, 1, 1), S::NoDestination),
        (send(2, Native, Native, i64::MAX, 1), S::Underfunded),
        (send(1, usd(), usd(), 1, 1), S::SrcNoTrust),
    ] {
        assert_eq!(failed(&e, 2, body), R::PathPaymentStrictSend(reason))
    }
    for invalid in [
        receive(2, Native, Native, 0, 1),
        receive(2, Native, Native, 1, 0),
    ] {
        assert_eq!(
            failed(&e, 1, invalid),
            R::PathPaymentStrictReceive(V::Malformed)
        );
    }
    ok(&e, 1, set_flags(3));
    let give = send(2, usd(), usd(), 2, 1);
    assert_eq!(
        failed(&e, 1, give.clone()),
        R::PathPaymentStrictSend(S::NoTrust)
    );
    ok(&e, 2, change(usd(), 1));
    assert_eq!(
        failed(&e, 1, give.clone()),
        R::PathPaymentStrictSend(S::NotAuthorized)
    );
    assert_eq!(
        failed(&e, 2, give.clone()),
        R::PathPaymentStrictSend(S::SrcNotAuthorized)
    );
    ok(&e, 1, allow(2, usd(), 1));
    assert_eq!(failed(&e, 1, give), R::PathPaymentStrictSend(S::LineFull));
}

#[test]
fn constant_product_swaps_and_withdrawals_conserve_reserves() {
    let e = env();
    issue(&e, 2, usd(), 100_000);
    issue(&e, 3, usd(), 100_000);
    assert_eq!(
        failed(&e, 2, deposit(1, 1)),
        R::LiquidityPoolDeposit(D::NoTrust)
    );
    ok(&e, 2, shares(i64::MAX));
    assert_eq!(account(&e, 2).num_sub_entries, 3);
    assert_eq!(
        failed(&e, 2, change(usd(), 0)),
        R::ChangeTrust(ChangeTrustResult::InvalidLimit)
    );
    assert_eq!(
        failed(&e, 3, send(2, Native, usd(), 100, 1)),
        R::PathPaymentStrictSend(S::TooFewOffers)
    );
    ok(&e, 2, deposit(10_000, 10_000));
    ok(&e, 2, deposit(5000, 6000));
    let p = pool_row(&e);
    assert_eq!(
        (p.reserve_a, p.reserve_b, p.total_pool_shares),
        (15000, 15000, 15000)
    );
    assert_eq!(
        trustline(&e, 2, TrustLineAsset::PoolShare(pool_id())).balance,
        15000
    );
    let result = ok(&e, 3, send(3, Native, usd(), 1000, 900));
    let R::PathPaymentStrictSend(S::Success(r)) = first(&result) else {
        panic!()
    };
    assert_eq!(r.last.amount, 934);
    assert!(matches!(r.offers[0], ClaimAtom::LiquidityPool(_)));
    assert_eq!(credit(&e, 3, usd()), 100_934);
    assert_eq!(
        failed(&e, 3, receive(3, usd(), Native, 20_000, 16_000)),
        R::PathPaymentStrictReceive(V::TooFewOffers)
    );
    ok(&e, 3, receive(3, usd(), Native, 1000, 500));
    let p = pool_row(&e);
    assert_eq!(p.reserve_a, 15500);
    assert!(p.reserve_a * p.reserve_b >= 15_000i64.pow(2));
    assert_eq!(
        failed(&e, 2, withdraw(1, 100)),
        R::LiquidityPoolWithdraw(W::UnderMinimum)
    );
    assert_eq!(
        failed(&e, 2, withdraw(15001, 0)),
        R::LiquidityPoolWithdraw(W::Underfunded)
    );
    ok(&e, 2, withdraw(15000, 0));
    assert_eq!(pool_row(&e).total_pool_shares, 0);
    assert_eq!(credit(&e, 2, usd()) + credit(&e, 3, usd()), 200_000);
    ok(&e, 2, shares(0));
    assert!(
        e.entry(
            &LedgerKeyLiquidityPool {
                liquidity_pool_id: pool_id()
            }
            .into()
        )
        .is_none()
    );
    assert_eq!(account(&e, 2).num_sub_entries, 1);
}

#[test]
fn exchange_chooses_better_whole_hop_and_keeps_losing_book_unchanged() {
    let e = env();
    issue(&e, 2, usd(), 50_000);
    issue(&e, 3, usd(), 50_000);
    issue(&e, 4, usd(), 50_000);
    ok(&e, 2, shares(i64::MAX));
    ok(&e, 2, deposit(10_000, 10_000));
    ok(&e, 3, sell(usd(), Native, 10_000, price(2, 1), 0));
    ok(&e, 4, send(4, Native, usd(), 100, 1));
    ok(&e, 4, receive(4, Native, usd(), 100, 20));
    assert_eq!(offer(&e, 3, 1).amount, 10_000);
    let p = pool_row(&e);
    ok(&e, 3, sell(usd(), Native, 10_000, price(1, 2), 1));
    ok(&e, 4, send(4, Native, usd(), 100, 1));
    ok(&e, 4, receive(4, Native, usd(), 100, 20));
    assert_eq!(offer(&e, 3, 1).amount, 9780);
    assert_eq!(pool_row(&e), p);
}

#[test]
fn pool_authorization_limits_and_price_errors() {
    let e = env();
    assert_eq!(
        failed(&e, 2, shares(i64::MAX)),
        R::ChangeTrust(ChangeTrustResult::TrustLineMissing)
    );
    for (a, b, fee) in [(usd(), Native, 30), (Native, usd(), 1)] {
        let p = LiquidityPoolParameters::LiquidityPoolConstantProduct(
            LiquidityPoolConstantProductParameters {
                asset_a: a,
                asset_b: b,
                fee,
            },
        );
        let invalid = Op::ChangeTrust(ChangeTrustOp {
            line: ChangeTrustAsset::PoolShare(p),
            limit: i64::MAX,
        });
        assert_eq!(
            failed(&e, 2, invalid),
            R::ChangeTrust(ChangeTrustResult::Malformed)
        );
    }
    ok(&e, 1, set_flags(3));
    ok(&e, 2, change(usd(), 100));
    assert_eq!(
        failed(&e, 2, shares(i64::MAX)),
        R::ChangeTrust(ChangeTrustResult::NotAuthMaintainLiabilities)
    );
    ok(&e, 1, allow(2, usd(), 2));
    ok(&e, 2, shares(10));
    assert_eq!(
        failed(&e, 2, deposit(1, 1)),
        R::LiquidityPoolDeposit(D::NotAuthorized)
    );
    ok(&e, 1, allow(2, usd(), 1));
    assert_eq!(
        failed(&e, 2, change(usd(), 0)),
        R::ChangeTrust(ChangeTrustResult::CannotDelete)
    );
    assert_eq!(
        failed(&e, 2, deposit(10, 10)),
        R::LiquidityPoolDeposit(D::Underfunded)
    );
    assert_eq!(
        failed(&e, 2, deposit(11, 11)),
        R::LiquidityPoolDeposit(D::LineFull)
    );
    for (a, b, r) in [
        (0, 1, D::Malformed),
        (1, 0, D::Malformed),
        (100, 1, D::BadPrice),
        (1, 100, D::BadPrice),
    ] {
        assert_eq!(failed(&e, 2, deposit(a, b)), R::LiquidityPoolDeposit(r));
    }
    for (n, a, b) in [(0, 0, 0), (1, -1, 0), (1, 0, -1)] {
        let bad = Op::LiquidityPoolWithdraw(LiquidityPoolWithdrawOp {
            liquidity_pool_id: pool_id(),
            amount: n,
            min_amount_a: a,
            min_amount_b: b,
        });
        assert_eq!(failed(&e, 2, bad), R::LiquidityPoolWithdraw(W::Malformed));
    }
}

#[test]
fn order_book_resource_errors_and_price_improvement() {
    let e = env();
    e.create_account(&id(5), 10_100_000).unwrap();
    let r = multi(
        &e,
        &[1, 5],
        vec![from(5, sell(Native, usd(), 1, price(1, 1), 0))],
    );
    assert!(!r.is_success());
    let mine = |amount| sell(usd(), Native, amount, price(1, 1), 0);
    let e = with(EnvConfig {
        funding: 10_020_000,
        ..Default::default()
    });
    assert_eq!(failed(&e, 1, mine(1)), R::ManageSellOffer(M::LowReserve));
    let e = with(EnvConfig {
        funding: 15_020_000,
        ..Default::default()
    });
    assert_eq!(
        failed(&e, 1, sell(Native, usd(), 30_000, price(1, 1), 0)),
        R::ManageSellOffer(M::Underfunded)
    );
    let e = env();
    issue(&e, 2, usd(), 500);
    issue(&e, 3, usd(), 500);
    ok(&e, 4, change(usd(), 5));
    ok(&e, 2, sell(usd(), Native, 50, price(1, 2), 0));
    ok(&e, 3, mine(50));
    ok(&e, 4, buy(1, price(2, 1), 0));
    assert_eq!(credit(&e, 4, usd()), 1);
    let r = failed(&e, 4, sell(Native, usd(), 4, price(1, 1), 0));
    assert_eq!(r, R::ManageSellOffer(M::LineFull));
    let mut line = trustline(&e, 2, line(usd()));
    line.balance = 0;
    e.put_entry(fixture(LedgerEntryData::Trustline(line)), None)
        .unwrap();
    assert_eq!(
        failed(&e, 4, buy(1, price(1, 1), 0)),
        R::ManageBuyOffer(ManageBuyOfferResult::Underfunded)
    );
    let other = env();
    ok(&other, 2, change(usd(), 20));
    ok(&other, 2, Op::SetOptions(SetOptionsOp::default()));
    let mut maker = account(&other, 2);
    maker.ext = AccountEntryExt::V0;
    install(&other, maker);
    assert!(
        multi(
            &other,
            &[1, 2],
            vec![from(2, sell(Native, usd(), 1, price(1, 1), 0))]
        )
        .is_success()
    );
}

#[test]
fn path_rejection_and_pool_limits() {
    let e = env();
    assert_eq!(
        failed(&e, 2, receive(1, usd(), usd(), 1, 1)),
        R::PathPaymentStrictReceive(V::SrcNoTrust)
    );
    assert_eq!(
        failed(&e, 1, receive(2, usd(), usd(), 1, 1)),
        R::PathPaymentStrictReceive(V::NoTrust)
    );
    assert_eq!(
        failed(&e, 2, withdraw(1, 0)),
        R::LiquidityPoolWithdraw(W::NoTrust)
    );
    let p = LiquidityPoolParameters::LiquidityPoolConstantProduct(
        LiquidityPoolConstantProductParameters {
            asset_a: usd(),
            asset_b: eur(),
            fee: 30,
        },
    );
    let body = Op::ChangeTrust(ChangeTrustOp {
        line: ChangeTrustAsset::PoolShare(p),
        limit: i64::MAX,
    });
    assert_eq!(
        failed(&e, 2, body),
        R::ChangeTrust(ChangeTrustResult::TrustLineMissing)
    );
    ok(&e, 1, shares(i64::MAX));
    ok(&e, 1, deposit(10, 10));
    let mut invalid = match deposit(1, 1) {
        Op::LiquidityPoolDeposit(v) => v,
        _ => panic!(),
    };
    invalid.min_price.n = 0;
    assert_eq!(
        failed(&e, 1, Op::LiquidityPoolDeposit(invalid)),
        R::LiquidityPoolDeposit(D::Malformed)
    );
    assert_eq!(
        failed(&e, 1, deposit(e.config().funding, e.config().funding)),
        R::LiquidityPoolDeposit(D::Underfunded)
    );
    let missing = env();
    missing
        .put_entry(
            fixture(LedgerEntryData::Trustline(TrustLineEntry {
                account_id: id(2),
                asset: TrustLineAsset::PoolShare(pool_id()),
                limit: i64::MAX,
                ..Default::default()
            })),
            None,
        )
        .unwrap();
    assert_eq!(
        failed(&missing, 2, deposit(1, 1)),
        R::LiquidityPoolDeposit(D::NoTrust)
    );
    assert_eq!(
        failed(&missing, 2, withdraw(1, 0)),
        R::LiquidityPoolWithdraw(W::NoTrust)
    );
    assert_eq!(
        failed(&missing, 2, shares(0)),
        R::ChangeTrust(ChangeTrustResult::TrustLineMissing)
    );
    let mut p = pool_row(&e);
    for (a, b, total) in [
        (i64::MAX, i64::MAX, i64::MAX),
        (i64::MAX - 2, i64::MAX, i64::MAX),
        (i64::MAX - 2, i64::MAX - 2, i64::MAX),
    ] {
        p.reserve_a = a;
        p.reserve_b = b;
        p.total_pool_shares = total;
        let f = fixture(LedgerEntryData::LiquidityPool(LiquidityPoolEntry {
            liquidity_pool_id: pool_id(),
            body: LiquidityPoolEntryBody::LiquidityPoolConstantProduct(p.clone()),
        }));
        e.put_entry(f, None).unwrap();
        assert_eq!(
            failed(&e, 1, deposit(1, 1)),
            R::LiquidityPoolDeposit(D::PoolFull)
        );
    }
}

#[test]
fn full_reserves_fail_cleanly_for_swaps_and_withdrawals() {
    let e = env();
    issue(&e, 2, usd(), 5_000);
    ok(&e, 2, shares(i64::MAX));
    ok(&e, 2, deposit(1000, 1000));
    let full = e.fork();
    let mut a = account(&full, 2);
    a.balance = i64::MAX;
    install(&full, a);
    assert_eq!(
        failed(&full, 2, withdraw(200, 0)),
        R::LiquidityPoolWithdraw(W::LineFull)
    );
    let mut t = trustline(&e, 2, line(usd()));
    t.limit = t.balance;
    e.put_entry(fixture(LedgerEntryData::Trustline(t)), None)
        .unwrap();
    assert_eq!(
        failed(&e, 2, withdraw(200, 0)),
        R::LiquidityPoolWithdraw(W::LineFull)
    );
    let mut p = pool_row(&e);
    p.reserve_a = i64::MAX;
    p.reserve_b = i64::MAX;
    e.put_entry(
        fixture(LedgerEntryData::LiquidityPool(LiquidityPoolEntry {
            liquidity_pool_id: pool_id(),
            body: LiquidityPoolEntryBody::LiquidityPoolConstantProduct(p),
        })),
        None,
    )
    .unwrap();
    assert_eq!(
        failed(&e, 2, deposit(1, 1)),
        R::LiquidityPoolDeposit(D::Underfunded)
    );
    assert_eq!(
        failed(&e, 2, send(2, Native, usd(), 100, 1)),
        R::PathPaymentStrictSend(S::TooFewOffers)
    );
}

#[test]
fn stale_offer_fixtures_fail_without_minting_credit_or_panicking() {
    let e = env();
    let row = OfferEntry {
        seller_id: id(99),
        buying: usd(),
        selling: Native,
        offer_id: 8,
        price: price(1, 1),
        amount: 10,
        ..Default::default()
    };
    e.put_entry(fixture(LedgerEntryData::Offer(row)), None)
        .unwrap();
    assert_eq!(
        failed(&e, 1, sell(usd(), Native, 10, price(1, 1), 0)),
        R::ManageSellOffer(M::Underfunded)
    );
    assert_eq!(e.balance(&id(99)), None);
}

#[test]
fn frozen_pool_trustlines_and_makers_discovered_during_application() {
    let e = env();
    issue(&e, 2, usd(), 100_000);
    issue(&e, 3, usd(), 100_000);
    ok(&e, 2, shares(i64::MAX));
    ok(&e, 2, deposit(1000, 1000));
    ok(&e, 2, sell(usd(), Native, 100, price(1, 1), 0));
    let k = offer_key(2, 1);
    assert!(e.entry(&k).is_some());
    e.configure(frozen::entries(&[key_line(2, line(usd()))]))
        .unwrap();
    assert_eq!(
        failed(&e, 2, deposit(100, 100)),
        R::LiquidityPoolDeposit(D::TrustlineFrozen)
    );
    assert_eq!(
        failed(&e, 2, withdraw(5, 1)),
        R::LiquidityPoolWithdraw(W::TrustlineFrozen)
    );
    ok(&e, 3, sell(Native, usd(), 100, price(1, 1), 0));
    assert!(e.entry(&k).is_none());
    assert_eq!(tx::liabilities(&account(&e, 2)).buying, 0);
}

#[test]
fn a_frozen_seller_cannot_fill_an_outstanding_offer() {
    let e = env();
    issue(&e, 2, usd(), 100);
    issue(&e, 3, usd(), 100);
    ok(&e, 2, sell(usd(), Native, 100, price(1, 1), 0));
    e.configure(frozen::entries(&[ledger::account_key(&id(2))]))
        .unwrap();
    ok(&e, 3, sell(Native, usd(), 100, price(1, 1), 0));
    assert!(e.entry(&offer_key(2, 1)).is_none());
    assert_eq!(credit(&e, 2, usd()), 100);
}
