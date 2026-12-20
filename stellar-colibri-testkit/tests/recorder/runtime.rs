use super::*;
use std::{
    future::{pending, ready},
    panic::AssertUnwindSafe,
};

fn test_recorder() -> TestObserver {
    TestRecorder::default().record_tests(file!())
}

#[test]
fn from_environment_accepts_unset_or_real_cli_run() {
    let r = TestRecorder::from_env(Default::default()).unwrap();
    assert!(!r.report().run_id.is_empty());
    assert!(r.report().records.is_empty());
}

#[test]
fn memory_only_records_are_available_without_any_path() {
    let r = TestRecorder::configured(Default::default(), None, None).unwrap();
    r.observer("one").log("a", &json!(true));
    r.flush().unwrap();
    let mut copy = r.report();
    copy.records.clear();
    assert_eq!(r.report().records.len(), 1);
}

#[test]
fn missing_directory_is_rejected() {
    assert!(
        TestRecorder::configured(Default::default(), Some("x".into()), None)
            .err()
            .unwrap()
            .is(TTO_REC_001)
    );
}

#[test]
fn missing_run_name_is_rejected() {
    assert!(
        TestRecorder::configured(Default::default(), None, Some("here".into()))
            .err()
            .unwrap()
            .is(TTO_REC_001)
    );
}

#[test]
fn empty_path_is_rejected() {
    assert!(
        TestRecorder::with_journal(Default::default(), "run", "")
            .err()
            .unwrap()
            .is(TTO_REC_001)
    );
}

#[test]
fn blank_run_id_is_rejected() {
    assert!(
        TestRecorder::with_journal(Default::default(), " ", "dir")
            .err()
            .unwrap()
            .is(TTO_REC_001)
    );
}

#[test]
fn invalid_limits_fail_at_construction() {
    let mut opts = configured();
    opts.limits.records = 0;
    assert!(TestRecorder::new(opts).err().unwrap().is(TTO_REC_001));
}

#[tokio::test]
async fn disabled_timing_still_records_both_ends() {
    let o = test_recorder();
    o.test("transfer", async { Ok::<_, String>(()) })
        .await
        .unwrap();
    let row = &o.report().records[0];
    assert!(row.duration_ms.is_none());
    assert!(row.ended_at.is_some());
}

#[tokio::test]
async fn updates_journal_across_observers_in_one_fragment() {
    let root = tempfile::tempdir().unwrap();
    let rec =
        TestRecorder::configured(configured(), Some("x".into()), Some(root.path().into())).unwrap();
    let a = rec.record_tests("a.rs");
    let b = rec.record_tests("b.rs");
    a.test("pass", async { Ok::<_, String>(true) })
        .await
        .unwrap();
    b.skip("later");
    b.flush().unwrap();
    let path = root
        .path()
        .join(format!("fragments/{}.jsonl", rec.fragment_id()));
    let data = fs::read_to_string(path).unwrap();
    assert_eq!(data.lines().count(), 3);
    let report = merge_fragments("x", &[data]).unwrap();
    assert_eq!(report.records[0].file, "a.rs");
    assert!(report.records[0].duration_ms.is_some());
    assert_eq!(report.records[1].file, "b.rs");
    assert_eq!(report.records[1].status, Status::Skipped);
}

#[tokio::test]
async fn write_errors_keep_result_and_retry_in_order() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("notdir");
    let rec = TestRecorder::with_journal(configured(), "run", &dir).unwrap();
    let o = rec.observer("one");
    fs::write(&dir, "").unwrap();
    let result = o.capture("application", ready(Ok::<_, &str>(5))).await;
    assert_eq!(result, Ok(5));
    assert!(o.flush().unwrap_err().is(TTO_REC_002));
    assert_eq!(o.report().diagnostics.len(), 1);
    fs::remove_file(&dir).unwrap();
    o.flush().unwrap();
    let raw =
        fs::read_to_string(dir.join(format!("fragments/{}.jsonl", rec.fragment_id()))).unwrap();
    let report = merge_fragments("run", &[raw]).unwrap();
    assert_eq!(report.diagnostics, o.report().diagnostics);
    assert_eq!(report.records[0].status, Status::Passed);
}

#[test]
fn append_failure_leaves_pending_batch() {
    let root = tempfile::tempdir().unwrap();
    let rec = TestRecorder::with_journal(configured(), "run", root.path()).unwrap();
    let path = root
        .path()
        .join(format!("fragments/{}.jsonl", rec.fragment_id()));
    fs::create_dir_all(&path).unwrap();
    rec.diagnostic("test");
    assert!(rec.flush().unwrap_err().is(TTO_REC_002));
    fs::remove_dir(&path).unwrap();
    rec.flush().unwrap();
    assert_eq!(fs::read_to_string(path).unwrap().lines().count(), 2);
}

#[tokio::test]
async fn disabled_observer_preserves_return() {
    assert_eq!(
        capture_if(None, "ignored", ready(Ok::<_, &str>(false))).await,
        Ok(false)
    );
}

#[tokio::test]
async fn disabled_observer_preserves_error() {
    assert_eq!(
        capture_if(None, "ignored", ready(Err::<i32, _>(""))).await,
        Err("")
    );
}

#[tokio::test]
async fn active_observer_delegates() {
    let o = test_recorder();
    assert_eq!(
        capture_if(Some(&o), "sample", ready(Ok::<_, &str>(1))).await,
        Ok(1)
    );
    assert_eq!(o.report().records[0].name, "sample");
}

#[tokio::test]
async fn test_and_nested_calls_keep_their_own_ids() {
    let o = test_recorder();
    let result = o
        .test("leaf", async {
            o.capture("outer", async {
                o.capture_sync("inner", || {
                    o.log("amount", &json!(5));
                    Ok::<_, &str>(12)
                })
            })
            .await
        })
        .await
        .unwrap();
    assert_eq!(result, 12);
    let rows = o.report().records;
    assert_eq!(rows[2].call_id.as_ref(), Some(&rows[1].id));
    assert_eq!(rows[3].call_id.as_ref(), Some(&rows[2].id));
    assert_eq!(rows[3].test_id.as_ref(), Some(&rows[0].id));
}

#[tokio::test]
async fn hook_has_independent_failure_status() {
    let suite = test_recorder().suite("network");
    let result = suite
        .hook("cleanup", async { Err::<(), _>("unavailable") })
        .await;
    assert_eq!(result, Err("unavailable"));
    let rows = suite.report().records;
    assert_eq!(rows[1].kind, RecordKind::Hook);
    assert_eq!(rows[1].status, Status::Failed);
    assert_eq!(rows[1].parent_id.as_ref(), Some(&rows[0].id));
}

#[tokio::test]
async fn preserves_arc_error_identity() {
    let o = test_recorder();
    let expected = Arc::new(String::new());
    let err = o
        .capture("update", ready(Err::<(), _>(expected.clone())))
        .await
        .unwrap_err();
    assert!(Arc::ptr_eq(&expected, &err));
    assert_eq!(o.report().records[0].error.as_ref().unwrap()["message"], "");
}

#[test]
fn panic_unwinds_and_marks_failed() {
    let o = test_recorder();
    assert!(
        std::panic::catch_unwind(AssertUnwindSafe(|| {
            o.capture_sync("boom", || -> Result<()> { panic!("caller") })
        }))
        .is_err()
    );
    assert_eq!(o.report().records[0].status, Status::Failed);
}

#[test]
fn nested_suites_preserve_ancestry_for_skipped_cases() {
    let o = test_recorder().suite("a").suite("b");
    o.skip("ignored");
    let rows = o.report().records;
    assert_eq!(rows[1].status, Status::Registered);
    assert_eq!(rows[2].path.as_ref().unwrap(), &["a", "b", "ignored"]);
    assert_eq!(rows[2].parent_id.as_ref(), Some(&rows[1].id));
}

#[test]
fn observes_setup_without_saving_signers() {
    let o = test_recorder();
    let signer = o
        .construct(&ObservationOptions::default(), || {
            o.log("setup", &json!(true));
            Ok::<_, &str>(stellar_colibri::LocalSigner::generate_random())
        })
        .unwrap();
    let rows = o.report().records;
    assert_eq!(rows[0].kind, RecordKind::Create);
    assert!(rows[0].data.is_none());
    assert_eq!(rows[1].call_id.as_ref(), Some(&rows[0].id));
    assert!(signer.public_key().to_string().starts_with('G'));
}

#[test]
fn preserves_construction_failure() {
    let o = test_recorder();
    let err = o
        .construct(&ObservationOptions::named("invalid"), || {
            Err::<(), _>(plugin_failure())
        })
        .unwrap_err();
    assert!(err.is(GEN_000));
    assert_eq!(o.report().records[0].status, Status::Failed);
}

#[tokio::test]
async fn waits_for_deferred_error() {
    let o = test_recorder();
    let future = async {
        tokio::task::yield_now().await;
        Err::<(), _>("later")
    };
    assert_eq!(o.capture("delayed", future).await, Err("later"));
    assert_eq!(o.report().records[0].status, Status::Failed);
}

#[tokio::test]
async fn waits_for_deferred_value() {
    let o = test_recorder();
    let options = ObservationOptions {
        metadata: Some(json!({"amount":"2"})),
        ..Default::default()
    };
    let value = o
        .capture_with(&options, async {
            tokio::task::yield_now().await;
            Ok::<_, &str>("done")
        })
        .await;
    assert_eq!(value, Ok("done"));
    assert_eq!(
        o.report().records[0].data,
        Some(json!({"metadata":{"amount":"2"},"result":"done"}))
    );
}

#[tokio::test]
async fn simultaneous_tests_do_not_share_current_case() {
    let o = test_recorder();
    let (a, b) = tokio::join!(
        o.test("a", async {
            tokio::task::yield_now().await;
            o.log("1", &json!(null));
            Ok::<_, &str>(1)
        }),
        o.test("b", async {
            o.log("2", &json!(null));
            Ok::<_, &str>(2)
        })
    );
    assert_eq!(a, Ok(1));
    assert_eq!(b, Ok(2));
    let rows = o.report().records;
    assert_eq!(rows[2].name, "2");
    assert_eq!(rows[2].test_id.as_ref(), Some(&rows[1].id));
    assert_eq!(rows[3].test_id.as_ref(), Some(&rows[0].id));
}

#[tokio::test]
async fn nested_recorder_isolated_by_fragment() {
    let a = test_recorder();
    let b = test_recorder();
    a.test("one", async {
        b.log("two", &json!(0));
        Ok::<_, &str>(())
    })
    .await
    .unwrap();
    assert!(b.report().records[0].test_id.is_none());
}

#[test]
fn failed_sanitizer_does_not_replace_success() {
    let opts = RecorderOptions {
        sanitize: Some(Arc::new(|_| Err(plugin_failure()))),
        ..configured()
    };
    let o = TestRecorder::new(opts).unwrap().observer("a");
    let result = o.capture_sync("ok", || Ok::<_, &str>("message"));
    assert_eq!(result, Ok("message"));
    assert!(o.report().records[0].data.is_none());
    assert_eq!(o.report().diagnostics.len(), 1);
}

#[tokio::test]
async fn limit_preserves_updates_to_admitted_records() {
    let mut opts = configured();
    opts.limits.records = 1;
    let o = TestRecorder::new(opts).unwrap().observer("a");
    o.test("case", async {
        o.log("omitted", &json!({}));
        Ok::<_, &str>(())
    })
    .await
    .unwrap();
    assert_eq!(o.report().records.len(), 1);
    assert_eq!(o.report().records[0].status, Status::Passed);
    assert_eq!(o.report().diagnostics.len(), 1);
}

#[tokio::test]
async fn cancellation_is_unknown() {
    let o = test_recorder();
    {
        let mut f = std::pin::pin!(o.capture("sleep", pending::<Result<()>>()));
        assert!(futures::poll!(f.as_mut()).is_pending());
    }
    assert_eq!(o.report().records[0].status, Status::Unknown);
}

#[tokio::test]
async fn summary_omits_error_content() {
    let o = TestRecorder::new(RecorderOptions {
        capture: CaptureLevel::Summary,
        ..configured()
    })
    .unwrap()
    .observer("a");
    assert_eq!(
        o.capture("failed", ready(Err::<(), _>("detail"))).await,
        Err("detail")
    );
    assert!(o.report().records[0].error.is_none());
}

#[test]
fn summary_omits_result() {
    let o = TestRecorder::new(RecorderOptions {
        capture: CaptureLevel::Summary,
        ..configured()
    })
    .unwrap()
    .observer("a");
    o.capture_sync("ok", || Ok::<_, &str>(1)).unwrap();
    assert!(o.report().records[0].data.is_none());
}

#[test]
fn broken_serializer_does_not_replace_returned_map() {
    let o = test_recorder();
    let map = std::collections::HashMap::from([((2, 3), 4)]);
    assert_eq!(
        o.capture_sync("map", || Ok::<_, &str>(map.clone()))
            .unwrap(),
        map
    );
    assert_eq!(o.report().diagnostics.len(), 1);
}
struct BadFormat;
impl std::fmt::Display for BadFormat {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        panic!("formatting")
    }
}

#[test]
fn broken_error_display_preserves_failure() {
    let o = test_recorder();
    assert!(o.capture_sync("error", || Err::<(), _>(BadFormat)).is_err());
    assert_eq!(o.report().diagnostics, ["Error formatting failed"]);
}

#[test]
fn synchronous_error_keeps_exact_message() {
    let o = test_recorder();
    let result = o.capture_sync("bad amount", || Err::<i32, _>("negative"));
    assert_eq!(result, Err("negative"));
    let rows = o.report().records;
    assert_eq!(rows[0].error.as_ref().unwrap()["message"], "negative");
}

#[tokio::test]
async fn opaque_receipt_stays_out_of_the_report() {
    struct Receipt(String);
    let recorder = TestRecorder::new(RecorderOptions {
        capture: CaptureLevel::Trace,
        ..Default::default()
    })
    .unwrap();
    let observer = recorder.observer("transfer.rs");
    let receipt = observer
        .capture_opaque("transfer", async {
            Ok::<_, String>(Receipt("sensitive receipt".into()))
        })
        .await
        .unwrap();
    assert_eq!(receipt.0, "sensitive receipt");
    let report = recorder.report();
    assert_eq!(report.records[0].kind, RecordKind::Call);
    assert_eq!(report.records[0].status, Status::Passed);
    assert!(
        !serde_json::to_string(&report)
            .unwrap()
            .contains("sensitive receipt")
    );
}

#[tokio::test]
async fn opaque_errors_keep_the_original_typed_result() {
    let recorder = TestRecorder::new(Default::default()).unwrap();
    let observer = recorder.observer("transfer.rs");
    let result = observer
        .capture_opaque("transfer", async { Err::<(), _>("rejected") })
        .await;
    assert_eq!(result, Err("rejected"));
    assert_eq!(recorder.report().records[0].status, Status::Failed);
}
