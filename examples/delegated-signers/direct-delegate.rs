mod deploy;
use colibri_examples::{ExampleResult, funded_account, network};
use serde_json::json;
use stellar_colibri::{
    Client, Signers, TransactionConfig, TransactionFee, signer::DelegatedSigner, xdr::ScAddress,
};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    deploy::require_delegation(&client).await?;
    let admin = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;
    let leaf = funded_account(&client).await?;
    let payer = TransactionConfig::signed_by(&admin)
        .fee(TransactionFee::Base(10_000_000))
        .timeout(120);

    // Only the configured Ed25519 account may authorize a withdrawal from this contract.
    let template = deploy::upload(&client, deploy::ACCOUNT, &payer).await?;
    let account = deploy::instance(&template, &[leaf.address()], &payer).await?;
    let address = ScAddress::Contract(account.id()?.clone());

    // Describe the authorization tree separately from the payer's transaction signature.
    let delegate = DelegatedSigner::new(leaf.address()).with_signer(leaf);
    let root = DelegatedSigner::new(address.clone()).with_delegates(vec![delegate])?;

    // Fund the contract with two XLM. The admin's role here is separate from the delegate's permission.
    let xlm = client.native_xlm().to_contract()?;
    xlm.deploy(payer.clone()).await?;
    println!("Depositing 2 XLM into {address}…");
    xlm.transfer(&admin.address(), &address, 20_000_000, payer.clone())
        .await?;
    let before = xlm.balance(&address).await?;
    println!("Balance before withdrawal {before} stroops");

    // Colibri collects the delegate signature and enforces the complete tree in a second simulation.
    let signers = Signers::from(admin).with_auth(root);
    let args = json!({"token": xlm.id().to_string(), "to": recipient.public_key().to_string(), "amount":"10000000"});
    let withdrawal = account
        .invoke("withdraw", &args, payer.with_signers(signers))
        .await?;
    println!("Direct withdrawal {}", withdrawal.hash);

    // Check the contract balance after the ledger closes.
    let after = xlm.balance(&address).await?;
    println!("Balance after withdrawal {after} stroops");
    assert_eq!(before - after, 10_000_000);
    Ok(())
}
