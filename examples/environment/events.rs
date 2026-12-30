//! Read just the transfer event from a classic payment.
#[path = "support/payment.rs"]
mod payment;

use colibri_examples::ExampleResult;
use serde_json::json;
use stellar_colibri::{Event, LocalSigner};
use stellar_colibri_testkit::env::{StellarEnv, xdr::*};

fn main() -> ExampleResult {
    let env = StellarEnv::new();
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    env.fund(&payee)?;
    let receipt = env.execute(payment::signed(&env, &payee, 10_000_000)?)?;
    assert!(receipt.is_success());

    // The wire format uses an XDR symbol. ** allows the remaining topics.
    let transfer = ScVal::Symbol(ScSymbol("transfer".try_into()?)).to_xdr_base64(Limits::none())?;
    let page = env.rpc(
        "getEvents",
        json!({
            "startLedger": receipt.ledger,
            "filters": [{"type": "contract", "topics": [[transfer, "**"]]}]
        }),
    )?;
    let rows = page["events"].as_array().ok_or("Missing event list")?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["txHash"], Hash(receipt.hash).to_string());
    let event = Event::from_json(rows[0].clone())?;
    assert_eq!(event.ledger, receipt.ledger);
    println!(
        "Matched the transfer in ledger {} and excluded the fee event",
        event.ledger
    );
    Ok(())
}
