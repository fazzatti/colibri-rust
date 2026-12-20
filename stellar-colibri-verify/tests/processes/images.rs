use super::*;
struct Trust(bool);
#[async_trait]
impl ContainerImagePolicy for Trust {
    async fn evaluate_reference(&self, _: &ContainerImageReference) -> Result<PolicyDecision> {
        Ok(PolicyDecision::new("any", vec![], ""))
    }
    async fn evaluate(&self, _: &ContainerImageDetails) -> Result<PolicyDecision> {
        Ok(PolicyDecision::new(
            "reviewed",
            vec![PolicyCheck::new("trust", self.0)],
            "",
        ))
    }
}
#[async_trait]
impl ContainerImageResolver for Broken {
    async fn resolve(&self, _: &str) -> Result<ContainerImageDetails> {
        Err(unexpected())
    }
}
struct BadPolicy {
    reference: bool,
}
#[async_trait]
impl ContainerImagePolicy for BadPolicy {
    async fn evaluate_reference(&self, _: &ContainerImageReference) -> Result<PolicyDecision> {
        if self.reference {
            Err(unexpected())
        } else {
            Ok(PolicyDecision::new("any", vec![], ""))
        }
    }
    async fn evaluate(&self, _: &ContainerImageDetails) -> Result<PolicyDecision> {
        Err(unexpected())
    }
}
fn configured(details: ContainerImageDetails) -> Options {
    Arc::new(Adapters {
        details,
        ..Default::default()
    })
    .options()
}

#[tokio::test]
async fn skips_image_for_completed_build() {
    let state = resolve_build_image(Input::new(panic_clock(), Complete(end())))
        .await
        .unwrap();
    let Complete(report) = state else { panic!() };
    assert_eq!(report, end());
}

#[tokio::test]
async fn exact_image_manifest_with_redacted_environment() {
    let state = resolve_build_image(Input::new(deps(), source().await))
        .await
        .unwrap();
    let value = data(&state);
    assert_eq!(value.rustup_toolchain, "1.95.0");
    assert_eq!(value.image.environment, ["INTERNAL=do-not-log"]);
    let e = state.evidence();
    let info = e.image.as_ref().unwrap();
    assert!(info.details.image.environment.is_empty());
    assert!(info.policy.accepted);
    assert!(!json!(e).to_string().contains("do-not-log"));
    assert_eq!(info.details.image.manifest_digest, image().manifest_digest);
    assert_eq!(e.logs[5].level, Level::Warning);
    assert_eq!(e.logs[5].data.as_ref().unwrap()["architecture"], "amd64");
}

#[tokio::test]
async fn no_warnings_produces_an_info_event() {
    let mut o = options();
    o.policy.image = Arc::new(Trust(true));
    let state = resolve_build_image(Input::new(dependencies(o), source().await))
        .await
        .unwrap();
    assert_eq!(state.evidence().logs[5].level, Level::Info);
    assert!(data(&state).image_policy.warnings.is_empty());
}

#[tokio::test]
async fn explicit_unknowns_for_missing_platform_when_allowed() {
    let mut o = configured(ContainerImageDetails {
        os: None,
        architecture: None,
        ..image()
    });
    o.policy.image = Arc::new(Trust(true));
    let state = resolve_build_image(Input::new(dependencies(o), source().await))
        .await
        .unwrap();
    let facts = state.evidence().logs[5].data.as_ref().unwrap();
    assert_eq!(facts["architecture"], "unknown");
    assert_eq!(facts["os"], "unknown");
}

#[tokio::test]
async fn image_configuration_rejected_by_policy() {
    let o = configured(ContainerImageDetails {
        entrypoint: None,
        ..image()
    });
    let err = resolve_build_image(Input::new(dependencies(o), source().await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_017));
    assert!(err.details.as_ref().unwrap().contains("Stellar CLI"));
}

#[tokio::test]
async fn image_is_missing_a_rust_toolchain() {
    let o = configured(ContainerImageDetails {
        rustup_toolchain: None,
        ..image()
    });
    let err = resolve_build_image(Input::new(dependencies(o), source().await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_071));
}

#[tokio::test]
async fn rejects_whitespace_as_a_toolchain() {
    let o = configured(ContainerImageDetails {
        rustup_toolchain: Some(" ".into()),
        ..image()
    });
    let err = resolve_build_image(Input::new(dependencies(o), source().await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_071));
}

#[tokio::test]
async fn rejection_has_stable_fallback_details() {
    let mut o = options();
    o.policy.image = Arc::new(Trust(false));
    let err = resolve_build_image(Input::new(dependencies(o), source().await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_017));
    assert_eq!(
        err.details.as_deref(),
        Some("The selected image was rejected.")
    );
}

#[tokio::test]
async fn untrusted_reference_rejected_before_resolver() {
    let a = Arc::new(Adapters::default());
    let mut prev = source().await;
    Arc::make_mut(&mut data_mut(&mut prev).prior).recipe.image =
        IMAGE.replace("docker.io", "untrusted.test");
    let err = resolve_build_image(Input::new(dependencies(a.options()), prev))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_099));
    assert_eq!(a.calls(), ["reference"]);
}

#[tokio::test]
async fn injected_resolver_failure_maps_once() {
    let d = dependencies(Options {
        image_resolver: Some(Arc::new(Broken)),
        ..options()
    });
    let err = resolve_build_image(Input::new(d, source().await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_081));
}

#[tokio::test]
async fn injected_reference_policy_failure_maps_once() {
    let mut o = options();
    o.policy.image = Arc::new(BadPolicy { reference: true });
    let err = resolve_build_image(Input::new(dependencies(o), source().await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_081));
}

#[tokio::test]
async fn injected_manifest_policy_failure_maps_once() {
    let mut o = options();
    o.policy.image = Arc::new(BadPolicy { reference: false });
    let err = resolve_build_image(Input::new(dependencies(o), source().await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_081));
}

#[tokio::test]
async fn tampered_reference_is_revalidated() {
    let mut prev = source().await;
    Arc::make_mut(&mut data_mut(&mut prev).prior).recipe.image = "not-pinned".into();
    let err = resolve_build_image(Input::new(deps(), prev))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_016));
}

#[tokio::test]
async fn resolver_returns_different_reference() {
    let o = configured(ContainerImageDetails {
        reference: "different".into(),
        ..image()
    });
    let err = resolve_build_image(Input::new(dependencies(o), source().await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_089));
}

#[tokio::test]
async fn resolver_returns_different_digest() {
    let o = configured(ContainerImageDetails {
        manifest_digest: "different".into(),
        ..image()
    });
    let err = resolve_build_image(Input::new(dependencies(o), source().await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_089));
}

#[tokio::test]
async fn image_event_failure_retains_evidence() {
    let err = resolve_build_image(Input::new(strict_logger(), source().await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_074));
    assert_eq!(
        err.data().unwrap()["evidence"]["image"]["details"]["reference"],
        IMAGE
    );
}
