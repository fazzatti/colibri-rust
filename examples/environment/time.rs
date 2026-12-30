//! Jump ahead without closing a ledger or waiting on the wall clock.
use colibri_examples::ExampleResult;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

fn main() -> ExampleResult {
    let env = StellarEnv::with_config(EnvConfig {
        timestamp: 1_700_000_000,
        ..EnvConfig::default()
    })?;
    let before = env.header();
    let now = env.advance_time(3_600)?;
    let after = env.header();

    assert_eq!(now, 1_700_003_600);
    assert_eq!(after.scp_value.close_time.0, now);
    assert_eq!(after.ledger_seq, before.ledger_seq);
    println!(
        "Ledger {} is still current at Unix second {now}",
        after.ledger_seq
    );
    Ok(())
}
