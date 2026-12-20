use super::*;
struct Workspace {
    fail_new: bool,
    fail_remove: bool,
    removed: Mutex<Option<PathBuf>>,
}
impl Workspace {
    fn new(fail_new: bool, fail_remove: bool) -> Self {
        Self {
            fail_new,
            fail_remove,
            removed: Mutex::default(),
        }
    }
}
#[async_trait]
impl ContractBuildWorkspace for Workspace {
    async fn make_temp_dir(&self) -> Result<TempDir> {
        if self.fail_new {
            Err(unexpected())
        } else {
            SystemBuildWorkspace.make_temp_dir().await
        }
    }
    async fn remove(&self, dir: TempDir) -> Result<()> {
        *self.removed.lock().unwrap() = Some(dir.path().to_owned());
        SystemBuildWorkspace.remove(dir).await?;
        if self.fail_remove {
            Err(unexpected())
        } else {
            Ok(())
        }
    }
}
#[async_trait]
impl VerificationArchiveExtractor for Broken {
    async fn extract(
        &self,
        _: VerificationArchiveExtractorInput<'_>,
    ) -> Result<VerificationArchiveExtractorOutput> {
        Err(BLDV_044.failure())
    }
}
struct CollectionError {
    fail_before: bool,
}
#[async_trait]
impl BuildArtifactCollector for CollectionError {
    async fn snapshot(
        &self,
        _: &Path,
        _: &BuildVerificationLimits,
    ) -> Result<BuildArtifactSnapshot> {
        if self.fail_before {
            Err(BLDV_035.failure())
        } else {
            Ok(BuildArtifactSnapshot::new())
        }
    }
    async fn collect(
        &self,
        _: &Path,
        _: &BuildArtifactSnapshot,
        _: &BuildVerificationLimits,
    ) -> Result<Vec<BuildArtifactCandidate>> {
        Err(BLDV_087.failure())
    }
}

#[tokio::test]
async fn completed_input_does_not_create_a_directory() {
    let workspace = Arc::new(Workspace::new(true, true));
    let opts = Options {
        workspace: Some(workspace.clone()),
        ..options()
    };
    let state = execute_contract_build(Input::new(dependencies(opts), Complete(end())))
        .await
        .unwrap();
    assert!(workspace.removed.lock().unwrap().is_none());
    let Complete(report) = state else { panic!() };
    assert_eq!(report, end());
}

#[tokio::test]
async fn build_boundaries_run_in_order_with_an_owned_directory() {
    let a = Arc::new(Adapters::default());
    let workspace = Arc::new(Workspace::new(false, false));
    let d = dependencies(Options {
        workspace: Some(workspace.clone()),
        allow_build_network: true,
        ..a.options()
    });
    let state = execute_contract_build(Input::new(d, approved().await))
        .await
        .unwrap();
    assert_eq!(a.calls(), ["extract", "snapshot", "run", "collect"]);
    assert_eq!(
        workspace.removed.lock().unwrap().as_ref(),
        Some(&a.workspace())
    );
    assert!(!a.workspace().exists());
    let details = state.evidence().execution.as_ref().unwrap();
    assert_eq!(
        details.arguments,
        ["contract", "build", "--package=demo-account"]
    );
    assert!(details.network_enabled);
    assert_eq!(details.rustup_toolchain, "1.95.0");
    assert_eq!(details.duration_ms, 123);
    assert_eq!(details.candidates[0].path, OUTPUT);
    assert_eq!(data(&state).candidates[0].bytes.as_ref(), V1);
}

#[tokio::test]
async fn default_workspace_is_removed_after_collection() {
    let a = Arc::new(Adapters::default());
    let state = execute_contract_build(Input::new(dependencies(a.options()), approved().await))
        .await
        .unwrap();
    assert!(
        a.workspace()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("colibri-build-verification-")
    );
    assert!(!a.workspace().exists());
    assert!(!state.evidence().execution.as_ref().unwrap().network_enabled);
}

#[tokio::test]
async fn reports_creation_failure() {
    let a = Arc::new(Adapters::default());
    let d = dependencies(Options {
        workspace: Some(Arc::new(Workspace::new(true, false))),
        ..a.options()
    });
    let e = execute_contract_build(Input::new(d, approved().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_064));
    assert!(a.calls().is_empty());
}

#[tokio::test]
async fn reports_cleanup_failure_after_successful_execution() {
    let d = dependencies(Options {
        workspace: Some(Arc::new(Workspace::new(false, true))),
        ..options()
    });
    let e = execute_contract_build(Input::new(d, approved().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_086));
    assert_eq!(e.data().unwrap()["evidence"]["execution"]["exitCode"], 0);
}

#[tokio::test]
async fn typed_runner_failure_still_removes_source() {
    let a = Arc::new(Adapters {
        error: Some(BLDV_022.failure()),
        ..Default::default()
    });
    let e = execute_contract_build(Input::new(dependencies(a.options()), approved().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_022));
    assert!(!a.workspace().exists());
    assert_eq!(a.calls(), ["extract", "snapshot", "run"]);
}

#[tokio::test]
async fn foreign_runner_failure_is_normalized_at_build() {
    let a = Arc::new(Adapters {
        error: Some(unexpected()),
        ..Default::default()
    });
    let e = execute_contract_build(Input::new(dependencies(a.options()), approved().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_082));
    assert!(!a.workspace().exists());
}

#[tokio::test]
async fn primary_failure_survives_a_second_error_at_cleanup() {
    let a = Arc::new(Adapters {
        error: Some(BLDV_022.failure()),
        ..Default::default()
    });
    let d = dependencies(Options {
        workspace: Some(Arc::new(Workspace::new(false, true))),
        ..a.options()
    });
    let e = execute_contract_build(Input::new(d, approved().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_022));
    assert_eq!(e.data().unwrap()["cleanupFailure"]["code"], BLDV_086.code);
}

#[tokio::test]
async fn failed_extraction_skips_runner_and_disposes_workspace() {
    let workspace = Arc::new(Workspace::new(false, false));
    let a = Arc::new(Adapters::default());
    let d = dependencies(Options {
        workspace: Some(workspace.clone()),
        archive_extractor: Some(Arc::new(Broken)),
        ..a.options()
    });
    let e = execute_contract_build(Input::new(d, approved().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_044));
    assert!(!workspace.removed.lock().unwrap().as_ref().unwrap().exists());
    assert!(a.calls().is_empty());
}

#[tokio::test]
async fn failed_snapshot_skips_runner() {
    let a = Arc::new(Adapters::default());
    let d = dependencies(Options {
        artifact_collector: Some(Arc::new(CollectionError { fail_before: true })),
        ..a.options()
    });
    let e = execute_contract_build(Input::new(d, approved().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_035));
    assert_eq!(a.calls(), ["extract"]);
    assert!(!a.workspace().exists());
}

#[tokio::test]
async fn failed_collection_does_not_leave_the_build_tree() {
    let a = Arc::new(Adapters::default());
    let d = dependencies(Options {
        artifact_collector: Some(Arc::new(CollectionError { fail_before: false })),
        ..a.options()
    });
    let e = execute_contract_build(Input::new(d, approved().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_087));
    assert_eq!(a.calls(), ["extract", "run"]);
    assert!(!a.workspace().exists());
}

#[tokio::test]
async fn nonzero_exit_code_is_enforced_even_for_custom_runners() {
    let a = Arc::new(Adapters {
        exit_code: 2,
        ..Default::default()
    });
    let e = execute_contract_build(Input::new(dependencies(a.options()), approved().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_025));
    assert_eq!(e.data().unwrap()["exitCode"], 2);
    assert_eq!(a.calls(), ["extract", "snapshot", "run"]);
}

#[tokio::test]
async fn running_a_different_image_is_an_operational_error() {
    let a = Arc::new(Adapters {
        digest: Some("sha256:other".into()),
        ..Default::default()
    });
    let e = execute_contract_build(Input::new(dependencies(a.options()), approved().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_072));
    assert_eq!(e.data().unwrap()["actual"], "sha256:other");
}

#[tokio::test]
async fn strict_logger_failure_after_collection() {
    let e = execute_contract_build(Input::new(strict_logger(), approved().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_074));
    assert_eq!(
        e.data().unwrap()["evidence"]["execution"]["candidates"][0]["path"],
        OUTPUT
    );
}
