use super::*;

#[tokio::test]
async fn unavailable_daemon() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        fail: Some("version"),
        ..Default::default()
    });
    let error = engine.runner().run(&plan(root.path())).await.unwrap_err();
    assert!(error.is(BLDV_021));
    assert_eq!(engine.calls(), ["version"]);
}

#[tokio::test]
async fn image_pull_failure() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        fail: Some("pull"),
        ..Default::default()
    });
    let error = engine.runner().run(&plan(root.path())).await.unwrap_err();
    assert!(error.is(BLDV_022));
    assert_eq!(engine.calls(), ["version", "pull"]);
}

#[tokio::test]
async fn missing_pull_stream_keeps_adapter_error() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        fail: Some("stream"),
        ..Default::default()
    });
    let error = engine.runner().run(&plan(root.path())).await.unwrap_err();
    assert!(error.is(BLDV_032));
}

#[tokio::test]
async fn pull_progress_error_keeps_adapter_error() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        fail: Some("progress"),
        ..Default::default()
    });
    let error = engine.runner().run(&plan(root.path())).await.unwrap_err();
    assert!(error.is(BLDV_033));
}

#[tokio::test]
async fn inspection_failure() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        fail: Some("image"),
        ..Default::default()
    });
    let error = engine.runner().run(&plan(root.path())).await.unwrap_err();
    assert!(error.is(BLDV_034));
}

#[tokio::test]
async fn malformed_image_inspection() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        raw: Some("!".into()),
        ..Default::default()
    });
    let error = engine.runner().run(&plan(root.path())).await.unwrap_err();
    assert!(error.is(BLDV_034));
}

#[tokio::test]
async fn runtime_without_stellar_entrypoint() {
    let root = tempdir().unwrap();
    let mut info = inspection();
    info["Config"]["Entrypoint"] = json!(["different"]);
    let engine = Arc::new(Engine {
        raw: Some(info.to_string()),
        ..Default::default()
    });
    assert!(
        engine
            .runner()
            .run(&plan(root.path()))
            .await
            .unwrap_err()
            .is(BLDV_023)
    );
}

#[tokio::test]
async fn runtime_with_wrong_working_directory() {
    let root = tempdir().unwrap();
    let mut info = inspection();
    info["Config"]["WorkingDir"] = json!("/usr/src");
    let engine = Arc::new(Engine {
        raw: Some(info.to_string()),
        ..Default::default()
    });
    assert!(
        engine
            .runner()
            .run(&plan(root.path()))
            .await
            .unwrap_err()
            .is(BLDV_023)
    );
}

#[tokio::test]
async fn does_not_create_container_when_image_digest_changed() {
    let root = tempdir().unwrap();
    let mut info = inspection();
    info["RepoDigests"] = json!(["docker.io/other@sha256:abc"]);
    let engine = Arc::new(Engine {
        raw: Some(info.to_string()),
        ..Default::default()
    });
    assert!(
        engine
            .runner()
            .run(&plan(root.path()))
            .await
            .unwrap_err()
            .is(BLDV_072)
    );
    assert!(!engine.calls().contains(&"create".into()));
}

#[tokio::test]
async fn creation_failure_does_not_remove_unknown_container() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        fail: Some("create"),
        ..Default::default()
    });
    assert!(
        engine
            .runner()
            .run(&plan(root.path()))
            .await
            .unwrap_err()
            .is(BLDV_036)
    );
    assert!(!engine.calls().contains(&"rm".into()));
}

#[tokio::test]
async fn panicking_creation_adapter_maps_to_creation_failure() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        fail: Some("panic"),
        ..Default::default()
    });
    assert!(
        engine
            .runner()
            .run(&plan(root.path()))
            .await
            .unwrap_err()
            .is(BLDV_036)
    );
    assert!(!engine.calls().contains(&"rm".into()));
}

#[tokio::test]
async fn short_container_id_is_not_a_cleanup_handle() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        reply: Some("abcd".into()),
        ..Default::default()
    });
    assert!(
        engine
            .runner()
            .run(&plan(root.path()))
            .await
            .unwrap_err()
            .is(BLDV_036)
    );
    assert!(!engine.calls().contains(&"rm".into()));
}

#[tokio::test]
async fn malformed_container_id_is_not_a_cleanup_handle() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        reply: Some("z".repeat(64)),
        ..Default::default()
    });
    assert!(
        engine
            .runner()
            .run(&plan(root.path()))
            .await
            .unwrap_err()
            .is(BLDV_036)
    );
    assert!(!engine.calls().contains(&"rm".into()));
}

#[tokio::test]
async fn start_failure_still_removes_container() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        start: Some(ColibriError::unexpected()),
        ..Default::default()
    });
    assert!(
        engine
            .runner()
            .run(&plan(root.path()))
            .await
            .unwrap_err()
            .is(BLDV_037)
    );
    assert_eq!(engine.calls().last().unwrap(), "rm");
}

#[tokio::test]
async fn attach_failure_preserves_specific_code() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        start: Some(BLDV_040.failure()),
        ..Default::default()
    });
    assert!(
        engine
            .runner()
            .run(&plan(root.path()))
            .await
            .unwrap_err()
            .is(BLDV_040)
    );
    assert_eq!(engine.calls().last().unwrap(), "rm");
}

#[tokio::test]
async fn collection_failure_preserves_specific_code() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        wait: Some(BLDV_026.failure()),
        ..Default::default()
    });
    assert!(
        engine
            .runner()
            .run(&plan(root.path()))
            .await
            .unwrap_err()
            .is(BLDV_026)
    );
    assert_eq!(engine.calls().last().unwrap(), "rm");
}

#[tokio::test]
async fn wait_failure_removes_container() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        wait: Some(ColibriError::unexpected()),
        ..Default::default()
    });
    assert!(
        engine
            .runner()
            .run(&plan(root.path()))
            .await
            .unwrap_err()
            .is(BLDV_038)
    );
    assert_eq!(engine.calls().last().unwrap(), "rm");
}

#[tokio::test]
async fn reports_nonzero_exit_with_logs() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        exit: 21,
        ..Default::default()
    });
    let error = engine.runner().run(&plan(root.path())).await.unwrap_err();
    assert!(error.is(BLDV_025));
    let data = error.data().unwrap();
    assert_eq!(data["exitCode"], 21);
    assert_eq!(data["stdout"], "compiler output");
    assert_eq!(data["stderr"], "diagnostic");
    assert_eq!(engine.calls().last().unwrap(), "rm");
}
#[tokio::test(start_paused = true)]
async fn timeout_kills_then_drains_and_removes() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        delay_ms: 100,
        ..Default::default()
    });
    let mut input = plan(root.path());
    input.limits.timeout_ms = 1;
    let err = engine.runner().run(&input).await.unwrap_err();
    assert!(err.is(BLDV_024));
    assert_eq!(err.data().unwrap()["timeoutMs"], 1);
    assert_eq!(err.data().unwrap()["stderr"], "diagnostic");
    assert_eq!(
        engine.calls(),
        ["version", "pull", "image", "create", "kill", "rm"]
    );
}
#[tokio::test(start_paused = true)]
async fn timeout_does_not_wait_forever_for_a_stuck_attachment() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        delay_ms: 60000,
        ..Default::default()
    });
    let mut input = plan(root.path());
    input.limits.timeout_ms = 10;
    let err = engine.runner().run(&input).await.unwrap_err();
    assert!(err.is(BLDV_024));
    assert_eq!(err.data().unwrap()["stderr"], "");
    assert_eq!(engine.calls().last().unwrap(), "rm");
}
#[tokio::test(start_paused = true)]
async fn kill_error_precedes_timeout() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        delay_ms: 20,
        fail: Some("kill"),
        ..Default::default()
    });
    let mut input = plan(root.path());
    input.limits.timeout_ms = 1;
    let err = engine.runner().run(&input).await.unwrap_err();
    assert!(err.is(BLDV_039));
    assert_eq!(engine.calls().last().unwrap(), "rm");
}

#[tokio::test]
async fn removal_error_is_returned_even_after_success() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        cleanup_error: true,
        ..Default::default()
    });
    let err = engine.runner().run(&plan(root.path())).await.unwrap_err();
    assert!(err.is(BLDV_041));
}

#[tokio::test]
async fn primary_failure_preserves_its_details_and_attaches_cleanup() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        exit: 8,
        cleanup_error: true,
        ..Default::default()
    });
    let err = engine.runner().run(&plan(root.path())).await.unwrap_err();
    assert!(err.is(BLDV_025));
    let data = err.data().unwrap();
    assert_eq!(data["exitCode"], 8);
    assert_eq!(data["cleanupFailure"]["code"], "BLDV_041");
}

#[test]
fn untyped_error_and_cleanup_are_both_recoverable() {
    let err = attach_docker_cleanup_failure(ColibriError::unexpected(), BLDV_041.failure());
    assert!(err.is(BLDV_095));
    assert_eq!(err.data().unwrap()["cleanupFailure"]["code"], "BLDV_041");
}

#[tokio::test]
async fn cancellation_after_creation_reclaims_the_exact_container() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        delay_ms: 30000,
        ..Default::default()
    });
    let runner = engine.runner();
    let input = plan(root.path());
    let task = tokio::spawn(async move { runner.run(&input).await });
    engine.started.notified().await;
    task.abort();
    let _ = task.await;
    tokio::time::timeout(Duration::from_secs(3), engine.removed.notified())
        .await
        .unwrap();
    assert_eq!(
        engine.calls.lock().unwrap().last().unwrap(),
        &["rm", "--force", &id()]
    );
}

#[tokio::test]
async fn cancellation_during_creation_waits_for_the_owned_id() {
    let root = tempdir().unwrap();
    let engine = Arc::new(Engine {
        create_pause: true,
        ..Default::default()
    });
    let runner = engine.runner();
    let input = plan(root.path());
    let task = tokio::spawn(async move { runner.run(&input).await });
    engine.create.notified().await;
    task.abort();
    let _ = task.await;
    tokio::time::timeout(Duration::from_secs(3), engine.removed.notified())
        .await
        .unwrap();
    assert_eq!(
        engine.calls.lock().unwrap().last().unwrap(),
        &["rm", "--force", &id()]
    );
}
