use super::*;
use std::process::Command;
const COMMAND: &str = env!("CARGO_BIN_EXE_colibri-verify");

#[test]
fn binary_help_goes_to_standard_output() {
    let result = Command::new(COMMAND).arg("--help").output().unwrap();
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(result.stdout).unwrap().trim(),
        BUILD_VERIFICATION_CLI_HELP
    );
    assert!(result.stderr.is_empty());
}

#[test]
fn binary_malformed_invocation_writes_structured_stderr() {
    let result = Command::new(COMMAND)
        .args(["--json", "--wasm"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stderr).unwrap()["code"],
        "BLDV_109"
    );
    assert!(result.stdout.is_empty());
}

#[test]
fn binary_reads_real_file_and_skips_non_sep58_contracts() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("contract.wasm");
    fs::write(&path, EMPTY).unwrap();
    let result = Command::new(COMMAND)
        .arg("--wasm")
        .arg(path)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(3));
    let output = String::from_utf8(result.stdout).unwrap();
    assert!(output.starts_with("NOT_APPLICABLE"));
    assert!(output.contains(&sha256_hex(EMPTY)));
    assert!(result.stderr.is_empty());
}

#[test]
fn binary_requires_explicit_token_environment() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("contract.wasm");
    fs::write(&path, EMPTY).unwrap();
    let result = Command::new(COMMAND)
        .env_remove("COLIBRI_CLI_TEST_KEY")
        .arg("--wasm")
        .arg(path)
        .args([
            "--github-owner",
            "org",
            "--github-repository",
            "repo",
            "--github-revision",
            "main",
            "--github-token-env",
            "COLIBRI_CLI_TEST_KEY",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .starts_with("ERROR BLDV_128")
    );
}

#[test]
fn binary_never_echoes_the_token() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("contract.wasm");
    fs::write(&path, EMPTY).unwrap();
    let result = Command::new(COMMAND)
        .env("COLIBRI_CLI_TEST_KEY", "test-only-secret")
        .arg("--wasm")
        .arg(path)
        .args([
            "--json",
            "--github-owner",
            "org",
            "--github-repository",
            "repo",
            "--github-revision",
            "main",
            "--github-token-env",
            "COLIBRI_CLI_TEST_KEY",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(3));
    assert!(
        !String::from_utf8(result.stdout)
            .unwrap()
            .contains("test-only-secret")
    );
    assert!(result.stderr.is_empty());
}
#[cfg(unix)]
#[test]
fn non_utf8_env_value_is_a_typed_environment_error() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    let dir = tempdir().unwrap();
    let path = dir.path().join("contract.wasm");
    fs::write(&path, EMPTY).unwrap();
    let result = Command::new(COMMAND)
        .env("COLIBRI_CLI_TEST_KEY", OsString::from_vec(vec![255]))
        .arg("--wasm")
        .arg(path)
        .args([
            "--github-owner",
            "org",
            "--github-repository",
            "repo",
            "--github-revision",
            "main",
            "--github-token-env",
            "COLIBRI_CLI_TEST_KEY",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .starts_with("ERROR BLDV_127")
    );
}

#[tokio::test]
async fn default_streams_can_be_used_as_an_embedded_command() {
    let exit = run_build_verification_cli(&args(&["--wasm", "definitely-absent.wasm"])).await;
    assert_eq!(exit, Exit::Failed);
}

#[test]
fn terminal_exposes_a_raw_progress_writer() {
    let output = Terminal.raw_writer().unwrap();
    output("");
}
struct Minimal;
impl BuildVerificationCliIo for Minimal {
    fn stdout(&self, _: &str) {}
    fn stderr(&self, _: &str) {}
}

#[test]
fn minimal_io_defaults_to_noninteractive() {
    assert!(!Minimal.stderr_is_terminal());
    assert!(Minimal.raw_writer().is_none());
}
