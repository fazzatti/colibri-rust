//! Close a fixed number of ledgers and observe the configured time per close.
use colibri_examples::ExampleResult;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

fn main() -> ExampleResult {
    let env = StellarEnv::with_config(EnvConfig {
        sequence: 40,
        timestamp: 1_700_000_000,
        close_seconds: 7,
        ..EnvConfig::default()
    })?;
    let height = env.advance_ledgers(3)?;
    assert_eq!(height, 43);
    assert_eq!(env.header().scp_value.close_time.0, 1_700_000_021);

    // Even a close with no included transactions advances the height.
    let receipts = env.close_ledger()?;
    assert!(receipts.is_empty());
    assert_eq!(env.header().ledger_seq, 44);
    assert_eq!(env.header().scp_value.close_time.0, 1_700_000_028);
    println!("Reached ledger 44 after 28 simulated seconds");
    Ok(())
}
