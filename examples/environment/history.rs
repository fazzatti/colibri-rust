//! Resume transaction pagination and distinguish history retention from account state.
#[path = "support/payment.rs"]
mod payment;

use colibri_examples::ExampleResult;
use serde_json::json;
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv, xdr::Hash};

fn main() -> ExampleResult {
    let env = StellarEnv::with_config(EnvConfig {
        history: 2,
        ..Default::default()
    })?;
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    let before = env.fund(&payee)?.balance;
    let first = env.execute(payment::signed(&env, &payee, 10)?)?;
    let second = env.execute(payment::signed(&env, &payee, 20)?)?;
    assert!(first.is_success() && second.is_success());

    let page = env.rpc(
        "getTransactions",
        json!({
            "startLedger": first.ledger, "pagination": {"limit": 1}
        }),
    )?;
    assert_eq!(
        page["transactions"][0]["txHash"],
        Hash(first.hash).to_string()
    );
    // Save the cursor only once this page has been processed.
    let next = env.rpc(
        "getTransactions",
        json!({
            "pagination": {"cursor": page["cursor"], "limit": 1}
        }),
    )?;
    assert_eq!(
        next["transactions"][0]["txHash"],
        Hash(second.hash).to_string()
    );

    env.close_ledger()?;
    assert_eq!(
        env.rpc("getHealth", json!({}))?["oldestLedger"],
        second.ledger
    );
    assert!(env.receipt(&first.hash).is_none());
    assert!(env.receipt(&second.hash).is_some());
    assert_eq!(env.balance(&payee), Some(before + 30));
    println!("The oldest receipt aged out. Both credits remain in the balance.");
    Ok(())
}
