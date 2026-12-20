use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{Amount, Client, TransactionConfig, asset::issued_asset};

#[tokio::main]
async fn main() -> ExampleResult {
    // The asset's identity includes the issuer, even if another currency also uses the code DEMO.
    let client = Client::new(network()?)?;
    let issuer = funded_account(&client).await?;
    let alice = funded_account(&client).await?;
    let bob = funded_account(&client).await?;
    let credits = client.asset(issued_asset("DEMO", issuer.public_key())?);
    println!("Asset {credits}");

    // Each holder controls their own trustline and chooses its maximum balance.
    let alice_config = TransactionConfig::signed_by(&alice).timeout(60);
    let bob_config = TransactionConfig::signed_by(&bob).timeout(60);
    println!("Opening both trustlines…");
    credits.change_trust("1000", alice_config.clone()).await?;
    credits.change_trust("1000", bob_config.clone()).await?;

    // Sending from the issuer increases circulating supply.
    println!("Issuing 100 DEMO to Alice…");
    let issue = TransactionConfig::signed_by(&issuer).timeout(60);
    credits.mint(alice.public_key(), "100", issue).await?;

    // Alice transfers existing units. Bob burns five by returning them to the issuer.
    println!("Transferring 25 DEMO to Bob and burning five…");
    credits
        .transfer(bob.public_key(), "25", alice_config)
        .await?;
    credits.burn("5", bob_config).await?;

    // Ledger balances are in stroops. Formatting converts them back to human units.
    let alice_balance = Amount::from_stroops(credits.balance(&alice.public_key()).await?)?;
    let bob_balance = Amount::from_stroops(credits.balance(&bob.public_key()).await?)?;
    println!("Alice holds {} DEMO", credits.format_amount(alice_balance));
    println!("Bob holds {} DEMO", credits.format_amount(bob_balance));
    assert_eq!(alice_balance, "75".parse()?);
    assert_eq!(bob_balance, "20".parse()?);
    Ok(())
}
