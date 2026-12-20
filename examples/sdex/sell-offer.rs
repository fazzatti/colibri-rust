use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{
    Asset, Client, TransactionConfig,
    asset::issued_asset,
    xdr::{ManageOfferSuccessResultOffer, ManageSellOfferResult, OperationResultTr},
};

#[tokio::main]
async fn main() -> ExampleResult {
    // Issue a distinct MARKET asset and fund the trader's trustline with inventory to sell.
    let client = Client::new(network()?)?;
    let issuer = funded_account(&client).await?;
    let trader = funded_account(&client).await?;
    let issue = TransactionConfig::signed_by(&issuer).timeout(120);
    let trade = TransactionConfig::signed_by(&trader).timeout(120);
    let demo = issued_asset("MARKET", issuer.public_key())?;
    let asset = client.asset(demo.clone());
    println!("Preparing the trader's trustline and initial balance…");
    asset.change_trust("1000", trade.clone()).await?;
    asset.mint(trader.public_key(), "100", issue).await?;

    // Price is the minimum number of XLM to receive per MARKET sold.
    let market = client.sdex();
    println!("Placing a sell offer…");
    let placed = market
        .sell(demo.clone(), "10", Asset::Native, "2", trade.clone())
        .await?;
    let outcome = &placed.operations[0].result;
    let OperationResultTr::ManageSellOffer(ManageSellOfferResult::Success(success)) = outcome
    else {
        return Err("Expected a successful manage-sell-offer operation".into());
    };

    // Check the effect before extracting the ID. A fully crossed order would leave no resting offer.
    let effect = &success.offer;
    let ManageOfferSuccessResultOffer::Created(created) = effect else {
        return Err("Expected a new resting offer".into());
    };
    let id = created.offer_id;
    println!("Created sell offer {id}");

    // Query by seller and ID to see the current outstanding amount and exact price.
    let stored = market
        .get_offer(&trader.public_key(), id)
        .await?
        .ok_or("Offer no longer exists")?;
    println!("Outstanding amount {} smallest units", stored.amount);
    println!("Price ratio {}/{}", stored.price.n, stored.price.d);

    // Replace the quantity and limit, then cancel the outstanding offer.
    market
        .update_sell(id, demo, "5", Asset::Native, "2.5", trade.clone())
        .await?;
    let cancelled = market.cancel_offer(&trader.public_key(), id, trade).await?;
    println!("Cancellation result {:?}", cancelled.operations[0].result);
    assert!(market.get_offer(&trader.public_key(), id).await?.is_none());
    Ok(())
}
