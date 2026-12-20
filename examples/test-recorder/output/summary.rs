use colibri_examples::ExampleResult;
use stellar_colibri_testkit::recorder::cli;

fn main() -> ExampleResult {
    // Run both test files, reconcile native Rust verdicts and discard the temporary evidence.
    let status = cli::main(&[
        "run".into(),
        "--summary".into(),
        "--".into(),
        "cargo".into(),
        "test".into(),
        "--locked".into(),
        "-p".into(),
        env!("CARGO_PKG_NAME").into(),
        "--test".into(),
        "classic".into(),
        "--test".into(),
        "token".into(),
        "--".into(),
        "--ignored".into(),
        "--nocapture".into(),
    ])?;
    std::process::exit(status)
}
