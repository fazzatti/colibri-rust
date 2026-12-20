use super::*;
use std::path::Path;
fn run() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let config = RunManifest {
        schema_version: 1,
        run_id: "run".into(),
        cwd: "/tmp/tests".into(),
        started_at: "Jan".into(),
        ended_at: Some("Feb".into()),
        exit_code: Some(0),
        html: None,
        runtime: None,
    };
    fs::write(
        root.path().join("manifest.json"),
        serde_json::to_vec(&config).unwrap(),
    )
    .unwrap();
    root
}
fn journal(dir: &Path, record: EvidenceRecord) {
    fs::create_dir(dir.join("fragments")).unwrap();
    let e = JournalEvent {
        sequence: 1,
        schema_version: 1,
        run_id: "run".into(),
        fragment_id: "worker".into(),
        record: Some(record),
        diagnostic: None,
    };
    fs::write(
        dir.join("fragments/worker.jsonl"),
        serde_json::to_vec(&e).unwrap(),
    )
    .unwrap();
}
const XML: &str = r#"<testsuites><testcase name="pass" classname="tests.rs"/></testsuites>"#;

#[test]
fn aggregates_node_manifest_and_writes_common_report() {
    let root = run();
    let dir = root.path();
    let mut config = RunManifest::new(dir, true);
    config.runtime = Some(RunnerKind::Node);
    config.run_id = "run".into();
    config.exit_code = Some(1);
    config.ended_at = Some("Feb".into());
    fs::write(
        dir.join("manifest.json"),
        serde_json::to_vec(&config).unwrap(),
    )
    .unwrap();
    journal(
        dir,
        EvidenceRecord {
            status: Status::Passed,
            ..row("leaf")
        },
    );
    fs::write(dir.join("runner.node.jsonl"),"{\"file\":\"tests.rs\",\"results\":[{\"path\":[\"leaf\"],\"status\":\"failed\"}]}\n{\"complete\":true}").unwrap();
    let report = aggregate(dir, None).unwrap();
    assert!(report.complete);
    assert_eq!(report.exit_code, Some(1));
    assert_eq!(summarize(&report).failed, 1);
    assert!(dir.join("report.html").exists());
    assert_eq!(
        serde_json::from_slice::<RecorderReport>(&fs::read(dir.join("report.json")).unwrap())
            .unwrap(),
        report
    );
}

#[test]
fn legacy_deno_and_ignored_non_journal_files() {
    let root = run();
    let dir = root.path();
    journal(
        dir,
        EvidenceRecord {
            status: Status::Passed,
            ..row("pass")
        },
    );
    fs::write(dir.join("runner.junit.xml"), XML).unwrap();
    fs::write(dir.join("fragments/other.txt"), "not journal").unwrap();
    fs::write(dir.join("fragments/other"), "").unwrap();
    fs::create_dir(dir.join("fragments/subdir.jsonl")).unwrap();
    let report = aggregate(dir, None).unwrap();
    assert!(report.complete);
    assert_eq!(summarize(&report).passed, 1);
    assert!(!dir.join("report.html").exists());
}

#[test]
fn missing_runner_is_incomplete() {
    let root = run();
    journal(
        root.path(),
        EvidenceRecord {
            status: Status::Passed,
            ..row("pass")
        },
    );
    let report = aggregate(root.path(), None).unwrap();
    assert!(!report.complete);
    assert!(report.diagnostics[0].contains("reconciliation"));
}

#[test]
fn native_report_with_only_cargo_results_is_complete() {
    let root = run();
    let dir = root.path();
    let mut config = RunManifest::new(dir, true);
    config.ended_at = Some("Feb".into());
    config.exit_code = Some(0);
    fs::write(
        dir.join("manifest.json"),
        serde_json::to_vec(&config).unwrap(),
    )
    .unwrap();
    fs::write(
        dir.join("runner.rust.jsonl"),
        "{\"results\":[{\"path\":[\"memoize::hit\"],\"status\":\"passed\"}]}\n{\"complete\":true}",
    )
    .unwrap();
    let report = aggregate(dir, None).unwrap();
    assert!(report.complete);
    assert_eq!(summarize(&report).passed, 1);
    assert!(dir.join("report.html").exists());
}

#[test]
fn missing_journal_is_explicit() {
    let root = run();
    fs::write(root.path().join("runner.junit.xml"), XML).unwrap();
    let report = aggregate(root.path(), None).unwrap();
    assert!(!report.complete);
    assert!(report.diagnostics[0].contains("No recorder fragments"));
}

#[test]
fn partial_observations_never_imply_completion() {
    let root = run();
    journal(root.path(), row("pass"));
    fs::write(root.path().join("runner.junit.xml"), XML).unwrap();
    let report = aggregate(root.path(), None).unwrap();
    assert!(!report.complete);
    assert_eq!(report.records[0].runner_status, Some(Status::Passed));
    assert!(report.diagnostics[0].contains("did not finish"));
}

#[test]
fn missing_manifest() {
    let root = tempfile::tempdir().unwrap();
    assert!(aggregate(root.path(), None).unwrap_err().is(TTO_REC_002));
}

#[test]
fn invalid_manifest_json() {
    let root = run();
    fs::write(root.path().join("manifest.json"), "{").unwrap();
    assert!(aggregate(root.path(), None).unwrap_err().is(TTO_REC_002));
}

#[test]
fn unsupported_manifest_schema() {
    let root = run();
    let mut config = RunManifest::new(root.path(), false);
    config.schema_version = 10;
    fs::write(
        root.path().join("manifest.json"),
        serde_json::to_vec(&config).unwrap(),
    )
    .unwrap();
    assert!(aggregate(root.path(), None).unwrap_err().is(TTO_REC_002));
}

#[test]
fn empty_manifest_id() {
    let root = run();
    let mut config = RunManifest::new(root.path(), false);
    config.run_id.clear();
    fs::write(
        root.path().join("manifest.json"),
        serde_json::to_vec(&config).unwrap(),
    )
    .unwrap();
    assert!(aggregate(root.path(), None).unwrap_err().is(TTO_REC_002));
}

#[test]
fn foreign_fragment_does_not_poison_report() {
    let root = run();
    journal(root.path(), row("pass"));
    fs::write(root.path().join("fragments/x.jsonl"), "false").unwrap();
    assert!(aggregate(root.path(), None).unwrap_err().is(TTO_REC_002));
    assert!(!root.path().join("report.json").exists());
}

#[test]
fn non_directory_journal() {
    let root = run();
    fs::write(root.path().join("fragments"), "a").unwrap();
    assert!(aggregate(root.path(), None).unwrap_err().is(TTO_REC_002));
}

#[test]
fn invalid_journal_bytes_cannot_be_read() {
    let root = run();
    journal(root.path(), row("pass"));
    fs::write(root.path().join("fragments/invalid.jsonl"), [255]).unwrap();
    assert!(aggregate(root.path(), None).unwrap_err().is(TTO_REC_002));
}

#[test]
fn does_not_overwrite_directory_named_like_report() {
    let root = run();
    fs::create_dir(root.path().join("report.json")).unwrap();
    assert!(aggregate(root.path(), None).unwrap_err().is(TTO_REC_002));
    assert!(root.path().join("report.json").is_dir());
}

#[test]
fn html_failure_still_leaves_json() {
    let root = run();
    fs::create_dir(root.path().join("report.html")).unwrap();
    assert!(
        aggregate(root.path(), Some(true))
            .unwrap_err()
            .is(TTO_REC_002)
    );
    assert!(root.path().join("report.json").is_file());
}

#[test]
fn hostile_script_content_is_only_json() {
    let name = "</script><script>globalThis.injected=true</script>&\u{2028}\u{2029}";
    let mut data = read_report();
    data.records[0].name = name.into();
    let html = render_report(&data);
    assert!(!html.contains("<script>globalThis"));
    assert!(html.contains("\\u003c/script\\u003e"));
    assert!(html.contains("default-src 'none'"));
    assert!(!html.contains("innerHTML"));
    let raw = html
        .split_once("id=\"evidence\">")
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0;
    let value: Value = serde_json::from_str(raw).unwrap();
    assert_eq!(value["report"]["records"][0]["name"], name);
    assert_eq!(value["profiles"][0]["instructions"]["count"], 2);
}

#[test]
fn executable_has_static_content_hash() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let html = render_report(&read_report());
    let code = html
        .split_once("<script>")
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0;
    let digest = STANDARD.encode(stellar_colibri::hash(code));
    assert!(html.contains(&format!("script-src 'sha256-{digest}'")));
}
