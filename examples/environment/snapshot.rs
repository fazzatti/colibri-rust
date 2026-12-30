//! Save a checkpoint to a new file and restore independent test cases from it.
use colibri_examples::ExampleResult;
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{EnvConfig, Snapshot, StellarEnv};

fn main() -> ExampleResult {
    let env = StellarEnv::with_config(EnvConfig {
        sequence: 50,
        timestamp: 1_700_000_000,
        ..EnvConfig::default()
    })?;
    let account = LocalSigner::from_seed([3; 32]).public_key();
    env.create_account(&account, 70_000_000)?;
    let checkpoint = env.snapshot();

    // The directory is removed at the end of this example. Use your own fresh
    // path to keep a trusted test fixture between runs.
    let directory = tempfile::tempdir()?;
    let file = directory.path().join("funded.json");
    checkpoint.save(&file)?;
    env.advance_ledgers(4)?;
    assert!(env.snapshot().save(&file).is_err());

    let loaded = Snapshot::load(&file)?;
    let resumed = loaded.restore();
    assert_eq!(resumed.balance(&account), Some(70_000_000));
    assert_eq!(resumed.header().ledger_seq, 50);
    resumed.advance_ledgers(1)?;
    assert_eq!(resumed.header().ledger_seq, 51);
    assert_eq!(env.header().ledger_seq, 54);
    assert_eq!(loaded.restore().header().ledger_seq, 50);
    println!("The saved ledger stays at 50 across independent restores");
    Ok(())
}
