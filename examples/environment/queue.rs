//! Observe admission, duplicate detection and confirmation as distinct steps.
#[path = "support/payment.rs"]
mod payment;

use colibri_examples::ExampleResult;
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{Admission, CloseMode, StellarEnv};

fn main() -> ExampleResult {
    let env = StellarEnv::new();
    env.set_mode(CloseMode::Manual);
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    let start = env.fund(&payee)?.balance;
    let tx = payment::signed(&env, &payee, 50)?;
    let Admission::Pending(hash) = env.submit(tx.clone())? else {
        return Err("Payment did not enter the queue".into());
    };
    assert_eq!(env.submit(tx)?, Admission::Duplicate(hash));
    let other = payment::signed(&env, &payee, 51)?;
    assert!(matches!(env.submit(other)?, Admission::TryAgainLater(_)));
    assert_eq!(env.pending().len(), 1);
    assert!(env.receipt(&hash).is_none());
    assert_eq!(env.balance(&payee), Some(start));

    let included = env.close_ledger()?;
    assert_eq!(included.len(), 1);
    assert_eq!(included[0].hash, hash);
    assert!(included[0].is_success());
    assert!(env.pending().is_empty());
    assert_eq!(env.balance(&payee), Some(start + 50));
    println!("The duplicate did not pay twice. The recipient gained 50 stroops.");
    Ok(())
}
