//! Cross the last live ledger for temporary and persistent data.
#[path = "support/storage.rs"]
mod storage;

use colibri_examples::ExampleResult;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv, xdr::ContractDataDurability::*};

fn main() -> ExampleResult {
    let env = StellarEnv::with_config(EnvConfig {
        sequence: 40,
        ..Default::default()
    })?;
    let temporary = storage::data(Temporary);
    let persistent = storage::data(Persistent);
    for entry in [&temporary, &persistent] {
        env.put_entry(entry.clone(), Some(42))?;
    }

    env.advance_time(86_400)?;
    assert_eq!(env.advance_ledgers(2)?, 42);
    for entry in [&temporary, &persistent] {
        assert_eq!(env.entry(&entry.to_key()).as_ref(), Some(entry));
    }

    env.close_ledger()?;
    for entry in [&temporary, &persistent] {
        assert!(env.entry(&entry.to_key()).is_none());
    }
    assert!(env.archived_entry(&temporary.to_key()).is_none());
    assert_eq!(env.archived_entry(&persistent.to_key()), Some(persistent));
    println!("At ledger 43 the temporary value is gone. The persistent value can be restored.");
    Ok(())
}
