use super::*;
fn event() -> JournalEvent {
    JournalEvent {
        schema_version: 1,
        run_id: "run".into(),
        fragment_id: "worker".into(),
        sequence: 1,
        record: Some(row("leaf")),
        diagnostic: None,
    }
}
fn line(e: JournalEvent) -> String {
    format!("{}\n", serde_json::to_string(&e).unwrap())
}

#[test]
fn imports_jsonl_updates() -> Result<()> {
    let data = oracle();
    let report = merge_fragments(
        "recording",
        &[data["fragment"].as_str().unwrap().to_owned()],
    )?;
    assert_eq!(report, read_report());
    assert_eq!(report.records[0].runner_status, Some(Status::Failed));
    assert_eq!(report.records[0].status, Status::Passed);
    assert!(!report.complete);
    Ok(())
}

#[test]
fn fragment_merge_retains_partial_last_line() -> Result<()> {
    let data = line(event()) + "\n {\"record\":";
    let report = merge_fragments("run", &[data])?;
    assert_eq!(report.records.len(), 1);
    assert!(report.diagnostics[0].contains("Truncated"));
    Ok(())
}

#[test]
fn malformed_interior_line_is_fatal() {
    let data = "{\n".to_owned() + &line(event());
    assert!(merge_fragments("run", &[data]).unwrap_err().is(TTO_REC_002));
}

#[test]
fn rejects_mixed_run() {
    assert!(
        merge_fragments("other", &[line(event())])
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn rejects_unknown_schema() {
    let e = JournalEvent {
        schema_version: 2,
        ..event()
    };
    assert!(
        merge_fragments("run", &[line(e)])
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn rejects_empty_fragment_id() {
    let e = JournalEvent {
        fragment_id: String::new(),
        ..event()
    };
    assert!(
        merge_fragments("run", &[line(e)])
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn rejects_duplicate_sequence() {
    let a = line(event());
    assert!(
        merge_fragments("run", &[a.clone(), a])
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn rejects_gap_in_journal() {
    let e = JournalEvent {
        sequence: 2,
        ..event()
    };
    assert!(
        merge_fragments("run", &[line(e)])
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn merges_distinct_workers_and_deduplicates_messages() -> Result<()> {
    let a = JournalEvent {
        record: None,
        diagnostic: Some("limited".into()),
        ..event()
    };
    let b = JournalEvent {
        fragment_id: "other".into(),
        ..a.clone()
    };
    let report = merge_fragments("run", &[line(a), line(b)])?;
    assert!(report.records.is_empty());
    assert_eq!(report.diagnostics, ["limited"]);
    Ok(())
}

#[test]
fn profiles_match_expected_percentiles_and_zero_samples() {
    let report = read_report();
    let groups = profile_groups(&report);
    assert_eq!(groups.len(), 1);
    assert_eq!(
        groups,
        serde_json::from_value::<Vec<ProfileGroup>>(oracle()["profiles"].take()).unwrap()
    );
    assert_eq!(groups[0].write_bytes.unwrap().count, 1);
    assert_eq!(groups[0].instructions.unwrap().p95, 400.);
    assert_eq!(groups[0].duration_ms.unwrap().variance, 100.);
}

#[test]
fn excludes_unknown_measurements() {
    let mut report = read_report();
    let mut additional = report.records[1].clone();
    additional.duration_ms = None;
    let exec = additional.execution.as_mut().unwrap();
    exec.contract = Some("different".into());
    exec.simulations.clear();
    report.records.push(additional);
    let profiles = profile_groups(&report);
    assert_eq!(profiles.len(), 2);
    assert_eq!(profiles[1].duration_ms, None);
    assert_eq!(profiles[1].instructions, None);
}

#[test]
fn non_finite_readings_are_ignored() {
    let stats = statistics(&[f64::INFINITY, 3., 5., 1., f64::NAN, 4., 2.]).unwrap();
    assert_eq!(
        stats,
        serde_json::from_value::<Statistics>(oracle()["stats"].take()).unwrap()
    );
    assert_eq!(stats.p50, 3.);
}

#[test]
fn empty_statistics_are_absent() {
    assert_eq!(statistics(&[]), None);
}

#[test]
fn leaf_status_uses_runner_even_when_callback_succeeded() {
    let report = read_report();
    assert_eq!(
        serde_json::to_value(summarize(&report)).unwrap(),
        oracle()["summary"]
    );
}

#[test]
fn summary_separates_failures_skips_unknowns_and_executions() {
    let mut r = read_report();
    r.records[1].status = Status::Failed;
    r.records.push(EvidenceRecord {
        runner_status: Some(Status::Passed),
        ..row("pass")
    });
    r.records.push(EvidenceRecord {
        runner_status: Some(Status::Skipped),
        ..row("later")
    });
    r.records.push(row("lost"));
    r.records.push(EvidenceRecord {
        kind: RecordKind::Suite,
        ..row("suite")
    });
    assert_eq!(
        summarize(&r),
        Summary {
            tests: 4,
            passed: 1,
            failed: 1,
            skipped: 1,
            unknown: 1,
            executions: 2,
            execution_errors: 1
        }
    );
}

#[test]
fn complete_but_invalid_last_json_value_is_fatal() {
    assert!(
        merge_fragments("run", &["false".into()])
            .unwrap_err()
            .is(TTO_REC_002)
    );
}

#[test]
fn diagnostics_cannot_grow_without_bound() {
    let recorder = TestRecorder::default();
    for n in 0..110 {
        recorder.diagnostic(format!("sample {n}"));
    }
    assert_eq!(recorder.report().diagnostics.len(), 100);
}

#[test]
fn excessive_depth_is_invalid() {
    let mut opts = configured();
    opts.limits.depth = 129;
    assert!(opts.validate().unwrap_err().is(TTO_REC_001));
}
