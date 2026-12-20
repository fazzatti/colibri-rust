use async_trait::async_trait;
use serde_json::{Value, json};
use std::{fs, path::Path, sync::Arc};
use stellar_colibri_verify::{codes::*, *};
use tempfile::tempdir;
fn evidence() -> ContractBuildVerificationEvidence {
    create_verification_evidence(ContractBuildVerificationMode::StrictSep58, "now")
}
fn event(code: &str) -> VerificationLogEvent {
    VerificationLogEvent {
        timestamp: "now".into(),
        stage: BuildVerificationStage::ResolveSourceArchive,
        level: Level::Info,
        code: code.into(),
        message: "Resolving source".into(),
        data: None,
    }
}
fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[tokio::test]
async fn collector_caps_at_maximum_and_returns_an_independent_snapshot() {
    let collector = BoundedVerificationLogCollector::new(2);
    collector.log(&event("a")).await.unwrap();
    let snapshot = collector.events();
    collector.log(&event("b")).await.unwrap();
    collector.log(&event("c")).await.unwrap();
    assert_eq!(snapshot, [event("a")]);
    assert_eq!(collector.events(), [event("a"), event("b")]);
}

#[tokio::test]
async fn collector_minimum_is_one() {
    let collector = BoundedVerificationLogCollector::new(0);
    collector.log(&event("first")).await.unwrap();
    collector.log(&event("second")).await.unwrap();
    assert_eq!(collector.events(), [event("first")]);
}

#[tokio::test]
async fn bounds_payload_before_forwarding() {
    let collector = Arc::new(BoundedVerificationLogCollector::default());
    let logging = VerificationLogging {
        logger: Some(collector.clone()),
        strict: true,
    };
    let mut item = event("sample");
    item.data = Some(json!({"body":"x".repeat(500)}));
    item.message = "ééééé".into();
    let limits = BuildVerificationLimits {
        max_log_bytes: 8,
        ..Default::default()
    };
    let retained = record_verification_log(RecordVerificationLogInput {
        logs: &[],
        event: item,
        limits: &limits,
        logging: &logging,
    })
    .await
    .unwrap();
    assert_eq!(retained, collector.events());
    assert_eq!(retained[0].message, "éé[event truncated by Colibri]");
    assert_eq!(retained[0].data, None);
}

#[tokio::test]
async fn overflow_keeps_a_single_stable_marker() {
    let mut logs = vec![event("first"), event("second")];
    let limits = BuildVerificationLimits {
        max_log_events: 2,
        ..Default::default()
    };
    let logger = VerificationLogging::default();
    logger
        .record(&mut logs, event("third"), &limits)
        .await
        .unwrap();
    logger
        .record(&mut logs, event("fourth"), &limits)
        .await
        .unwrap();
    assert_eq!(logs.len(), 2);
    assert_eq!(logs[0], event("first"));
    assert_eq!(logs[1].code, "BLDV_LOG_TRUNCATED");
    assert_eq!(logs[1].level, Level::Warning);
}

#[tokio::test]
async fn disabled_retention_still_streams_events() {
    let collector = Arc::new(BoundedVerificationLogCollector::default());
    let logger = VerificationLogging {
        logger: Some(collector.clone()),
        strict: false,
    };
    let mut logs = vec![];
    let limits = BuildVerificationLimits {
        max_log_events: 0,
        ..Default::default()
    };
    logger
        .record(&mut logs, event("one"), &limits)
        .await
        .unwrap();
    assert!(logs.is_empty());
    assert_eq!(collector.events(), [event("one")]);
}
struct Broken;
#[async_trait]
impl VerificationLogger for Broken {
    async fn log(&self, _: &VerificationLogEvent) -> Result<()> {
        Err(ColibriError::unexpected())
    }
}

#[tokio::test]
async fn best_effort_does_not_lose_evidence_on_logger_failure() {
    let logger = VerificationLogging {
        logger: Some(Arc::new(Broken)),
        strict: false,
    };
    let mut logs = vec![];
    logger
        .record(&mut logs, event("ignored"), &Default::default())
        .await
        .unwrap();
    assert_eq!(logs, [event("ignored")]);
}

#[tokio::test]
async fn strict_logger_failure_stops_before_retention() {
    let logger = VerificationLogging {
        logger: Some(Arc::new(Broken)),
        strict: true,
    };
    let mut logs = vec![];
    let err = logger
        .record(&mut logs, event("fail"), &Default::default())
        .await
        .unwrap_err();
    assert!(err.is(BLDV_074));
    assert!(logs.is_empty());
}

#[tokio::test]
async fn writes_pretty_stable_evidence() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("evidence.json");
    fs::write(&path, b"old").unwrap();
    write_verification_evidence(&path, &evidence())
        .await
        .unwrap();
    assert_eq!(read(&path), json!(evidence()));
    assert!(fs::read_to_string(&path).unwrap().ends_with('\n'));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[tokio::test]
async fn extracts_evidence_on_success() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("evidence.json");
    let result = ContractBuildVerificationResult::Verified {
        evidence: Box::new(evidence()),
    };
    write_verification_evidence(&path, &result).await.unwrap();
    assert_eq!(read(&path), json!(evidence()));
}

#[tokio::test]
async fn failure_report_retains_error_snapshot_and_logs() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("failure.json");
    let mut facts = evidence();
    facts.logs.push(event("inside"));
    let error = attach_build_verification_error_context(
        BLDV_088.failure(),
        None,
        Some(&facts),
        Some(&[event("latest")]),
    );
    let report = BuildVerificationFailureReport::from_error(&error);
    write_verification_evidence(&path, &report).await.unwrap();
    let data = read(&path);
    assert_eq!(data["status"], "failed");
    assert_eq!(data["error"]["code"], "BLDV_088");
    assert_eq!(data["logs"], json!([event("latest")]));
    assert_eq!(data["evidence"], json!(facts));
}

#[test]
fn failure_report_falls_back_to_logs_in_evidence() {
    let mut facts = evidence();
    facts.logs.push(event("from-evidence"));
    let error = BLDV_009.data(json!({"evidence":facts}));
    let report = BuildVerificationFailureReport::from_error(&error);
    assert_eq!(report.logs, facts.logs);
    assert_eq!(report.status, FailureStatus::Failed);
}

#[tokio::test]
async fn writes_json_lines_in_sequence() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("events.jsonl");
    write_verification_logs(&path, &[event("a"), event("b")], Default::default())
        .await
        .unwrap();
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        format!(
            "{}\n{}\n",
            serde_json::to_string(&event("a")).unwrap(),
            serde_json::to_string(&event("b")).unwrap()
        )
    );
}

#[tokio::test]
async fn renders_text_events_with_optional_data() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("events.txt");
    let mut info = event("b");
    info.data = Some(json!({"size":17}));
    write_verification_logs(&path, &[event("a"), info], VerificationLogFormat::Text)
        .await
        .unwrap();
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        "now INFO resolve-source-archive a Resolving source\nnow INFO resolve-source-archive b Resolving source {\"size\":17}\n"
    );
}

#[tokio::test]
async fn empty_log_file_is_zero_bytes() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("events.jsonl");
    write_verification_logs(&path, &[], Default::default())
        .await
        .unwrap();
    assert!(fs::read(path).unwrap().is_empty());
}

#[tokio::test]
async fn missing_evidence_directory() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("missing/result.json");
    assert!(
        write_verification_evidence(&path, &evidence())
            .await
            .unwrap_err()
            .is(BLDV_030)
    );
}

#[tokio::test]
async fn log_cannot_overwrite_directory_and_cleans_temporary_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("folder");
    fs::create_dir(&path).unwrap();
    assert!(
        write_verification_logs(&path, &[], Default::default())
            .await
            .unwrap_err()
            .is(BLDV_073)
    );
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[tokio::test]
async fn empty_destination_is_an_export_error() {
    assert!(
        write_verification_logs(Path::new(""), &[], Default::default())
            .await
            .unwrap_err()
            .is(BLDV_073)
    );
}
mod error;
