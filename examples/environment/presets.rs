//! Compare offline protocol settings without connecting to the named networks.
use colibri_examples::ExampleResult;
use stellar_colibri_testkit::env::{
    EnvConfig, NetworkPreset, StellarEnv,
    xdr::{ConfigSettingEntry, ConfigSettingId},
};

fn main() -> ExampleResult {
    for (preset, operations, temporary, persistent) in [
        (NetworkPreset::Quickstart, 100, 720, 120_960),
        (NetworkPreset::Testnet, 200, 720, 120_960),
        (NetworkPreset::Mainnet, 1_000, 17_280, 2_073_600),
    ] {
        let env = StellarEnv::for_network(preset);
        assert_eq!(env.config().passphrase, EnvConfig::default().passphrase);
        assert_eq!(env.header().max_tx_set_size, operations);
        let Some(ConfigSettingEntry::StateArchival(policy)) =
            env.setting(ConfigSettingId::StateArchival)
        else {
            return Err("Missing archival policy".into());
        };
        assert_eq!(policy.min_temporary_ttl, temporary);
        assert_eq!(policy.min_persistent_ttl, persistent);
        println!(
            "{preset:?} permits {operations} classic operations per close. Persistent TTL starts at {persistent} ledgers."
        );
    }
    Ok(())
}
