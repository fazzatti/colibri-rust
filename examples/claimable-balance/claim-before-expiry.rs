use colibri_examples::{ExampleResult, funded_account, network};
use stellar_colibri::{
    Client, TransactionConfig, predicates,
    xdr::{CreateClaimableBalanceResult, OperationResultTr},
};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let sender = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;

    // The recipient has ten minutes from creation. The complementary predicate then lets the sender recover the funds.
    let before = predicates::before_relative_time(600)?;
    let claimants = vec![
        predicates::claimant(recipient.public_key(), before.clone())?,
        predicates::claimant(sender.public_key(), predicates::not(before)?)?,
    ];

    // Creating the balance removes one XLM from the sender until an eligible claimant claims it.
    println!("Creating a one-XLM claimable balance…");
    let create = TransactionConfig::signed_by(&sender).timeout(120);
    let created = client
        .native_xlm()
        .create_claimable_balance("1", claimants, create)
        .await?;
    let outcome = &created.operations[0].result;
    let OperationResultTr::CreateClaimableBalance(CreateClaimableBalanceResult::Success(id)) =
        outcome
    else {
        return Err("Expected a created claimable balance".into());
    };
    println!("Created balance {id}");

    // Claiming consumes the ledger entry. The sender's fallback can no longer be used.
    let claim = predicates::claim(id.clone(), recipient.public_key());
    let receive = TransactionConfig::signed_by(&recipient).timeout(120);
    let receipt = client.classic(receive.operation(claim)).await?;
    println!(
        "Recipient claimed before expiry {}",
        receipt.submission.hash
    );
    Ok(())
}
