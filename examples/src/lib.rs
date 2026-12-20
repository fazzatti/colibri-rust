//! Network selection shared by the examples. Each lesson makes its own SDK calls.
use std::env::{self, VarError};
use stellar_colibri::{Client, LocalSigner, NetworkConfig, network::Endpoints};

pub type ExampleResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// Public Testnet is the default. A local StellarQuickstart exports matching
/// RPC, passphrase and Friendbot settings for the same lessons.
pub fn network() -> ExampleResult<NetworkConfig> {
    let setting = match env::var("COLIBRI_QUICKSTART_NETWORK") {
        Err(VarError::NotPresent) => {
            eprintln!("Using Stellar Testnet and test funds.");
            return Ok(NetworkConfig::testnet());
        }
        value => value?,
    };
    let details: serde_json::Value = serde_json::from_str(&setting)?;
    let passphrase = details["networkPassphrase"]
        .as_str()
        .ok_or("Missing network passphrase")?;
    if passphrase != "Standalone Network ; February 2017" {
        return Err("Expected a standalone StellarQuickstart network".into());
    }
    let endpoints: Endpoints = serde_json::from_value(details.clone())?;
    eprintln!("Using the local StellarQuickstart network.");
    Ok(NetworkConfig::custom(passphrase).with_endpoints(endpoints))
}

/// Incidental setup in the advanced lessons. See getting-started/native-payment
/// for the steps to create an account with Friendbot.
pub async fn funded_account(client: &Client) -> stellar_colibri::Result<LocalSigner> {
    let signer = LocalSigner::generate_random();
    println!("Requesting test funds for {}", signer.public_key());
    client.fund(&signer.public_key()).await?;
    Ok(signer)
}
