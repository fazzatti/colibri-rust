use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{Amount, Asset, Client, TransactionConfig, asset::issued_asset, to_decimals};

#[tokio::main]
async fn main() -> ExampleResult {
    // A fresh issuer keeps this test pool independent of existing reserves and other providers.
    let client = Client::new(network()?)?;
    let issuer = funded_account(&client).await?;
    let provider = funded_account(&client).await?;
    let issue = TransactionConfig::signed_by(&issuer).timeout(120);
    let provide = TransactionConfig::signed_by(&provider).timeout(120);
    let demo = issued_asset("POOL", issuer.public_key())?;
    let xlm = Asset::Native;
    let asset = client.asset(demo.clone());
    println!("Funding the provider's asset trustline…");
    asset.change_trust("1000", provide.clone()).await?;
    asset.mint(provider.public_key(), "100", issue).await?;

    // Pool shares have their own trustline, distinct from either underlying reserve.
    let pool = client.liquidity_pool(demo.clone(), xlm.clone())?;
    println!("Opening a pool-share trustline…");
    pool.change_trust(Amount::MAX, provide.clone()).await?;

    // Quote in XLM per POOL. The client translates these limits into the pool's canonical asset order.
    let bounds = pool.price_bounds(&demo, &xlm, "1.9", "2.1")?;
    let maximums = [(&demo, "10"), (&xlm, "20")];
    println!("Depositing up to 10 POOL and 20 XLM…");
    pool.deposit_by_asset(&maximums, bounds, provide.clone())
        .await?;

    // The position combines both ledger entries in a single observation.
    let position = pool.get_position(&provider.public_key()).await?;
    let ownership = position
        .ownership
        .ok_or("Expected a funded pool position")?;
    println!("Observed at ledger {}", position.observed_at_ledger);
    println!("Ownership {ownership:?}");

    // Redeem every share. Minimum return amounts protect the provider if the reserves change.
    let shares = to_decimals(ownership.shares, 7)?;
    let minimums = [(&demo, "9.9"), (&xlm, "19.9")];
    println!("Withdrawing {shares} shares…");
    pool.withdraw_by_asset(shares, &minimums, provide).await?;
    let remaining = pool.get_position(&provider.public_key()).await?;
    println!("Remaining shares {}", remaining.trustline.balance);
    assert_eq!(remaining.trustline.balance, 0);
    Ok(())
}
