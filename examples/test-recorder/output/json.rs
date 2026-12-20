use colibri_examples::ExampleResult;
use colibri_examples_test_recorder::output_directory;
use stellar_colibri_testkit::recorder::cli;

fn main() -> ExampleResult {
    // Keep the native runner verdicts and observation journals for later aggregation.
    let directory = output_directory();
    let status = cli::main(&[
        "run".into(),
        "--out".into(),
        directory.clone(),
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
    println!("Inspect {directory}/report.json");
    std::process::exit(status)
}
