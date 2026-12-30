//! Restore an archived persistent value through a signed RestoreFootprint transaction.
#[path = "support/footprint.rs"]
mod footprint;
#[path = "support/storage.rs"]
mod storage;

use colibri_examples::ExampleResult;
use stellar_colibri_testkit::env::{EnvConfig, NetworkPreset, StellarEnv, xdr::*};

fn main() -> ExampleResult {
    let env = StellarEnv::with_config(EnvConfig {
        sequence: 45,
        preset: Some(NetworkPreset::Testnet),
        ..Default::default()
    })?;
    let data = storage::data(ContractDataDurability::Persistent);
    let key = data.to_key();
    env.put_archived_entry(data.clone(), 44)?;
    assert!(env.entry(&key).is_none());
    assert_eq!(env.archived_entry(&key).as_ref(), Some(&data));

    let receipt = footprint::submit(
        &env,
        OperationBody::RestoreFootprint(RestoreFootprintOp::default()),
        LedgerFootprint {
            read_write: vec![key.clone()].try_into()?,
            ..Default::default()
        },
    )?;
    assert!(env.archived_entry(&key).is_none());
    assert_eq!(
        env.entry(&key).ok_or("Missing restored entry")?.data,
        data.data
    );

    let Some(ConfigSettingEntry::StateArchival(policy)) =
        env.setting(ConfigSettingId::StateArchival)
    else {
        return Err("Missing archival policy".into());
    };
    let until = footprint::last_live(&env, &key)?;
    assert_eq!(until, receipt.ledger + policy.min_persistent_ttl - 1);
    assert!(receipt.result.fee_charged > receipt.inclusion_rate);
    println!(
        "Restored the value through ledger {until} for {} stroops",
        receipt.result.fee_charged
    );
    Ok(())
}
