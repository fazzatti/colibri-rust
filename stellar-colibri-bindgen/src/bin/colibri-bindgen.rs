//! Generate an off-chain Colibri Rust client from a contract specification.
use std::process::ExitCode;
use stellar_colibri_bindgen::{
    CBG_005,
    cli::{Terminal, run_cli},
};
#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match run_cli(&args, &mut Terminal::default()).await {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            if e.is(CBG_005) {
                ExitCode::from(130)
            } else {
                ExitCode::FAILURE
            }
        }
    }
}
