//! Extend a live entry before expiry with ExtendFootprintTtl.
#[path = "support/footprint.rs"]
mod footprint;
#[path = "support/storage.rs"]
mod storage;

use colibri_examples::ExampleResult;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv, xdr::*};

fn main() -> ExampleResult {
    let env = StellarEnv::with_config(EnvConfig {
        sequence: 40,
        ..Default::default()
    })?;
    let data = storage::data(ContractDataDurability::Persistent);
    let key = data.to_key();
    env.put_entry(data.clone(), Some(42))?;
    assert_eq!(footprint::last_live(&env, &key)?, 42);

    // extend_to is relative to the inclusion ledger. The value is read-only.
    let receipt = footprint::submit(
        &env,
        OperationBody::ExtendFootprintTtl(ExtendFootprintTtlOp {
            extend_to: 500,
            ..Default::default()
        }),
        LedgerFootprint {
            read_only: vec![key.clone()].try_into()?,
            ..Default::default()
        },
    )?;
    let until = footprint::last_live(&env, &key)?;
    assert_eq!(until, receipt.ledger + 500);
    env.advance_ledgers(2)?;
    assert_eq!(env.header().ledger_seq, 43);
    assert_eq!(env.entry(&key), Some(data));
    println!("The original value survived ledger 42. Its last live ledger is now {until}.");
    Ok(())
}
