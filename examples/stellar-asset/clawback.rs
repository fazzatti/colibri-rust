use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{
    Amount, Client, TransactionConfig,
    asset::issued_asset,
    xdr::{AccountFlags, Operation, OperationBody, SetOptionsOp},
};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let issuer = funded_account(&client).await?;
    let holder = funded_account(&client).await?;
    let issue = TransactionConfig::signed_by(&issuer).timeout(120);

    // The issuer must enable both flags before the holder opens the trustline.
    let flags = AccountFlags::RevocableFlag as u32 | AccountFlags::ClawbackEnabledFlag as u32;
    let settings = Operation {
        source_account: None,
        body: OperationBody::SetOptions(SetOptionsOp {
            set_flags: Some(flags),
            ..Default::default()
        }),
    };
    println!("Enabling clawback for new trustlines…");
    client.classic(issue.clone().operation(settings)).await?;

    // This trustline inherits the clawback flag from the issuer.
    let asset = client.asset(issued_asset("RECALL", issuer.public_key())?);
    let trust = TransactionConfig::signed_by(&holder).timeout(120);
    asset.change_trust("1000", trust).await?;
    println!("Issuing 10 RECALL…");
    asset.mint(holder.public_key(), "10", issue.clone()).await?;

    // Only the issuer signs the clawback. The operation destroys the specified units.
    println!("Clawing back 3 RECALL…");
    asset.clawback(holder.public_key(), "3", issue).await?;
    let remaining = Amount::from_stroops(asset.balance(&holder.public_key()).await?)?;
    println!(
        "Holder balance after clawback {} RECALL",
        asset.format_amount(remaining)
    );
    assert_eq!(remaining, "7".parse()?);
    Ok(())
}
