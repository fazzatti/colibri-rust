//! Issue classic credit locally. Verify the trustline using both the client and the stored ledger.
use colibri_examples::ExampleResult;
use stellar_colibri::{LocalSigner, TransactionConfig, asset, ledger::keys};
use stellar_colibri_testkit::env::{
    StellarEnv,
    xdr::{LedgerEntryData, LedgerKey},
};

#[tokio::main]
async fn main() -> ExampleResult {
    let env = StellarEnv::new();
    let client = env.client();
    let issuer = LocalSigner::from_seed([3; 32]);
    let holder = LocalSigner::from_seed([4; 32]);
    env.fund(&issuer.public_key())?;
    env.fund(&holder.public_key())?;

    let credit = asset::issued_asset("DEMO", issuer.public_key())?;
    let key = LedgerKey::Trustline(keys::trustline(
        &holder.public_key(),
        asset::trustline_asset(&credit),
    ));
    assert!(env.entry(&key).is_none());
    let token = client.asset(credit);
    token
        .change_trust("25", TransactionConfig::signed_by(&holder).timeout(60))
        .await?;
    token
        .mint(
            holder.public_key(),
            "12.5",
            TransactionConfig::signed_by(&issuer).timeout(60),
        )
        .await?;

    let entry = env.entry(&key).ok_or("Missing trustline")?;
    let LedgerEntryData::Trustline(line) = entry.data else {
        return Err("Expected a trustline".into());
    };
    assert_eq!(line.limit, 250_000_000);
    assert_eq!(line.balance, 125_000_000);
    assert_eq!(token.balance(&holder.public_key()).await?, line.balance);
    println!("The holder has 12.5 DEMO against a limit of 25 DEMO");
    Ok(())
}
