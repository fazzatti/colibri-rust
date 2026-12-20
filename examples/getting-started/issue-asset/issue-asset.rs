use colibri_examples::{ExampleResult, network};
use stellar_colibri::{
    Amount, Client, LocalSigner, TransactionConfig, TransactionFee, asset::issued_asset,
    from_decimals, to_decimals,
};

#[tokio::main]
async fn main() -> ExampleResult {
    // An issued asset is identified by both a code and an issuer. The holder owns a separate account.
    let client = Client::new(network()?)?;
    let issuer = LocalSigner::generate_random();
    let holder = LocalSigner::generate_random();
    println!("Funding issuer {}", issuer.public_key());
    client.fund(&issuer.public_key()).await?;
    println!("Funding holder {}", holder.public_key());
    client.fund(&holder.public_key()).await?;

    // Deploying the corresponding Stellar Asset Contract lets us mint through Soroban.
    let asset = client.asset(issued_asset("COLIBRI", issuer.public_key())?);
    let token = asset.to_contract()?;
    let issue = TransactionConfig::signed_by(&issuer)
        .fee(TransactionFee::Base(100_000))
        .timeout(30);
    println!("Deploying COLIBRI contract {}", token.id());
    token.deploy(issue.clone()).await?;
    let decimals = i32::try_from(token.decimals().await?)?;

    // The holder signs a classic change-trust operation to opt in to receiving this asset.
    println!("Opening the holder's trustline…");
    let trust = TransactionConfig::signed_by(&holder)
        .fee(TransactionFee::Base(100))
        .timeout(30);
    asset.change_trust(Amount::MAX, trust).await?;
    let before = token.balance(&holder.address()).await?;
    println!(
        "Holder before mint {} COLIBRI",
        to_decimals(before, decimals)?
    );

    // Contract amounts use scaled integers. Convert to the contract's signed 128-bit width.
    let units = i128::try_from(from_decimals("100", decimals)?)?;
    println!("Minting 100 COLIBRI…");
    let receipt = token.mint(&holder.address(), units, issue).await?;

    // Both interfaces now observe the same balance.
    let after = token.balance(&holder.address()).await?;
    println!("Confirmed mint {}", receipt.hash);
    println!(
        "Holder after mint {} COLIBRI",
        to_decimals(after, decimals)?
    );
    assert_eq!(after - before, units);
    assert_eq!(
        i128::from(asset.balance(&holder.public_key()).await?),
        after
    );
    Ok(())
}
