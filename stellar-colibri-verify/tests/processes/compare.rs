use super::*;

#[tokio::test]
async fn forwards_completed_state_during_selection() {
    let state = select_build_artifact(Input::new(panic_clock(), Complete(end())))
        .await
        .unwrap();
    let Complete(report) = state else { panic!() };
    assert_eq!(report, end());
}

#[tokio::test]
async fn picks_exact_package_and_profile_without_including_wasm_in_evidence() {
    let mut prev = execution().await;
    let value = data_mut(&mut prev);
    value.candidates = vec![
        value.candidates[0].clone(),
        BuildArtifactCandidate::new("target/wasm32v1-none/release/other.wasm", V2),
        BuildArtifactCandidate::new("target/wasm32v1-none/debug/demo_account.wasm", V2),
    ]
    .into();
    let state = select_build_artifact(Input::new(deps(), prev))
        .await
        .unwrap();
    let info = state.evidence().artifact.as_ref().unwrap();
    assert_eq!(info.path, OUTPUT);
    assert_eq!(info.sha256, sha256_hex(V1));
    assert!(json!(info).get("bytes").is_none());
    assert_eq!(data(&state).artifact.bytes.as_ref(), V1);
}

#[tokio::test]
async fn missing_candidate() {
    let mut prev = execution().await;
    data_mut(&mut prev).candidates = Arc::from([]);
    let err = select_build_artifact(Input::new(deps(), prev))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_027));
}

#[tokio::test]
async fn ambiguous_candidates_retain_all_paths() {
    let mut prev = execution().await;
    let value = data_mut(&mut prev);
    value.candidates = vec![
        value.candidates[0].clone(),
        BuildArtifactCandidate::new(
            "target/wasm32-unknown-unknown/release/demo_account.wasm",
            V2,
        ),
    ]
    .into();
    let err = select_build_artifact(Input::new(deps(), prev))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_028));
    assert_eq!(err.data().unwrap()["paths"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn selector_clock_panics() {
    let e = select_build_artifact(Input::new(panic_clock(), execution().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_083));
    assert_eq!(e.data().unwrap()["evidence"]["artifact"]["path"], OUTPUT);
}

#[tokio::test]
async fn strict_logger_error_after_selection() {
    let e = select_build_artifact(Input::new(strict_logger(), execution().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_074));
}

#[tokio::test]
async fn comparison_passes_completed_report_through_unchanged() {
    let report = compare_contract_wasm(Input::new(panic_clock(), Complete(end())))
        .await
        .unwrap();
    assert_eq!(report, end());
}

#[tokio::test]
async fn compares_the_exact_rebuilt_artifact() {
    let report = compare_contract_wasm(Input::new(deps(), selected().await))
        .await
        .unwrap();
    assert_eq!(report.status(), Status::Verified);
    let comparison = report.evidence().comparison.as_ref().unwrap();
    assert!(comparison.equal);
    assert_eq!(comparison.target_length, V1.len());
    assert_eq!(comparison.rebuilt_length, V1.len());
    assert_eq!(
        report.evidence().logs.last().unwrap().code,
        "BLDV_WASM_VERIFIED"
    );
}

#[tokio::test]
async fn mismatch_is_a_result_even_when_digest_claims_agree() {
    let mut prev = selected().await;
    let mut modified = V1.to_vec();
    modified[7] ^= 1;
    data_mut(&mut prev).artifact.bytes = modified.into();
    assert_eq!(data(&prev).artifact.sha256, data(&prev).wasm_hash);
    let report = compare_contract_wasm(Input::new(deps(), prev))
        .await
        .unwrap();
    assert_eq!(report.status(), Status::Mismatch);
    assert!(!report.evidence().comparison.as_ref().unwrap().equal);
    assert_eq!(report.evidence().logs.last().unwrap().level, Level::Warning);
}

#[tokio::test]
async fn unexpected_comparison_clock_failure() {
    let e = compare_contract_wasm(Input::new(panic_clock(), selected().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_084));
}

#[tokio::test]
async fn strict_logging_error_after_comparison_keeps_resulting_facts() {
    let e = compare_contract_wasm(Input::new(strict_logger(), selected().await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_074));
    assert_eq!(e.data().unwrap()["evidence"]["comparison"]["equal"], true);
}
