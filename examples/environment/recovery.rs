//! Resolve a lost submission response without constructing a second payment.
#[path = "support/payment.rs"]
mod payment;

use colibri_examples::ExampleResult;
use serde_json::json;
use stellar_colibri::{LocalSigner, signer::transaction_hash};
use stellar_colibri_testkit::env::{
    EnvError, RpcFault, StellarEnv,
    xdr::{Hash, Limits, WriteXdr},
};

fn main() -> ExampleResult {
    let env = StellarEnv::new();
    let recipient = LocalSigner::from_seed([2; 32]).public_key();
    let before = env.fund(&recipient)?.balance;
    let signed = payment::signed(&env, &recipient, 100)?;
    let hash = transaction_hash(&signed, &env.config().passphrase)?;
    let request = json!({"transaction": signed.to_xdr_base64(Limits::none())?});
    let query = json!({"hash": Hash(hash).to_string()});

    // The first attempt never reaches the queue.
    env.fail_next(RpcFault::Unavailable);
    assert!(matches!(
        env.rpc("sendTransaction", request.clone()),
        Err(EnvError::Io(_))
    ));
    assert_eq!(
        env.rpc("getTransaction", query.clone())?["status"],
        "NOT_FOUND"
    );
    assert_eq!(env.balance(&recipient), Some(before));

    // The exact same signed bytes now commit, but the response is lost.
    env.fail_next(RpcFault::LostResponse);
    assert!(matches!(
        env.rpc("sendTransaction", request),
        Err(EnvError::Io(_))
    ));
    let confirmed = env.rpc("getTransaction", query)?;
    assert_eq!(confirmed["status"], "SUCCESS");
    assert_eq!(env.balance(&recipient), Some(before + 100));
    println!(
        "Recovered the original payment in ledger {}",
        confirmed["ledger"]
    );
    Ok(())
}
