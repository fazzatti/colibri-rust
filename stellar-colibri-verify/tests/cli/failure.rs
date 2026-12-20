use super::*;
const LOCAL: &[&str] = &["--wasm", "local.wasm"];
const OUTPUTS: &[&str] = &[
    "--wasm",
    "local.wasm",
    "--evidence",
    "out.json",
    "--logs",
    "out.jsonl",
];
fn partial() -> ColibriError {
    attach_build_verification_error_context(
        BLDV_017.data(json!({"path":"a"})),
        None,
        Some(&evidence()),
        Some(&[event(Stage::ResolveBuildImage)]),
    )
}

#[tokio::test]
async fn verifier_initialization_preserves_domain_errors() {
    let io = Io::standard();
    let deps = Backend {
        init: Fail::Error(BLDV_132),
        ..Default::default()
    };
    assert_eq!(
        run_build_verification_cli_with(&args(LOCAL), io.clone(), &deps).await,
        Exit::Failed
    );
    assert!(io.errors().starts_with("ERROR BLDV_132"));
}

#[tokio::test]
async fn verifier_initialization_catches_a_panicking_factory() {
    let io = Io::standard();
    let deps = Backend {
        init: Fail::Panic,
        ..Default::default()
    };
    assert_eq!(
        run_build_verification_cli_with(&args(LOCAL), io.clone(), &deps).await,
        Exit::Failed
    );
    assert!(io.errors().starts_with("ERROR BLDV_131"));
}

#[tokio::test]
async fn verification_error_is_typed_and_goes_to_stderr() {
    let io = Io::standard();
    let deps = Backend {
        outcome: Err(BLDV_025.error("Build failed").with_details("Out of time")),
        ..Default::default()
    };
    assert_eq!(
        run_build_verification_cli_with(&args(LOCAL), io.clone(), &deps).await,
        Exit::Failed
    );
    assert_eq!(io.errors(), "ERROR BLDV_025 Build failed: Out of time");
    assert!(io.output().is_empty());
}

#[tokio::test]
async fn foreign_error_uses_stable_cli_envelope() {
    let io = Io::standard();
    let deps = Backend {
        verify: Fail::Error(GEN_000),
        ..Default::default()
    };
    assert_eq!(
        run_build_verification_cli_with(&args(LOCAL), io.clone(), &deps).await,
        Exit::Failed
    );
    assert!(io.errors().starts_with("ERROR BLDV_130"));
}

#[tokio::test]
async fn an_unwind_clears_progress_before_reporting_failure() {
    let io = Io::interactive();
    let deps = Backend {
        verify: Fail::Panic,
        ..Default::default()
    };
    assert_eq!(
        run_build_verification_cli_with(&args(LOCAL), io.clone(), &deps).await,
        Exit::Failed
    );
    let lines = io.err.lock().unwrap();
    assert_eq!(lines[2], "\r\x1b[2K");
    assert!(lines[3].starts_with("ERROR BLDV_130"));
}

#[tokio::test]
async fn raw_object_cause_serializes_as_a_type_summary() {
    let io = Io::standard();
    let e = BLDV_082
        .failure()
        .with_meta(json!({"cause":{"secret":"private"}}));
    let deps = Backend {
        outcome: Err(e),
        ..Default::default()
    };
    let result = run_build_verification_cli_with(
        &args(&["--json", "--wasm", "local.wasm"]),
        io.clone(),
        &deps,
    )
    .await;
    assert_eq!(result, Exit::Failed);
    assert_eq!(io.error_json()["meta"]["cause"], json!({"type":"Object"}));
    assert!(!io.errors().contains("private"));
}

#[tokio::test]
async fn lossless_large_integer_data_survives_json_error_output() {
    let io = Io::standard();
    let deps = Backend {
        outcome: Err(BLDV_082.data(json!({"amount":u128::MAX.to_string()}))),
        ..Default::default()
    };
    let code = run_build_verification_cli_with(
        &args(&["--json", "--wasm", "local.wasm"]),
        io.clone(),
        &deps,
    )
    .await;
    assert_eq!(code, Exit::Failed);
    assert_eq!(
        io.error_json()["meta"]["data"]["amount"],
        u128::MAX.to_string()
    );
}

#[tokio::test]
async fn reporting_failure_causes_remain_structured() {
    let io = Io::standard();
    let deps = Backend {
        outcome: Err(partial()),
        evidence: Fail::Error(GEN_000),
        logs: Fail::Error(GEN_000),
        ..Default::default()
    };
    let mut a = args(OUTPUTS);
    a.push("--json".into());
    assert_eq!(
        run_build_verification_cli_with(&a, io.clone(), &deps).await,
        Exit::Failed
    );
    let e = io.error_json();
    assert_eq!(e["code"], "BLDV_017");
    assert_eq!(e["reportingErrors"][0]["code"], "BLDV_030");
    assert_eq!(e["reportingErrors"][1]["code"], "BLDV_073");
    assert_eq!(e["reportingErrors"][1]["meta"]["cause"]["code"], "GEN_000");
}

#[tokio::test]
async fn failed_run_writes_accumulated_evidence_once() {
    let deps = Backend {
        outcome: Err(partial()),
        ..Default::default()
    };
    let code = run_build_verification_cli_with(&args(OUTPUTS), Io::standard(), &deps).await;
    assert_eq!(code, Exit::Failed);
    let docs = deps.records.documents.lock().unwrap();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0]["evidence"], json!(evidence()));
    assert_eq!(docs[0]["error"]["meta"]["data"], json!({"path":"a"}));
    assert_eq!(
        deps.records.logs.lock().unwrap()[0].0,
        [event(Stage::ResolveBuildImage)]
    );
}

#[tokio::test]
async fn package_writers_emit_invalid_wasm_failure_and_logs() {
    let dir = tempdir().unwrap();
    let evidence = dir.path().join("report.json");
    let logs = dir.path().join("events.jsonl");
    let a = args(&[
        "--wasm",
        "invalid.wasm",
        "--evidence",
        evidence.to_str().unwrap(),
        "--logs",
        logs.to_str().unwrap(),
    ]);
    let code = run_build_verification_cli_with(&a, Io::standard(), &DefaultCliDependencies).await;
    assert_eq!(code, Exit::Failed);
    let report = read(&evidence);
    assert_eq!(report["status"], "failed");
    assert_eq!(report["error"]["code"], "BLDV_003");
    assert_eq!(report["evidence"]["target"]["wasmLength"], 2);
    assert_eq!(fs::read_to_string(logs).unwrap().lines().count(), 2);
}

#[tokio::test]
async fn secondary_failures_follow_the_primary_error() {
    let io = Io::standard();
    let deps = Backend {
        outcome: Err(partial()),
        evidence: Fail::Error(BLDV_030),
        logs: Fail::Error(BLDV_073),
        ..Default::default()
    };
    assert_eq!(
        run_build_verification_cli_with(&args(OUTPUTS), io.clone(), &deps).await,
        Exit::Failed
    );
    let lines = io.err.lock().unwrap();
    assert!(lines[0].starts_with("ERROR BLDV_017"));
    assert!(lines[1].starts_with("ERROR BLDV_030"));
    assert!(lines[2].starts_with("ERROR BLDV_073"));
}

#[tokio::test]
async fn failing_writer_can_unwind_without_masking_primary_error() {
    let io = Io::standard();
    let deps = Backend {
        outcome: Err(partial()),
        evidence: Fail::Panic,
        logs: Fail::Panic,
        ..Default::default()
    };
    assert_eq!(
        run_build_verification_cli_with(&args(OUTPUTS), io.clone(), &deps).await,
        Exit::Failed
    );
    let lines = io.err.lock().unwrap();
    assert_eq!(lines.len(), 3);
    assert!(lines[0].starts_with("ERROR BLDV_017"));
    assert!(lines[1].starts_with("ERROR BLDV_030"));
    assert!(lines[2].starts_with("ERROR BLDV_073"));
}

#[tokio::test]
async fn does_not_retry_failed_evidence_writer_but_saves_completed_logs() {
    let io = Io::standard();
    let deps = Backend {
        evidence: Fail::Error(BLDV_030),
        ..Default::default()
    };
    assert_eq!(
        run_build_verification_cli_with(&args(OUTPUTS), io.clone(), &deps).await,
        Exit::Failed
    );
    assert!(io.errors().starts_with("ERROR BLDV_030"));
    assert_eq!(deps.records.documents.lock().unwrap().len(), 1);
    assert_eq!(deps.records.logs.lock().unwrap()[0].0, evidence().logs);
}

#[tokio::test]
async fn does_not_rewrite_success_after_log_failure() {
    let io = Io::standard();
    let deps = Backend {
        logs: Fail::Error(BLDV_073),
        ..Default::default()
    };
    assert_eq!(
        run_build_verification_cli_with(&args(OUTPUTS), io.clone(), &deps).await,
        Exit::Failed
    );
    assert!(io.errors().starts_with("ERROR BLDV_073"));
    assert_eq!(deps.records.documents.lock().unwrap().len(), 1);
    assert_eq!(deps.records.logs.lock().unwrap().len(), 1);
    assert!(io.output().is_empty());
}

#[test]
fn prefers_context_over_fallback_without_copying_diagnostics_twice() {
    let mut fallback = evidence();
    fallback.logs.clear();
    let report = build_verification_failure_report(&partial(), Some(&fallback));
    assert_eq!(report.logs, [event(Stage::ResolveBuildImage)]);
    assert_eq!(report.evidence.as_ref(), Some(&evidence()));
    assert_eq!(report.error["meta"]["data"], json!({"path":"a"}));
}

#[test]
fn falls_back_to_completed_evidence_on_reporting_error() {
    let report = build_verification_failure_report(&BLDV_030.failure(), Some(&evidence()));
    assert_eq!(report.logs, evidence().logs);
    assert_eq!(report.evidence, Some(evidence()));
}

#[test]
fn malformed_evidence_does_not_suppress_explicit_logs() {
    let e = BLDV_012.data(json!({"evidence":{"other":1},"logs":[event(Stage::ResolveBuildImage)]}));
    let report = build_verification_failure_report(&e, None);
    assert!(report.evidence.is_none());
    assert_eq!(report.logs, [event(Stage::ResolveBuildImage)]);
}
