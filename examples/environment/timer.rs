//! Let a Tokio task drive the ledger while a client polls for confirmations.
use colibri_examples::ExampleResult;
use std::time::Duration;
use stellar_colibri_testkit::env::{CloseMode, EnvConfig, StellarEnv};
use tokio::time::{sleep, timeout};

#[tokio::main]
async fn main() -> ExampleResult {
    let env = StellarEnv::with_config(EnvConfig {
        close_seconds: 5,
        timestamp: 1_700_000_000,
        ..EnvConfig::default()
    })?;
    let start = env.header();
    let timer = env.interval(Duration::from_millis(20))?;
    // Wait for a condition, with a real deadline if the task stops progressing.
    let observed = timeout(Duration::from_secs(5), async {
        loop {
            let header = env.header();
            if header.ledger_seq >= start.ledger_seq + 2 {
                break header;
            }
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await?;
    drop(timer);
    let ticks = observed.ledger_seq - start.ledger_seq;
    assert_eq!(
        observed.scp_value.close_time.0,
        start.scp_value.close_time.0 + u64::from(ticks) * 5
    );
    assert_eq!(env.config().mode, CloseMode::Manual);
    env.set_mode(CloseMode::Auto);
    println!("Observed {ticks} closes with five simulated seconds per tick");
    Ok(())
}
