//! Run the SDK's existing standalone-network cases over the simulator's HTTP boundary.
//! This is an additional compatibility check. The Quickstart runner still exercises Core.
use std::{
    process::{Command, ExitCode},
    time::Duration,
};
use stellar_colibri_testkit::env::{EnvConfig, NetworkPreset, StellarEnv};

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let env = StellarEnv::with_config(EnvConfig {
        // Match the backend's wall clock while driving future-ledger and expiry tests.
        preset: Some(NetworkPreset::Quickstart),
        close_seconds: 1,
        ..EnvConfig::default()
    })?;
    let server = env.serve().await?;
    let _timer = env.interval(Duration::from_secs(1))?;
    let mut tests = Command::new(env!("CARGO"));
    tests
        .args([
            "test",
            "--locked",
            "-p",
            "stellar-colibri",
            "--test",
            "quickstart",
            "--",
            "--ignored",
            "--test-threads=4",
        ])
        .env(
            "COLIBRI_QUICKSTART_NETWORK",
            serde_json::to_string(&server.network_config())?,
        );
    if let Ok(filter) = std::env::var("FILTER")
        && !filter.is_empty()
    {
        if filter.starts_with('-') || filter.contains(char::is_whitespace) {
            return Err("FILTER must be a test name or module path".into());
        }
        tests.arg(filter);
    }
    println!(
        "Testing the SDK against the in-memory network at {}",
        server.rpc_url()
    );
    let status = tests.status()?;
    server.shutdown().await;
    Ok(if status.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
