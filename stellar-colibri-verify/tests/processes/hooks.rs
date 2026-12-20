use super::*;
use convee::ConveeError;
use std::any::Any;
type Calls = Arc<Mutex<Vec<String>>>;
struct Observe {
    id: &'static str,
    target: &'static str,
    calls: Calls,
}
impl Observe {
    fn new(target: &'static str, calls: &Calls) -> Self {
        Self {
            id: target,
            target,
            calls: calls.clone(),
        }
    }
    fn mark(&self, stage: &str) {
        self.calls
            .lock()
            .unwrap()
            .push(format!("{stage} {}", self.id));
    }
}
#[async_trait]
impl BuildVerificationPipelinePlugin for Observe {
    fn id(&self) -> &str {
        self.id
    }
    fn target(&self) -> &str {
        self.target
    }
    async fn on_input(
        &self,
        _: &mut (dyn Any + Send + Sync),
        _: &BuildVerificationContext,
    ) -> Result<()> {
        self.mark("input");
        Ok(())
    }
    async fn on_output(
        &self,
        _: &mut (dyn Any + Send + Sync),
        _: &BuildVerificationContext,
    ) -> Result<()> {
        self.mark("output");
        Ok(())
    }
    async fn on_error(&self, _: &ConveeError<ColibriError>, _: &BuildVerificationContext) {
        self.mark("error");
    }
    async fn finally(&self, _: &BuildVerificationContext) -> Result<()> {
        self.mark("finally");
        Ok(())
    }
}
struct Stop {
    input: bool,
}
#[async_trait]
impl BuildVerificationPipelinePlugin for Stop {
    fn id(&self) -> &str {
        "stop"
    }
    fn target(&self) -> &str {
        BUILD_VERIFICATION_PIPELINE_ID
    }
    async fn on_input(
        &self,
        _: &mut (dyn Any + Send + Sync),
        _: &BuildVerificationContext,
    ) -> Result<()> {
        if self.input {
            Err(BLDV_099.failure())
        } else {
            Ok(())
        }
    }
    async fn on_output(
        &self,
        _: &mut (dyn Any + Send + Sync),
        _: &BuildVerificationContext,
    ) -> Result<()> {
        Err(BLDV_017.failure())
    }
}
struct Named(&'static str);
#[async_trait]
impl BuildVerificationPipelinePlugin for Named {
    fn id(&self) -> &str {
        self.0
    }
    fn target(&self) -> &str {
        BUILD_VERIFICATION_PIPELINE_ID
    }
}

#[tokio::test]
async fn stage_plugin_sees_input_output_and_finalization() {
    let calls = Calls::default();
    let p = pipe()
        .with_plugin(Observe::new(RESOLVE_BUILD_IMAGE_STEP_ID, &calls))
        .unwrap();
    p.run(request()).await.unwrap();
    assert_eq!(
        *calls.lock().unwrap(),
        [
            "input resolve-build-image",
            "output resolve-build-image",
            "finally resolve-build-image"
        ]
    );
}

#[tokio::test]
async fn every_stable_stage_and_root_can_be_targeted() {
    let calls = Calls::default();
    let mut p = pipe();
    for target in [
        BUILD_VERIFICATION_PIPELINE_ID,
        RESOLVE_VERIFICATION_TARGET_STEP_ID,
        PARSE_CONTRACT_METADATA_STEP_ID,
        VALIDATE_BUILD_RECIPE_STEP_ID,
        RESOLVE_SOURCE_ARCHIVE_STEP_ID,
        RESOLVE_BUILD_IMAGE_STEP_ID,
        EXECUTE_CONTRACT_BUILD_STEP_ID,
        SELECT_BUILD_ARTIFACT_STEP_ID,
        COMPARE_CONTRACT_WASM_STEP_ID,
    ] {
        p.add_plugin(Arc::new(Observe::new(target, &calls)))
            .unwrap();
    }
    p.run(request()).await.unwrap();
    let all = calls.lock().unwrap();
    assert_eq!(all.len(), 27);
    let ids: Vec<_> = all
        .iter()
        .filter_map(|c| c.strip_prefix("input "))
        .collect();
    assert_eq!(
        ids,
        [
            "BuildVerificationPipeline",
            "resolve-verification-target",
            "parse-contract-metadata",
            "validate-build-recipe",
            "resolve-source-archive",
            "resolve-build-image",
            "execute-contract-build",
            "select-build-artifact",
            "compare-contract-wasm"
        ]
    );
    assert_eq!(all.last().unwrap(), "finally BuildVerificationPipeline");
}

#[test]
fn unknown_plugin_target() {
    let error = pipe()
        .with_plugin(Observe::new("wrong-step", &Calls::default()))
        .err()
        .unwrap();
    assert!(error.is(BLDV_075));
    assert_eq!(error.data().unwrap()["target"], "wrong-step");
}

#[tokio::test]
async fn registrations_follow_caller_order() {
    let calls = Calls::default();
    let first = Observe {
        id: "first",
        ..Observe::new(RESOLVE_BUILD_IMAGE_STEP_ID, &calls)
    };
    let second = Observe {
        id: "second",
        ..Observe::new(RESOLVE_BUILD_IMAGE_STEP_ID, &calls)
    };
    let p = ContractBuildVerifier::new(Options {
        plugins: vec![Arc::new(first), Arc::new(second)],
        ..options()
    })
    .unwrap();
    p.verify(request()).await.unwrap();
    assert_eq!(
        *calls.lock().unwrap(),
        [
            "input first",
            "input second",
            "output first",
            "output second",
            "finally first",
            "finally second"
        ]
    );
}

#[tokio::test]
async fn observes_connector_targets() {
    let calls = Calls::default();
    let p = pipe()
        .with_plugin(Observe::new(ARTIFACT_TO_COMPARISON_CONNECTOR_ID, &calls))
        .unwrap();
    p.run(request()).await.unwrap();
    assert_eq!(
        calls.lock().unwrap()[1],
        "output build-verification-artifact-to-comparison"
    );
}

#[tokio::test]
async fn a_failing_process_reports_error_before_finally() {
    let calls = Calls::default();
    let p = pipe()
        .with_plugin(Observe::new(PARSE_CONTRACT_METADATA_STEP_ID, &calls))
        .unwrap();
    let e = p.run(strict([1])).await.unwrap_err();
    assert!(e.is(BLDV_003));
    assert_eq!(
        *calls.lock().unwrap(),
        [
            "input parse-contract-metadata",
            "error parse-contract-metadata",
            "finally parse-contract-metadata"
        ]
    );
}

#[tokio::test]
async fn root_plugin_can_fail_before_a_network_call() {
    let a = Arc::new(Adapters::default());
    let v = ContractBuildVerifier::new(Options {
        plugins: vec![Arc::new(Stop { input: true })],
        ..a.options()
    })
    .unwrap();
    let e = v.verify(request()).await.unwrap_err();
    assert!(e.is(BLDV_099));
    assert!(a.calls().is_empty());
}

#[tokio::test]
async fn reject_the_root_result() {
    let p = pipe().with_plugin(Stop { input: false }).unwrap();
    let e = p.run(request()).await.unwrap_err();
    assert!(e.is(BLDV_017));
}

#[tokio::test]
async fn default_hooks_are_transparent_on_success() {
    let p = pipe().with_plugin(Named("marker")).unwrap();
    assert_eq!(p.run(request()).await.unwrap().status(), Status::Verified);
}

#[tokio::test]
async fn default_error_hook_preserves_failure() {
    let p = pipe().with_plugin(Named("marker")).unwrap();
    assert!(p.run(strict([1])).await.unwrap_err().is(BLDV_003));
}

#[test]
fn registrations_are_local_to_the_decorated_copy() {
    let p = pipe();
    let mut other = p
        .with_plugin(Named("marker"))
        .unwrap()
        .with_plugin(Named("later"))
        .unwrap();
    other.remove_plugin("marker");
    assert_eq!(
        other.plugins().map(|p| p.id()).collect::<Vec<_>>(),
        ["later"]
    );
    assert_eq!(p.plugins().count(), 0);
}

#[test]
fn empty_id() {
    assert!(pipe().with_plugin(Named("")).err().unwrap().is(BLDV_075));
}

#[test]
fn duplicate_ids_rejected_on_construction() {
    let error = ContractBuildVerifier::new(Options {
        plugins: vec![Arc::new(Named("same")), Arc::new(Named("same"))],
        ..options()
    })
    .err()
    .unwrap();
    assert!(error.is(BLDV_075));
}
