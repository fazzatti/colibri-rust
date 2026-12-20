use colibri_examples::ExampleResult;
use colibri_examples_test_recorder::output_directory;
use stellar_colibri_testkit::recorder::cli;

fn main() -> ExampleResult {
    // Save the machine-readable evidence and a standalone HTML view of the same run.
    let directory = output_directory();
    let status = cli::main(&[
        "run".into(),
        "--summary".into(),
        "--out".into(),
        directory.clone(),
        "--html".into(),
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
    println!("Open {directory}/report.html");
    std::process::exit(status)
}
