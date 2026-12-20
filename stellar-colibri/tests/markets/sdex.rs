use super::*;
use std::error::Error;
fn dex() -> Sdex {
    client().sdex()
}
fn offer() -> LedgerEntryData {
    LedgerEntryData::Offer(OfferEntry {
        seller_id: issuer().public_key(),
        offer_id: 42,
        selling: usd(),
        buying: Asset::Native,
        amount: 200_000_000,
        price: Price { n: 5, d: 4 },
        ..Default::default()
    })
}

#[tokio::test]
async fn lookup_down() {
    let err = down()
        .client()
        .sdex()
        .get_offer(&user().public_key(), 42)
        .await
        .unwrap_err();
    assert!(err.is(SDEX_010));
    assert!(err.source().is_some());
}

#[tokio::test]
async fn cancel_down() {
    let err = down()
        .client()
        .sdex()
        .cancel_offer(&user().public_key(), 42, cfg())
        .await
        .unwrap_err();
    assert!(err.is(SDEX_010));
    assert!(err.source().is_some());
}

#[tokio::test]
async fn update_sell_preserves_limit() {
    let rpc = reject();
    let e = rpc
        .client()
        .sdex()
        .update_sell(42, usd(), "7", Asset::Native, "1.25", cfg())
        .await
        .unwrap_err();
    assert!(e.is(STX_006));
    assert_eq!(
        op(&rpc, 0).body,
        OperationBody::ManageSellOffer(ManageSellOfferOp {
            selling: usd(),
            buying: Asset::Native,
            amount: 70_000_000,
            price: Price { n: 5, d: 4 },
            offer_id: 42
        })
    );
    assert_eq!(op(&rpc, 0).source_account, Some(user().public_key().into()))
}

#[tokio::test]
async fn update_buy_preserves_limit() {
    let rpc = reject();
    let e = rpc
        .client()
        .sdex()
        .update_buy(42, Asset::Native, "7", usd(), "1.25", cfg())
        .await
        .unwrap_err();
    assert!(e.is(STX_006));
    assert_eq!(
        op(&rpc, 0).body,
        OperationBody::ManageBuyOffer(ManageBuyOfferOp {
            selling: usd(),
            buying: Asset::Native,
            buy_amount: 70_000_000,
            price: Price { n: 5, d: 4 },
            offer_id: 42
        })
    );
    assert_eq!(op(&rpc, 0).source_account, Some(user().public_key().into()))
}

#[tokio::test]
async fn passive_sell_preserves_limit() {
    let rpc = reject();
    let e = rpc
        .client()
        .sdex()
        .passive_sell(usd(), "7", Asset::Native, "1.25", cfg())
        .await
        .unwrap_err();
    assert!(e.is(STX_006));
    assert_eq!(
        op(&rpc, 0).body,
        OperationBody::CreatePassiveSellOffer(CreatePassiveSellOfferOp {
            selling: usd(),
            buying: Asset::Native,
            amount: 70_000_000,
            price: Price { n: 5, d: 4 }
        })
    );
    assert_eq!(op(&rpc, 0).source_account, Some(user().public_key().into()))
}

#[tokio::test]
async fn supplied_rpc_and_pipeline() {
    let rpc = Rpc::new([batch([offer()])]);
    let p: SDEX = rpc.client().sdex().with_plugin(Track);
    assert_eq!(p.transaction_pipe.plugins().next().unwrap().id(), "track");
    assert_eq!(
        p.get_offer(&issuer().public_key(), 42)
            .await
            .unwrap()
            .unwrap()
            .amount,
        200_000_000
    );
    assert_eq!(rpc.called(), ["getLedgerEntries"])
}

#[tokio::test]
async fn bad_sell() {
    let e = dex()
        .create_sell_offer(usd(), Asset::Native, "bad", "2", cfg())
        .await
        .unwrap_err();
    assert!(e.is(SDEX_001));
    assert!(e.source().is_some());
}

#[tokio::test]
async fn bad_buy() {
    let e = dex()
        .create_buy_offer(usd(), Asset::Native, "bad", "2", cfg())
        .await
        .unwrap_err();
    assert!(e.is(SDEX_003));
    assert!(e.source().is_some());
}

#[tokio::test]
async fn bad_update_sell() {
    let e = dex()
        .update_sell_offer(42, usd(), Asset::Native, "bad", "2", cfg())
        .await
        .unwrap_err();
    assert!(e.is(SDEX_002));
    assert!(e.source().is_some());
}

#[tokio::test]
async fn bad_update_buy() {
    let e = dex()
        .update_buy_offer(42, usd(), Asset::Native, "bad", "2", cfg())
        .await
        .unwrap_err();
    assert!(e.is(SDEX_004));
    assert!(e.source().is_some());
}

#[tokio::test]
async fn bad_passive() {
    let e = dex()
        .create_passive_sell_offer(usd(), Asset::Native, "bad", "2", cfg())
        .await
        .unwrap_err();
    assert!(e.is(SDEX_005));
    assert!(e.source().is_some());
}

#[tokio::test]
async fn same_asset() {
    assert!(
        dex()
            .buy(usd(), "1", usd(), "1", cfg())
            .await
            .unwrap_err()
            .is(SDEX_003)
    )
}

#[tokio::test]
async fn invalid_price() {
    assert!(
        dex()
            .sell(usd(), "1", Asset::Native, "0", cfg())
            .await
            .unwrap_err()
            .is(PRCE_002)
    )
}

#[tokio::test]
async fn sell_zero_update() {
    assert!(
        dex()
            .update_sell(0, usd(), "1", Asset::Native, "2", cfg())
            .await
            .unwrap_err()
            .is(SDEX_007)
    )
}

#[tokio::test]
async fn buy_zero_update() {
    assert!(
        dex()
            .update_buy(0, usd(), "1", Asset::Native, "2", cfg())
            .await
            .unwrap_err()
            .is(SDEX_008)
    )
}

#[tokio::test]
async fn sell_negative_update() {
    assert!(
        dex()
            .update_sell(-1, usd(), "1", Asset::Native, "2", cfg())
            .await
            .unwrap_err()
            .is(SDEX_007)
    )
}

#[tokio::test]
async fn buy_negative_update() {
    assert!(
        dex()
            .update_buy(-1, usd(), "1", Asset::Native, "2", cfg())
            .await
            .unwrap_err()
            .is(SDEX_008)
    )
}

#[tokio::test]
async fn sell_fee_error() {
    let e = dex()
        .sell(
            usd(),
            "10",
            Asset::Native,
            "2",
            cfg().fee(TransactionFee::Base(0)),
        )
        .await
        .unwrap_err();
    assert!(e.is(BTX_002), "{e:?}")
}

#[tokio::test]
async fn buy_fee_error() {
    assert!(
        dex()
            .buy(
                usd(),
                "10",
                Asset::Native,
                "2",
                cfg().fee(TransactionFee::Base(0))
            )
            .await
            .unwrap_err()
            .is(BTX_002)
    )
}

#[tokio::test]
async fn passive_fee_error() {
    assert!(
        dex()
            .passive_sell(
                usd(),
                "10",
                Asset::Native,
                "2",
                cfg().fee(TransactionFee::Base(0))
            )
            .await
            .unwrap_err()
            .is(BTX_002)
    )
}

#[tokio::test]
async fn update_sell_fee_error() {
    assert!(
        dex()
            .update_sell(
                1,
                usd(),
                "10",
                Asset::Native,
                "2",
                cfg().fee(TransactionFee::Base(0))
            )
            .await
            .unwrap_err()
            .is(BTX_002)
    )
}

#[tokio::test]
async fn update_buy_fee_error() {
    assert!(
        dex()
            .update_buy(
                1,
                usd(),
                "10",
                Asset::Native,
                "2",
                cfg().fee(TransactionFee::Base(0))
            )
            .await
            .unwrap_err()
            .is(BTX_002)
    )
}

#[tokio::test]
async fn read_invalid_key() {
    assert!(
        dex()
            .get_offer(&user().public_key(), -1)
            .await
            .unwrap_err()
            .is(LDE_014)
    )
}

#[tokio::test]
async fn cancel_invalid_key() {
    assert!(
        dex()
            .cancel_offer(&user().public_key(), -1, cfg())
            .await
            .unwrap_err()
            .is(LDE_014)
    )
}

#[tokio::test]
async fn wrong_key() {
    let rpc = Rpc::new([batch([offer()])]);
    assert!(
        rpc.client()
            .sdex()
            .get_offer(&user().public_key(), 42)
            .await
            .unwrap_err()
            .is(LDE_010)
    )
}

#[test]
fn unsafe_id() {
    assert!(
        offer_id_from_number(9_007_199_254_740_992.0)
            .unwrap_err()
            .is(SDEX_009)
    )
}

#[test]
fn unsafe_infinity() {
    assert!(
        offer_id_from_number(f64::INFINITY)
            .unwrap_err()
            .is(SDEX_009)
    )
}

#[test]
fn unsafe_nan() {
    assert!(offer_id_from_number(f64::NAN).unwrap_err().is(SDEX_009))
}

#[test]
fn unsafe_fraction() {
    assert!(offer_id_from_number(1.5).unwrap_err().is(SDEX_009))
}

#[test]
fn safe_boundary() {
    assert_eq!(
        offer_id_from_number(9_007_199_254_740_991.0).unwrap(),
        9_007_199_254_740_991
    )
}

#[tokio::test]
async fn explicit_seller() {
    let rpc = reject();
    let e = rpc
        .client()
        .sdex()
        .sell(
            usd(),
            "5",
            Asset::Native,
            "2",
            both().operation_source(issuer().public_key()),
        )
        .await
        .unwrap_err();
    assert!(e.is(STX_006));
    let sell = op(&rpc, 0);
    assert_eq!(sell.source_account, Some(issuer().public_key().into()));
    let OperationBody::ManageSellOffer(o) = sell.body else {
        panic!()
    };
    assert_eq!(o.offer_id, 0);
}

#[tokio::test]
async fn explicit_buyer() {
    let rpc = reject();
    let e = rpc
        .client()
        .sdex()
        .buy(
            usd(),
            "5",
            Asset::Native,
            "2",
            both().operation_source(issuer().public_key()),
        )
        .await
        .unwrap_err();
    assert!(e.is(STX_006));
    let buy = op(&rpc, 0);
    assert_eq!(buy.source_account, Some(issuer().public_key().into()));
    let OperationBody::ManageBuyOffer(o) = buy.body else {
        panic!()
    };
    assert_eq!(o.offer_id, 0);
    assert_eq!(o.buying, usd())
}

#[tokio::test]
async fn explicit_update_sell() {
    let rpc = reject();
    let e = rpc
        .client()
        .sdex()
        .update_sell(
            42,
            usd(),
            "5",
            Asset::Native,
            "2",
            both().operation_source(issuer().public_key()),
        )
        .await
        .unwrap_err();
    assert!(e.is(STX_006));
    assert_eq!(
        op(&rpc, 0).source_account,
        Some(issuer().public_key().into())
    )
}

#[tokio::test]
async fn explicit_update_buy() {
    let rpc = reject();
    let e = rpc
        .client()
        .sdex()
        .update_buy(
            42,
            usd(),
            "5",
            Asset::Native,
            "2",
            both().operation_source(issuer().public_key()),
        )
        .await
        .unwrap_err();
    assert!(e.is(STX_006));
    assert_eq!(
        op(&rpc, 0).source_account,
        Some(issuer().public_key().into())
    )
}

#[tokio::test]
async fn explicit_passive() {
    let rpc = reject();
    let e = rpc
        .client()
        .sdex()
        .passive_sell(
            usd(),
            "5",
            Asset::Native,
            "2",
            both().operation_source(issuer().public_key()),
        )
        .await
        .unwrap_err();
    assert!(e.is(STX_006));
    assert_eq!(
        op(&rpc, 0).source_account,
        Some(issuer().public_key().into())
    )
}

#[tokio::test]
async fn implicit_sell() {
    let rpc = reject();
    assert!(
        rpc.client()
            .sdex()
            .sell(usd(), "5", Asset::Native, "2", cfg())
            .await
            .unwrap_err()
            .is(STX_006)
    );
    assert_eq!(op(&rpc, 0).source_account, Some(user().public_key().into()))
}

#[tokio::test]
async fn implicit_buy() {
    let rpc = reject();
    assert!(
        rpc.client()
            .sdex()
            .buy(usd(), "5", Asset::Native, "2", cfg())
            .await
            .unwrap_err()
            .is(STX_006)
    );
    assert_eq!(op(&rpc, 0).source_account, Some(user().public_key().into()))
}

#[test]
fn constructors() {
    let err = SDEX_002.caused_by(std::io::Error::other("validation"));
    assert_eq!(err.source().unwrap().to_string(), "validation");
    assert_eq!(ErrorCode::lookup("SDEX_002"), Some(SDEX_002));
    assert_ne!(SDEX_007, SDEX_008)
}

#[tokio::test]
async fn missing_offer() {
    let rpc = Rpc::new([batch([])]);
    let e = rpc
        .client()
        .sdex()
        .cancel_offer(&user().public_key(), 42, cfg())
        .await
        .unwrap_err();
    assert!(e.is(SDEX_006));
    assert_eq!(e.data().unwrap()["offerId"], "42");
}

#[tokio::test]
async fn cancellation_reuses_seller_and_live_assets() {
    let rpc = Rpc::new([batch([offer()]), json!({"status":"TRY_AGAIN_LATER"})]);
    let e = rpc
        .client()
        .sdex()
        .cancel_offer(&issuer().public_key(), 42, both())
        .await
        .unwrap_err();
    assert!(e.is(STX_006));
    let zero = op(&rpc, 1);
    assert_eq!(zero.source_account, Some(issuer().public_key().into()));
    assert_eq!(
        zero.body,
        OperationBody::ManageSellOffer(ManageSellOfferOp {
            selling: usd(),
            buying: Asset::Native,
            price: Price { n: 5, d: 4 },
            amount: 0,
            offer_id: 42
        })
    )
}
