use super::*;

#[test]
fn partial_limits_inherit_defaults() {
    let limits: BuildVerificationLimits = serde_json::from_value(json!({"maxFiles":3})).unwrap();
    let normalized = normalize_build_verification_limits(limits).unwrap();
    assert_eq!(normalized.max_files, 3);
    assert_eq!(normalized.timeout_ms, 600_000);
    assert_eq!(DEFAULT_BUILD_VERIFICATION_LIMITS.max_files, 20_000);
}

#[test]
fn rejects_zero_runtime_limit() {
    let mut o = options();
    o.limits.timeout_ms = 0;
    assert!(ContractBuildVerifier::new(o).err().unwrap().is(BLDV_000));
}

#[test]
fn rejects_zero_log_budget() {
    let mut o = options();
    o.limits.max_log_bytes = 0;
    assert!(ContractBuildVerifier::new(o).err().unwrap().is(BLDV_000));
}

#[test]
fn rejects_unknown_limits() {
    assert!(serde_json::from_value::<BuildVerificationLimits>(json!({"typo":1})).is_err());
}

#[tokio::test]
async fn default_verifier_can_inspect_metadata_without_accessing_a_docker_daemon() {
    let verifier = ContractBuildVerifier::new(Options::default()).unwrap();
    let d = verifier.verification_pipe.dependencies();
    assert!(d.network_evidence.is_none());
    assert!(!d.allow_build_network);
    assert!(d.runtime.logging.logger.is_none());
    assert!(!d.runtime.logging.strict);
    assert_eq!(
        verifier.verify(strict(EMPTY)).await.unwrap().status(),
        Status::NotApplicable
    );
}

#[tokio::test]
async fn injected_instances_are_kept_and_receive_their_logs() {
    let log = Arc::new(BoundedVerificationLogCollector::default());
    let o = Options {
        allow_build_network: true,
        logger: Some(log.clone()),
        strict_logger: true,
        ..options()
    };
    let d = create_default_build_verification_dependencies(o.clone()).unwrap();
    assert!(Arc::ptr_eq(
        &d.target_resolver,
        o.target_resolver.as_ref().unwrap()
    ));
    assert!(Arc::ptr_eq(
        &d.source_provider,
        o.source_provider.as_ref().unwrap()
    ));
    assert!(Arc::ptr_eq(
        &d.image_resolver,
        o.image_resolver.as_ref().unwrap()
    ));
    assert!(Arc::ptr_eq(&d.policy.image, &o.policy.image));
    assert!(Arc::ptr_eq(&d.policy.command, &o.policy.command));
    assert!(Arc::ptr_eq(&d.policy.options, &o.policy.options));
    assert!(Arc::ptr_eq(
        &d.archive_extractor,
        o.archive_extractor.as_ref().unwrap()
    ));
    assert!(Arc::ptr_eq(
        &d.artifact_collector,
        o.artifact_collector.as_ref().unwrap()
    ));
    assert!(Arc::ptr_eq(&d.runner, o.runner.as_ref().unwrap()));
    assert!(d.allow_build_network && d.runtime.logging.strict);
    let result = create_build_verification_pipeline(d)
        .unwrap()
        .run(request())
        .await
        .unwrap();
    assert_eq!(result.evidence().logs, log.events());
}

#[test]
fn configured_network_is_normalized() {
    let net = NetworkConfig::testnet();
    let d = dependencies(Options {
        network: Some(net.clone().into()),
        ..Default::default()
    });
    let evidence = d.network_evidence.as_ref().unwrap();
    assert_eq!(evidence.network_passphrase, net.passphrase());
    assert_eq!(
        evidence.rpc_url.as_deref(),
        Some("https://soroban-testnet.stellar.org/")
    );
    assert_eq!(evidence.input, NetworkInput::NetworkConfig);
}

#[test]
fn rejects_invalid_docker_name_prefix() {
    let mut o = Options::default();
    o.docker.container_name_prefix = Some("invalid prefix".into());
    assert!(
        create_default_build_verification_dependencies(o)
            .err()
            .unwrap()
            .is(BLDV_132)
    );
}

#[tokio::test]
async fn reusable_verifier_retains_no_previous_run_state() {
    let v = ContractBuildVerifier::new(options()).unwrap();
    assert_eq!(v.verification_pipe.id(), BUILD_VERIFICATION_PIPELINE_ID);
    let result = v.verify(request()).await.unwrap();
    assert_eq!(result.status(), Status::Verified);
    let result = v.verify_json(json!(strict(EMPTY))).await.unwrap();
    assert_eq!(result.status(), Status::NotApplicable);
    assert_eq!(result.evidence().logs.len(), 3);
    assert!(result.evidence().artifact.is_none());
}

#[tokio::test]
async fn one_shot_verification() {
    let result = verify_contract_build(request(), options()).await.unwrap();
    assert_eq!(result.status(), Status::Verified);
    assert_eq!(result.evidence().mode, Mode::OutOfBand);
}

#[tokio::test]
async fn one_shot_rejects_invalid_network() {
    let request_options = Options {
        network: Some(NetworkConfig::custom("").into()),
        ..options()
    };
    let e = verify_contract_build(request(), request_options)
        .await
        .unwrap_err();
    assert!(e.is(BLDV_000));
}

#[test]
fn default_clock_is_rfc3339() {
    let r = VerificationProcessRuntime::default();
    let value = (r.now)();
    assert!(value.ends_with('Z'));
    assert!(r.logging.logger.is_none());
}
