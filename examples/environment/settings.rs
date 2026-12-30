//! Copy the complete Soroban settings from an RPC result, preserving local ledger identity.
use colibri_examples::ExampleResult;
use serde_json::json;
use stellar_colibri_testkit::env::{NetworkPreset, StellarEnv, xdr::ConfigSettingId};

fn main() -> ExampleResult {
    let source = StellarEnv::for_network(NetworkPreset::Mainnet);
    let target = StellarEnv::for_network(NetworkPreset::Quickstart);
    let id = ConfigSettingId::StateArchival;
    assert_ne!(target.setting(id), source.setting(id));
    let header = target.header();
    let config = target.config();

    // Use the same RPC result shape as a read-only getLedgerEntries call.
    let settings = source.rpc("getLedgerEntries", StellarEnv::settings_request())?;
    target.load_settings(&settings)?;
    assert_eq!(target.setting(id), source.setting(id));
    assert_eq!(target.header(), header);
    assert_eq!(target.config(), config);

    let before = target.snapshot().to_json();
    assert!(target.load_settings(&json!({"entries": []})).is_err());
    assert_eq!(target.snapshot().to_json(), before);
    println!("Imported the archival policy while retaining the local header and signing domain");
    Ok(())
}
