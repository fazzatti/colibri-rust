use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{Client, Signers, TransactionConfig, asset::issued_asset, wrap_sponsorship};

#[tokio::main]
async fn main() -> ExampleResult {
    // The issuer also sponsors the extra XLM reserve required by the holder's new trustline.
    let client = Client::new(network()?)?;
    let sponsor = funded_account(&client).await?;
    let holder = funded_account(&client).await?;
    let asset = client.asset(issued_asset("DEMO", sponsor.public_key())?);

    // Set the operation source explicitly so the holder owns the trustline.
    let trust = asset.change_trust_operation("1000", Some(holder.public_key().into()))?;
    let operations = wrap_sponsorship(sponsor.public_key(), holder.public_key(), [trust]);

    // The sponsor begins sponsorship. The holder accepts by creating the trustline and ending sponsorship.
    let signers = Signers::from(sponsor.clone()).with_keypair(holder.clone());
    let config = TransactionConfig::new(sponsor.public_key())
        .with_signers(signers)
        .timeout(60);
    println!("Submitting the three operations together…");
    let receipt = client.classic(config.operations(operations)).await?;
    println!("Confirmed sponsored trustline {}", receipt.submission.hash);
    println!("Operation count {}", receipt.operations.len());

    // Read the holder's ledger entry to inspect the asset, balance and limit in native units.
    let line = asset
        .get_trustline(&holder.public_key())
        .await?
        .ok_or("Trustline is missing")?;
    println!("Trustline owner {}", line.account_id);
    println!("Asset {asset}");
    println!("Balance {} of {} stroops", line.balance, line.limit);
    assert_eq!(line.account_id, holder.public_key());
    assert_eq!(receipt.operations.len(), 3);
    Ok(())
}
