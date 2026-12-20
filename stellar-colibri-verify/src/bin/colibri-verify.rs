//! Verify a Stellar contract build and report its outcome via the process exit code.
use std::process::ExitCode;
use stellar_colibri_verify::cli::run_build_verification_cli;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    ExitCode::from(run_build_verification_cli(&args).await as u8)
}
