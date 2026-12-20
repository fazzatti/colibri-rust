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

    // Upload the recursive code once. The two instances have distinct addresses and policies.
    let wasm = include_bytes!("contracts/artifacts/recursive_delegate_account_contract.wasm");
    let recursive = deploy::upload(&client, wasm, &payer).await?;
    let inner = deploy::instance(&recursive, &[leaf.address()], &payer).await?;
    let inner_id = ScAddress::Contract(inner.id()?.clone());

    // The outer contract recognizes the inner contract. The asset account recognizes only the outer one.
    let outer = deploy::instance(&recursive, std::slice::from_ref(&inner_id), &payer).await?;
    let outer_id = ScAddress::Contract(outer.id()?.clone());
    let template = deploy::upload(&client, deploy::ACCOUNT, &payer).await?;
    let account = deploy::instance(&template, std::slice::from_ref(&outer_id), &payer).await?;
    let address = ScAddress::Contract(account.id()?.clone());

    // Include every hop in the signed authorization branch, in the order expected by the deployed contracts.
    let leaf_signer = DelegatedSigner::new(leaf.address()).with_signer(leaf);
    let inner_signer = DelegatedSigner::new(inner_id).with_delegates(vec![leaf_signer])?;
    let outer_signer = DelegatedSigner::new(outer_id).with_delegates(vec![inner_signer])?;
    let root = DelegatedSigner::new(address.clone()).with_delegates(vec![outer_signer])?;

    // Fund the asset account independently of the nested contracts.
    let xlm = client.native_xlm().to_contract()?;
    xlm.deploy(payer.clone()).await?;
    println!("Depositing 2 XLM into {address}…");
    xlm.transfer(&admin.address(), &address, 20_000_000, payer.clone())
        .await?;
    let before = xlm.balance(&address).await?;
    println!("Balance before withdrawal {before} stroops");

    // During enforcement the authorization proceeds through both nested contracts to the leaf.
    let signers = Signers::from(admin).with_auth(root);
    let args = json!({"token": xlm.id().to_string(), "to": recipient.public_key().to_string(), "amount":"10000000"});
    let withdrawal = account
        .invoke("withdraw", &args, payer.with_signers(signers))
        .await?;
    println!("Nested withdrawal {}", withdrawal.hash);
    let after = xlm.balance(&address).await?;
    println!("Balance after withdrawal {after} stroops");
    assert_eq!(before - after, 10_000_000);
    Ok(())
}
