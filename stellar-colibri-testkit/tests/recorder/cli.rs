use super::*;
use std::{path::Path, process::Command};
use stellar_colibri_testkit::recorder::cli;
const BIN: &str = env!("CARGO_BIN_EXE_colibri-recorder");
fn argv(args: &[&str]) -> Vec<String> {
    args.iter().map(|v| v.to_string()).collect()
}
fn result(dir: &Path) -> RecorderReport {
    serde_json::from_slice(&fs::read(dir.join("report.json")).unwrap()).unwrap()
}

#[test]
fn successful_memory_only_exit() {
    let args = argv(&["run", "--", BIN, "--help"]);
    assert_eq!(cli::main(&args).unwrap(), 0);
}

#[test]
fn failed_memory_only_exit_is_returned() {
    let args = argv(&["run", "--", BIN, "bad"]);
    assert_ne!(cli::main(&args).unwrap(), 0);
}

#[test]
fn rejects_invalid_json() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.json");
    fs::write(&file, "{").unwrap();
    let args = argv(&["run", "--config", file.to_str().unwrap(), "--", BIN]);
    assert!(cli::main(&args).unwrap_err().is(TTO_REC_001));
}

#[test]
fn rejects_bad_limits() {
    let err = TestRecorder::from_runner_config(Some(r#"{"limits":{"records":0}}"#))
        .err()
        .unwrap();
    assert!(err.is(TTO_REC_001));
}

#[test]
fn rejects_missing_config() {
    let missing = tempfile::tempdir().unwrap().path().join("absent.json");
    let args = argv(&["run", "--config", missing.to_str().unwrap(), "--", BIN]);
    assert!(cli::main(&args).unwrap_err().is(TTO_REC_001));
}

#[test]
fn unlaunchable_runner_retains_partial_json() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("run");
    let args = argv(&[
        "run",
        "--out",
        dir.to_str().unwrap(),
        "--",
        "/this/is/not/a/test/runner",
    ]);
    assert!(cli::main(&args).unwrap_err().is(TTO_REC_002));
    let data = result(&dir);
    assert!(!data.complete);
    assert_eq!(data.exit_code, None);
    assert!(!dir.join("report.html").exists());
}
#[cfg(unix)]
#[test]
fn terminated_runner_has_no_exit_code() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("run");
    let args = argv(&[
        "run",
        "--out",
        dir.to_str().unwrap(),
        "--",
        "/bin/sh",
        "-c",
        "kill -TERM $$",
    ]);
    assert_eq!(cli::main(&args).unwrap(), 1);
    let data = result(&dir);
    assert!(!data.complete);
    assert_eq!(data.exit_code, None);
}

#[test]
fn invalid_cli_status_and_help() {
    let output = Command::new(BIN).arg("invalid").output().unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("colibri-recorder")
    );
}

#[test]
fn usage_is_accessible() {
    assert_eq!(cli::main(&argv(&["--help"])).unwrap(), 0);
}

#[test]
fn bad_command_with_trailing_parameters() {
    assert!(
        cli::main(&argv(&["bad", "file"]))
            .unwrap_err()
            .is(TTO_REC_001)
    );
}

#[test]
fn run_requires_command() {
    assert!(
        cli::main(&argv(&["run", "--"]))
            .unwrap_err()
            .is(TTO_REC_001)
    );
}

#[test]
fn run_requires_separator() {
    assert!(
        cli::main(&argv(&["run", "cargo"]))
            .unwrap_err()
            .is(TTO_REC_001)
    );
}

#[test]
fn output_requires_value() {
    assert!(
        cli::main(&argv(&["run", "--out"]))
            .unwrap_err()
            .is(TTO_REC_001)
    );
}

#[test]
fn config_requires_value() {
    assert!(
        cli::main(&argv(&["run", "--config"]))
            .unwrap_err()
            .is(TTO_REC_001)
    );
}

#[test]
fn html_requires_directory() {
    assert!(
        cli::main(&argv(&["run", "--html", "--", BIN]))
            .unwrap_err()
            .is(TTO_REC_001)
    );
}

#[test]
fn aggregate_rejects_extra_flag() {
    assert!(
        cli::main(&argv(&["aggregate", "dir", "--unknown"]))
            .unwrap_err()
            .is(TTO_REC_001)
    );
}

#[test]
fn duplicate_config_option() {
    assert!(
        cli::main(&argv(&[
            "run", "--config", "first", "--config", "second", "--", BIN
        ]))
        .unwrap_err()
        .is(TTO_REC_001)
    );
}

#[test]
fn duplicate_output_option() {
    assert!(
        cli::main(&argv(&[
            "run", "--out", "first", "--out", "second", "--", BIN
        ]))
        .unwrap_err()
        .is(TTO_REC_001)
    );
}

#[test]
fn existing_directory_is_reserved() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("manifest.json");
    fs::write(&file, "untouched").unwrap();
    let args = argv(&["run", "--out", root.path().to_str().unwrap(), "--", BIN]);
    assert!(cli::main(&args).unwrap_err().is(TTO_REC_002));
    assert_eq!(fs::read_to_string(file).unwrap(), "untouched");
}

#[tokio::test]
async fn native_observation() {
    let o = TestRecorder::from_runner().unwrap().observer(file!());
    o.test("native_observation", async {
        o.log("input", &json!({"amount":"1.0","secret":"hide"}));
        Ok::<_, &str>(())
    })
    .await
    .unwrap();
    assert_eq!(
        o.report().records[1].data.as_ref().unwrap()["secret"],
        "[redacted]"
    );
}

#[test]
fn real_native_runner_forwards_arguments_and_loads_configuration() {
    let root = tempfile::tempdir().unwrap();
    let config = root.path().join("config.json");
    fs::write(&config, r#"{"profiling":{"timings":true}}"#).unwrap();
    let dir = root.path().join("run");
    let output = Command::new(BIN)
        .arg("run")
        .arg("--out")
        .arg(&dir)
        .arg("--config")
        .arg(&config)
        .args(["--html", "--"])
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", "cli::native_observation"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("cli::native_observation ... ok")
    );
    let r = result(&dir);
    assert!(r.complete, "{:?}", r.diagnostics);
    assert_eq!(r.records.len(), 2);
    assert_eq!(r.records[0].runner_status, Some(Status::Passed));
    assert!(r.records[0].duration_ms.is_some());
    assert!(dir.join("report.html").is_file());
    assert!(config.is_file());
    assert!(!dir.join("reporter.mjs").exists());
}

#[test]
fn rebuilds_html_from_native_report() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("run");
    let s = dir.to_str().unwrap();
    let exe = std::env::current_exe().unwrap();
    let args = argv(&[
        "run",
        "--out",
        s,
        "--",
        exe.to_str().unwrap(),
        "--exact",
        "cli::native_observation",
    ]);
    // Capture the nested libtest output so the outer runner only reports its own cases.
    let nested = Command::new(BIN).args(&args).output().unwrap();
    assert!(
        nested.status.success(),
        "{}",
        String::from_utf8_lossy(&nested.stderr)
    );
    assert!(!dir.join("report.html").exists());
    assert_eq!(cli::main(&argv(&["aggregate", s])).unwrap(), 0);
    assert_eq!(cli::main(&argv(&["aggregate", s, "--html"])).unwrap(), 0);
    assert!(dir.join("report.html").exists());
    assert!(result(&dir).complete);
}
#[cfg(unix)]
#[test]
fn forwarded_log_retains_progress_but_journal_stores_only_verdicts() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("run");
    let script = r#"printf 'private progress\ntest x ... unsupported\ntest ignored ... ignored, external\ntest negative - should panic ... ok\ntest broken ... FAILED\ntest helper\n'; exit 21"#;
    let output = Command::new(BIN)
        .arg("run")
        .arg("--out")
        .arg(&dir)
        .args(["--", "/bin/sh", "-c", script])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(21));
    assert!(String::from_utf8_lossy(&output.stdout).contains("private progress"));
    let data = fs::read_to_string(dir.join("runner.rust.jsonl")).unwrap();
    assert!(!data.contains("private progress"));
    assert!(!data.contains("unsupported"));
    assert!(!data.contains("should panic"));
    assert!(data.contains("skipped"));
    assert!(data.contains("negative"));
    assert!(data.contains("failed"));
    assert!(
        result(&dir)
            .diagnostics
            .iter()
            .any(|msg| msg.contains("broken"))
    );
}
#[cfg(unix)]
#[test]
fn child_cannot_force_a_report_to_overwrite_a_directory() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("run");
    let args = argv(&[
        "run",
        "--out",
        dir.to_str().unwrap(),
        "--",
        "/bin/sh",
        "-c",
        r#"mkdir "$COLIBRI_RECORDER_DIR/report.json""#,
    ]);
    assert!(cli::main(&args).unwrap_err().is(TTO_REC_002));
}
#[cfg(unix)]
#[test]
fn runner_write_destination_error_is_observable() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("run");
    let args = argv(&[
        "run",
        "--out",
        dir.to_str().unwrap(),
        "--",
        "/bin/sh",
        "-c",
        r#"mkdir "$COLIBRI_RECORDER_DIR/runner.rust.jsonl""#,
    ]);
    assert!(cli::main(&args).unwrap_err().is(TTO_REC_002));
}
#[cfg(unix)]
#[test]
fn final_manifest_write_error_is_observable() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("run");
    let args = argv(&[
        "run",
        "--out",
        dir.to_str().unwrap(),
        "--",
        "/bin/sh",
        "-c",
        r#"cd "$COLIBRI_RECORDER_DIR" && mv manifest.json original.json && mkdir manifest.json"#,
    ]);
    assert!(cli::main(&args).unwrap_err().is(TTO_REC_002));
}

#[test]
fn empty_argument_list_is_invalid() {
    assert!(cli::main(&argv(&["run"])).unwrap_err().is(TTO_REC_001));
}

#[test]
fn failed_stream_read_returns_io_error() {
    let root = tempfile::tempdir().unwrap();
    // A write-only file fails on read on both Windows and Unix.
    let input = fs::File::create(root.path().join("write-only")).unwrap();
    let mut reader = std::io::BufReader::new(input);
    assert!(cli::forward_results(&mut reader, &mut std::io::sink(), &mut Vec::new()).is_err());
}

#[test]
fn failed_stream_write_returns_io_error() {
    let mut sink = &mut [0u8; 2][..];
    let mut text = &b"test case ... ok\n"[..];
    assert_eq!(
        cli::forward_results(&mut text, &mut sink, &mut Vec::new())
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::WriteZero
    );
}

#[test]
fn prints_summary_and_discards_temporary_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(BIN)
        .current_dir(dir.path())
        .args(["run", "--summary", "--", BIN, "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let err = String::from_utf8(output.stderr).unwrap();
    assert!(err.contains("Colibri recorded 0 tests"));
    assert!(!err.contains("Evidence saved"));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn requests_both_a_summary_and_a_retained_run() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("run");
    let output = Command::new(BIN)
        .args([
            "run",
            "--summary",
            "--out",
            dir.to_str().unwrap(),
            "--",
            BIN,
            "--help",
        ])
        .output()
        .unwrap();
    let err = String::from_utf8(output.stderr).unwrap();
    assert!(err.contains("Colibri recorded 0 tests"));
    assert!(err.contains("Evidence saved"));
    assert!(dir.join("report.json").is_file());
}
#[cfg(unix)]
#[test]
fn reports_failure_to_reserve_a_temporary_summary_directory() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("file");
    fs::write(&file, b"x").unwrap();
    let result = Command::new(BIN)
        .env("TMPDIR", file)
        .args(["run", "--summary", "--", BIN, "--help"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("TTO_REC_002"));
}
