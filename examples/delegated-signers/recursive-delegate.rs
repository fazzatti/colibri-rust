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

    // This intermediate contract delegates its authority to a single Ed25519 account.
    let wasm = include_bytes!("contracts/artifacts/recursive_delegate_account_contract.wasm");
    let recursive = deploy::upload(&client, wasm, &payer).await?;
    let delegate = deploy::instance(&recursive, &[leaf.address()], &payer).await?;
    let delegated_to = ScAddress::Contract(delegate.id()?.clone());

    // The asset account trusts only that intermediate contract.
    let template = deploy::upload(&client, deploy::ACCOUNT, &payer).await?;
    let account = deploy::instance(&template, std::slice::from_ref(&delegated_to), &payer).await?;
    let address = ScAddress::Contract(account.id()?.clone());

    // Build the matching signer hierarchy from the signing leaf up to the root.
    let leaf_signer = DelegatedSigner::new(leaf.address()).with_signer(leaf);
    let intermediate = DelegatedSigner::new(delegated_to).with_delegates(vec![leaf_signer])?;
    let root = DelegatedSigner::new(address.clone()).with_delegates(vec![intermediate])?;

    // Deposit two XLM before asking the delegated account to spend one.
    let xlm = client.native_xlm().to_contract()?;
    xlm.deploy(payer.clone()).await?;
    println!("Depositing 2 XLM into {address}…");
    xlm.transfer(&admin.address(), &address, 20_000_000, payer.clone())
        .await?;
    let before = xlm.balance(&address).await?;
    println!("Balance before withdrawal {before} stroops");

    // The admin pays for submission. The contract and its delegate authorize the debit.
    let signers = Signers::from(admin).with_auth(root);
    let args = json!({"token": xlm.id().to_string(), "to": recipient.public_key().to_string(), "amount":"10000000"});
    let withdrawal = account
        .invoke("withdraw", &args, payer.with_signers(signers))
        .await?;
    println!("Recursive withdrawal {}", withdrawal.hash);
    let after = xlm.balance(&address).await?;
    println!("Balance after withdrawal {after} stroops");
    assert_eq!(before - after, 10_000_000);
    Ok(())
}
