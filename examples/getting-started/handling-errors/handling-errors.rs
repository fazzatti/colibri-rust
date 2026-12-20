use colibri_examples::ExampleResult;
use stellar_colibri::{
    Client, LocalSigner, NetworkConfig, StellarAssetContract, TransactionConfig, TransactionFee,
    error::codes::BTX_002,
};

#[tokio::main]
async fn main() -> ExampleResult {
    // Deliberately submit an invalid fee to the builder. This lesson needs no funded accounts.
    let client = Client::new(NetworkConfig::testnet())?;
    let xlm = StellarAssetContract::native_xlm(client)?;
    let sender = LocalSigner::generate_random();
    let receiver = LocalSigner::generate_random();
    let invalid = TransactionConfig::signed_by(&sender)
        .fee(TransactionFee::Base(0))
        .timeout(30);

    // Match the stable error family. Propagate every unexpected failure to the caller.
    let error = match xlm
        .transfer(&sender.address(), &receiver.address(), 10_000_000, invalid)
        .await
    {
        Err(error) if error.is(BTX_002) => error,
        Err(other) => return Err(other.into()),
        Ok(_) => return Err("A zero base fee should have failed before signing".into()),
    };

    // The same error is useful for both a human message and a machine-readable report.
    println!("Matched {} ({})", error.name, BTX_002.condition);
    println!("Domain {} from {}", error.domain, error.source);
    println!("{}", error.message);
    println!("{}", error.details.as_deref().unwrap_or_default());

    // Public input context explains which account and bid the builder rejected.
    let data = error.data().ok_or("Expected build context")?;
    println!(
        "Base fee {} for {}",
        data["input"]["baseFee"], data["input"]["source"]
    );

    // Guidance can be shown to a user without parsing the error text.
    let diagnostic = error
        .diagnostic
        .as_ref()
        .ok_or("Expected a fee diagnostic")?;
    println!("Cause {}", diagnostic.root_cause);
    println!("Suggestion {}", diagnostic.suggestion);
    println!("Further reading {:?}", diagnostic.materials);
    println!("{}", serde_json::to_string_pretty(&error)?);
    Ok(())
}
