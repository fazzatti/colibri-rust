use colibri_examples::{ExampleResult, network};
use stellar_colibri::{
    Client, LocalSigner, StellarAssetContract, TransactionConfig, TransactionFee,
};

#[tokio::main]
async fn main() -> ExampleResult {
    // The Stellar Asset Contract exposes the same native balances to Soroban and classic payments.
    let client = Client::new(network()?)?;
    let sender = LocalSigner::generate_random();
    let receiver = LocalSigner::generate_random();
    println!("Funding sender {}", sender.public_key());
    client.fund(&sender.public_key()).await?;
    println!("Funding receiver {}", receiver.public_key());
    client.fund(&receiver.public_key()).await?;

    // A fresh standalone ledger needs the native contract. Deployment reuses an existing one.
    let xlm = StellarAssetContract::native_xlm(client)?;
    let config = TransactionConfig::signed_by(&sender)
        .fee(TransactionFee::Base(100_000))
        .timeout(30);
    println!("Resolving the XLM contract {}", xlm.id());
    xlm.deploy(config.clone()).await?;

    // Balance reads simulate the contract call without submitting a transaction.
    let before = xlm.balance(&receiver.address()).await?;
    println!("Receiver before transfer {before} stroops");

    // The native contract uses seven decimal places. The sender pays the network fee separately.
    let amount = 50 * 10_000_000;
    println!("Invoking transfer for 50 XLM…");
    let receipt = xlm
        .transfer(&sender.address(), &receiver.address(), amount, config)
        .await?;

    // Query confirmed state to verify the change from the receiver's perspective.
    let after = xlm.balance(&receiver.address()).await?;
    println!("Receiver after transfer {after} stroops");
    println!("Confirmed {} in ledger {}", receipt.hash, receipt.ledger);
    assert_eq!(after - before, amount);
    Ok(())
}
