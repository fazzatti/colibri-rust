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

    // Require issuer approval for every new trustline. Revocable lets us withdraw approval later.
    let flags = AccountFlags::RequiredFlag as u32 | AccountFlags::RevocableFlag as u32;
    let settings = Operation {
        source_account: None,
        body: OperationBody::SetOptions(SetOptionsOp {
            set_flags: Some(flags),
            ..Default::default()
        }),
    };
    println!("Setting the issuer's authorization policy…");
    client.classic(issue.clone().operation(settings)).await?;

    // The holder can create a trustline before the issuer authorizes it.
    let asset = client.asset(issued_asset("PERMIT", issuer.public_key())?);
    let trust = TransactionConfig::signed_by(&holder).timeout(120);
    asset.change_trust("1000", trust).await?;
    let initial = asset.authorized(&holder.public_key()).await?;
    println!("Initially authorized {initial}");
    assert!(!initial);

    // Grant approval before minting to the trustline.
    println!("Authorizing the trustline and minting 10 PERMIT…");
    asset
        .set_authorized(&holder.public_key(), true, issue.clone())
        .await?;
    asset.mint(holder.public_key(), "10", issue.clone()).await?;
    let balance = Amount::from_stroops(asset.balance(&holder.public_key()).await?)?;
    println!("Balance {} PERMIT", asset.format_amount(balance));

    // Revoking authorization freezes transfers while leaving the balance on the trustline.
    asset
        .set_authorized(&holder.public_key(), false, issue)
        .await?;
    let authorized = asset.authorized(&holder.public_key()).await?;
    println!("Authorized after revocation {authorized}");
    assert!(!authorized);
    assert_eq!(
        asset.balance(&holder.public_key()).await?,
        balance.stroops()
    );
    Ok(())
}
