use super::*;
use std::path::Path;
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn simple() -> RecorderReport {
    let mut report = RecorderReport::empty("runner");
    report.records.push(row("leaf"));
    report
}
fn node(rows: Value) -> String {
    format!("{rows}\n{}\n", json!({"complete":true}))
}

#[test]
fn node_worker_paths_and_final_hook_errors() {
    let mut r = simple();
    r.records[0].status = Status::Passed;
    r.records.push(EvidenceRecord {
        file: "subdir/other.ts".into(),
        ..row("leaf")
    });
    let file = url::Url::from_file_path(root().join("tests.rs")).unwrap();
    let failed = json!({"file":file.as_str(),"results":[{"path":["leaf"],"status":"failed","detail":"teardown failed"}]});
    let passed = node(
        json!({"results":[{"file":"a/../subdir/other.ts","path":["leaf"],"status":"passed"}]}),
    );
    reconcile_node_results(&mut r, &format!("{failed}\n{passed}"), root()).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Failed));
    assert_eq!(r.records[0].status, Status::Passed);
    assert_eq!(
        r.records[0].data.as_ref().unwrap()["runnerFailure"],
        "teardown failed"
    );
    assert_eq!(r.records[1].runner_status, Some(Status::Passed));
    assert!(r.diagnostics.is_empty());
}

#[test]
fn ambiguous_registration_marks_both_unknown() {
    let mut r = simple();
    r.records.push(row("leaf"));
    let data = node(json!({"file":"tests.rs","results":[{"path":["leaf"],"status":"passed"}]}));
    reconcile_node_results(&mut r, &data, root()).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Unknown));
    assert_eq!(r.records[1].runner_status, Some(Status::Unknown));
    assert_eq!(r.diagnostics.len(), 1);
}

#[test]
fn duplicate_worker_outcomes_are_ambiguous() {
    let mut r = simple();
    let data = node(
        json!({"file":"tests.rs","results":[{"path":["leaf"],"status":"passed"},{"path":["leaf"],"status":"failed"}]}),
    );
    reconcile_node_results(&mut r, &data, root()).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Unknown));
    assert_eq!(r.diagnostics.len(), 2);
}

#[test]
fn node_does_not_assume_global_name_uniqueness() {
    let mut r = simple();
    let raw = node(json!({"file":"other.ts","results":[{"path":["leaf"],"status":"passed"}]}));
    reconcile_node_results(&mut r, &raw, root()).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Unknown));
}

#[test]
fn node_rejects_malformed_worker_status() {
    let mut r = simple();
    let raw = node(json!({"file":"tests.rs","results":[{"path":["leaf"],"status":"unknown"}]}));
    assert!(
        reconcile_node_results(&mut r, &raw, root())
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn node_rejects_missing_results() {
    assert!(
        reconcile_node_results(&mut simple(), "{}", root())
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn node_rejects_empty_test_path() {
    let raw = node(json!({"file":"tests.rs","results":[{"path":[],"status":"failed"}]}));
    assert!(
        reconcile_node_results(&mut simple(), &raw, root())
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn node_rejects_missing_file() {
    let raw = node(json!({"results":[{"path":["leaf"],"status":"failed"}]}));
    assert!(
        reconcile_node_results(&mut simple(), &raw, root())
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

// Windows can represent a remote file URL as a UNC path.
#[cfg(unix)]
#[test]
fn node_rejects_non_local_file_urls() {
    let raw =
        node(json!({"file":"file://remote/src.ts","results":[{"path":["a"],"status":"passed"}]}));
    assert!(
        reconcile_node_results(&mut simple(), &raw, root())
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn invalid_record_locations_prevent_attachment() {
    let mut r = simple();
    r.records[0].file = "file://[invalid/a".into();
    assert!(
        reconcile_node_results(&mut r, r#"{"complete":true}"#, root())
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn incomplete_results_keep_skipped_cases_and_file_failures() {
    let mut r = simple();
    let raw = r#"{"file":"tests.rs","results":[{"path":["leaf"],"status":"skipped"},{"path":["module load"],"status":"failed"}]}"#;
    reconcile_node_results(&mut r, raw, root()).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Skipped));
    assert!(r.diagnostics[0].contains("incomplete"));
    assert!(r.diagnostics[1].contains("module load"));
}

#[test]
fn duplicate_names_across_files_do_not_use_name_only() {
    let mut r = simple();
    r.records.push(EvidenceRecord {
        file: "other.ts".into(),
        ..row("leaf")
    });
    let xml = r#"<testsuites><testcase classname="different.ts" name="leaf"/></testsuites>"#;
    reconcile_junit(&mut r, xml, root()).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Unknown));
    assert_eq!(r.records[1].runner_status, Some(Status::Unknown));
}

#[test]
fn decodes_xml_entity_data() {
    let mut r = simple();
    r.records[0].path = Some(vec!["account & trustline".into(), "leaf".into()]);
    let xml = r#"<testsuites><testcase classname="tests.rs" name="account &amp; trustline &gt; leaf"><failure>bad &#x41; &#67; &lt;ok&gt;</failure></testcase></testsuites>"#;
    reconcile_junit(&mut r, xml, root()).unwrap();
    assert_eq!(
        r.records[0].data.as_ref().unwrap()["runnerFailure"],
        "bad A C <ok>"
    );
    assert_eq!(r.records[0].runner_status, Some(Status::Failed));
}

#[test]
fn rejects_entity_resolution() {
    let xml = r#"<!DOCTYPE testsuites [<!ENTITY secret SYSTEM "file:///absent">]><testsuites/>"#;
    assert!(
        reconcile_junit(&mut simple(), xml, root())
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn multiple_runner_names_require_exact_file() {
    let mut r = simple();
    let xml = r#"<testsuites><testcase classname="a" name="leaf"/><testcase classname="b" name="leaf"/></testsuites>"#;
    reconcile_junit(&mut r, xml, root()).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Unknown));
}

#[test]
fn deno_global_suite_is_matched_when_unique() {
    let mut r = simple();
    let xml = r#"<testsuites><testcase classname="tests.rs" name="global &gt; leaf"><skipped/></testcase></testsuites>"#;
    reconcile_junit(&mut r, xml, root()).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Skipped));
}

#[test]
fn explicit_global_registration_takes_precedence() {
    let mut r = simple();
    r.records.push(EvidenceRecord {
        path: Some(vec!["global".into(), "leaf".into()]),
        ..row("leaf")
    });
    let xml =
        r#"<testsuites><testcase classname="tests.rs" name="global &gt; leaf"/></testsuites>"#;
    reconcile_junit(&mut r, xml, root()).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Unknown));
    assert_eq!(r.records[1].runner_status, Some(Status::Passed));
}

#[test]
fn deno_matches_unique_runner_name_without_matching_filename() {
    let mut r = simple();
    r.records[0].kind = RecordKind::Suite;
    let xml = r#"<testsuites><testcase classname="generated" name="leaf"><error>teardown failed</error></testcase></testsuites>"#;
    reconcile_junit(&mut r, xml, root()).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Failed));
}

#[test]
fn absent_result_marks_unknown() {
    let mut r = simple();
    reconcile_junit(&mut r, "<testsuites/>", root()).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Unknown));
}

#[test]
fn missing_testcase_name() {
    let xml = r#"<testsuites><testcase classname="a"/></testsuites>"#;
    assert!(
        reconcile_junit(&mut simple(), xml, root())
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn missing_classname() {
    let xml = r#"<testsuites><testcase name="a"/></testsuites>"#;
    assert!(
        reconcile_junit(&mut simple(), xml, root())
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn bad_junit_root() {
    assert!(
        reconcile_junit(&mut simple(), "<testcase/>", root())
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn junit_bad_location() {
    let xml = r#"<testsuites><testcase name="a" classname="file://[invalid/b"/></testsuites>"#;
    assert!(
        reconcile_junit(&mut simple(), xml, root())
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn native_test_without_a_callback_appears_in_the_report() {
    let mut report = RecorderReport::empty("native");
    let raw = node(json!({"results":[{"path":["calls::read"],"status":"passed"}]}));
    reconcile_rust_results(&mut report, &raw).unwrap();
    assert_eq!(summarize(&report).passed, 1);
    assert_eq!(report.records[0].name, "calls::read");
    assert_eq!(report.records[0].status, Status::Unknown);
    assert_eq!(report.records[0].duration_ms, None);
    assert!(report.diagnostics.is_empty());
}

#[test]
fn native_test_still_ignored_after_the_run_is_skipped() {
    let mut report = RecorderReport::empty("native");
    let raw = node(json!({"results":[{"path":["public"],"status":"skipped"}]}));
    reconcile_rust_results(&mut report, &raw).unwrap();
    assert_eq!(summarize(&report).skipped, 1);
}

#[test]
fn integration_verdict_supersedes_the_unit_phase_skip() {
    let mut report = simple();
    let raw = node(json!({"results":[
        {"path":["module::leaf"],"status":"skipped"},
        {"path":["module::leaf"],"status":"passed"}
    ]}));
    reconcile_rust_results(&mut report, &raw).unwrap();
    assert_eq!(summarize(&report).passed, 1);
    assert_eq!(report.records.len(), 1);
    assert_eq!(report.records[0].name, "leaf");
    assert!(report.diagnostics.is_empty());
}

#[test]
fn conflicting_native_outcomes_do_not_override_a_callback() {
    let mut report = simple();
    let raw = node(json!({"results":[
        {"path":["leaf"],"status":"failed"},
        {"path":["leaf"],"status":"passed"}
    ]}));
    reconcile_rust_results(&mut report, &raw).unwrap();
    assert_eq!(report.records.len(), 1);
    assert_eq!(summarize(&report).unknown, 1);
    assert!(!report.diagnostics.is_empty());
}

#[test]
fn matches_full_rust_path_without_binding_hooks() {
    let mut r = simple();
    r.records[0].path = Some(vec!["module".into(), "leaf".into()]);
    r.records.push(EvidenceRecord {
        kind: RecordKind::Hook,
        ..row("leaf")
    });
    let raw = node(json!({"results":[{"path":["module::leaf"],"status":"passed"}]}));
    reconcile_rust_results(&mut r, &raw).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Passed));
    assert_eq!(r.records[1].runner_status, None);
    assert!(r.diagnostics.is_empty());
}

#[test]
fn recognizes_unique_rust_leaf() {
    let mut r = simple();
    let raw = node(json!({"results":[{"path":["module::leaf"],"status":"failed"}]}));
    reconcile_rust_results(&mut r, &raw).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Failed));
}

#[test]
fn missing_rust_runner_result_remains_unknown() {
    let mut r = simple();
    reconcile_rust_results(&mut r, r#"{"complete":true}"#).unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Unknown));
}

#[test]
fn relative_working_directory_normalized() {
    let mut r = simple();
    reconcile_junit(
        &mut r,
        r#"<testsuites><testcase classname="./tests.rs" name="leaf"/></testsuites>"#,
        Path::new("."),
    )
    .unwrap();
    assert_eq!(r.records[0].runner_status, Some(Status::Passed));
}
