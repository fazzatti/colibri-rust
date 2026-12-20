use colibri_examples::{ExampleResult, funded_account, network};
use serde_json::json;
use std::time::Duration;
use stellar_colibri::{
    Client, Ledger, TransactionConfig, predicates, transaction,
    xdr::{CreateClaimableBalanceResult, OperationResultTr},
};
use tokio::time::{Instant, sleep};

#[tokio::main]
async fn main() -> ExampleResult {
    let client = Client::new(network()?)?;
    let sender = funded_account(&client).await?;
    let recipient = funded_account(&client).await?;
    let send = TransactionConfig::signed_by(&sender).timeout(120);

    // An absolute deadline applies to ledger close time. At that instant the refund predicate becomes true.
    let deadline = i64::try_from(transaction::unix_seconds())? + 30;
    let before = predicates::before_absolute_time(deadline)?;
    let claimants = vec![
        predicates::claimant(recipient.public_key(), before.clone())?,
        predicates::claimant(sender.public_key(), predicates::not(before)?)?,
    ];
    let created = client
        .native_xlm()
        .create_claimable_balance("1", claimants, send.clone())
        .await?;
    let outcome = &created.operations[0].result;
    let OperationResultTr::CreateClaimableBalance(CreateClaimableBalanceResult::Success(id)) =
        outcome
    else {
        return Err("Expected a created claimable balance".into());
    };
    println!("Created balance {id}. Waiting for ledger time {deadline}.");

    // Check network time instead of assuming the local clock agrees with Stellar Core.
    let stop = Instant::now() + Duration::from_secs(120);
    loop {
        let latest = client.rpc().latest_ledger().await?;
        let query = json!({"startLedger": latest.sequence, "pagination": {"limit": 1}});
        let page = client.rpc().request("getLedgers", query).await?;
        if let Some(entry) = page["ledgers"].get(0) {
            let ledger = Ledger::from_json(entry.clone(), Some(client.passphrase()))?;
            println!(
                "Ledger {} closed at {}",
                ledger.sequence(),
                ledger.ledger_close_time()
            );
            if ledger.ledger_close_time() >= deadline {
                break;
            }
        }

        // Bound the wait even if the network stops closing ledgers.
        if Instant::now() >= stop {
            return Err("Ledger did not reach the refund deadline".into());
        }
        sleep(Duration::from_secs(2)).await;
    }

    // Expiry makes the sender eligible. Reclaiming still requires a signed transaction.
    let refund = predicates::claim(id.clone(), sender.public_key());
    let receipt = client.classic(send.operation(refund)).await?;
    println!("Sender reclaimed after expiry {}", receipt.submission.hash);
    Ok(())
}
