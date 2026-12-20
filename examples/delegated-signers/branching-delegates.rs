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
    let leaf_a = funded_account(&client).await?;
    let leaf_b = funded_account(&client).await?;
    let payer = TransactionConfig::signed_by(&admin)
        .fee(TransactionFee::Base(10_000_000))
        .timeout(120);

    // Each branch has its own custom account and its own independent Ed25519 key.
    let wasm = include_bytes!("contracts/artifacts/recursive_delegate_account_contract.wasm");
    let recursive = deploy::upload(&client, wasm, &payer).await?;
    let branch_a = deploy::instance(&recursive, &[leaf_a.address()], &payer).await?;
    let branch_b = deploy::instance(&recursive, &[leaf_b.address()], &payer).await?;
    let a = ScAddress::Contract(branch_a.id()?.clone());
    let b = ScAddress::Contract(branch_b.id()?.clone());

    // The root account requires both branches. A single branch would leave a missing delegate.
    let template = deploy::upload(&client, deploy::ACCOUNT, &payer).await?;
    let account = deploy::instance(&template, &[a.clone(), b.clone()], &payer).await?;
    let address = ScAddress::Contract(account.id()?.clone());

    // Compose each signer separately so its credential stays bound to the correct branch.
    let signer_a = DelegatedSigner::new(leaf_a.address()).with_signer(leaf_a);
    let signer_b = DelegatedSigner::new(leaf_b.address()).with_signer(leaf_b);
    let first = DelegatedSigner::new(a).with_delegates(vec![signer_a])?;
    let second = DelegatedSigner::new(b).with_delegates(vec![signer_b])?;
    let root = DelegatedSigner::new(address.clone()).with_delegates(vec![first, second])?;

    // Deposit two XLM under the joint policy.
    let xlm = client.native_xlm().to_contract()?;
    xlm.deploy(payer.clone()).await?;
    println!("Depositing 2 XLM into {address}…");
    xlm.transfer(&admin.address(), &address, 20_000_000, payer.clone())
        .await?;
    let before = xlm.balance(&address).await?;
    println!("Balance before withdrawal {before} stroops");

    // Enforcing simulation checks both signatures and the complete tree before submission.
    let signers = Signers::from(admin).with_auth(root);
    let args = json!({"token": xlm.id().to_string(), "to": recipient.public_key().to_string(), "amount":"10000000"});
    let withdrawal = account
        .invoke("withdraw", &args, payer.with_signers(signers))
        .await?;
    println!("Joint withdrawal {}", withdrawal.hash);
    let after = xlm.balance(&address).await?;
    println!("Balance after withdrawal {after} stroops");
    assert_eq!(before - after, 10_000_000);
    Ok(())
}
