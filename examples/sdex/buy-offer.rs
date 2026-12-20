use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{
    Asset, Client, TransactionConfig,
    asset::issued_asset,
    xdr::{ManageBuyOfferResult, ManageOfferSuccessResultOffer, OperationResultTr},
};

#[tokio::main]
async fn main() -> ExampleResult {
    // A fresh issuer gives this example its own order book.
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

    // Buy five MARKET. The price limits the XLM spent per unit of the asset being purchased.
    let market = client.sdex();
    println!("Placing a buy offer…");
    let placed = market
        .buy(demo.clone(), "5", Asset::Native, "2", trade.clone())
        .await?;

    // A successful operation could trade immediately. Only the Created effect contains a new resting offer.
    let outcome = &placed.operations[0].result;
    let OperationResultTr::ManageBuyOffer(ManageBuyOfferResult::Success(success)) = outcome else {
        return Err("Expected a successful manage-buy-offer operation".into());
    };
    let effect = &success.offer;
    let ManageOfferSuccessResultOffer::Created(created) = effect else {
        return Err("Expected a new resting offer".into());
    };
    let id = created.offer_id;
    println!("Created buy offer {id}");

    // Keep the same offer ID while reducing both the amount and the maximum price.
    market
        .update_buy(id, demo, "3", Asset::Native, "1.5", trade.clone())
        .await?;

    // Cancelling releases the remaining liabilities. This lesson supplies its own limit prices.
    market.cancel_offer(&trader.public_key(), id, trade).await?;
    println!("Buy offer {id} cancelled");
    assert!(market.get_offer(&trader.public_key(), id).await?.is_none());
    Ok(())
}
