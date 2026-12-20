use super::*;

#[tokio::test]
async fn terminal_state_keeps_the_original_result() {
    let state = parse_contract_metadata(Input::new(panic_clock(), Complete(end())))
        .await
        .unwrap();
    let Complete(report) = state else { panic!() };
    assert_eq!(report, end());
}

#[tokio::test]
async fn ordered_entries_and_original_section_index() {
    let prev = target(strict(V1)).await;
    let state = parse_contract_metadata(Input::new(deps(), prev))
        .await
        .unwrap();
    let facts = state.evidence().metadata.as_ref().unwrap();
    assert_eq!(facts.section_count, 2);
    assert_eq!(facts.selected_section, Some(1));
    assert_eq!(
        data(&state).metadata.entries,
        extract_contract_metadata(V1).unwrap()
    );
    assert_eq!(facts.entries[2].value, "--locked");
    assert_eq!(facts.entries[4].value, "--optimize");
    assert_eq!(state.evidence().logs[2].code, "BLDV_METADATA_PARSED");
}

#[tokio::test]
async fn strict_request_with_no_build_metadata_records_target_hash() {
    let state = parse_contract_metadata(Input::new(deps(), target(strict(EMPTY)).await))
        .await
        .unwrap();
    assert_eq!(state.evidence().logs[2].level, Level::Warning);
    let Complete(Report::NotApplicable {
        reason,
        target_wasm_hash,
        ..
    }) = state
    else {
        panic!()
    };
    assert_eq!(reason, NotApplicableReason::MissingSep58Metadata);
    assert_eq!(target_wasm_hash, Some(sha256_hex(EMPTY)));
}

#[tokio::test]
async fn explicit_recipe_can_operate_without_metadata() {
    let req = Request::out_of_band(VerificationTarget::wasm(EMPTY), archive(), recipe());
    let state = parse_contract_metadata(Input::new(deps(), target(req).await))
        .await
        .unwrap();
    assert!(data(&state).metadata.entries.is_empty());
    assert_eq!(state.evidence().logs[2].code, "BLDV_SEP58_METADATA_MISSING");
}

#[tokio::test]
async fn invalid_wasm_retains_target_evidence() {
    let err = parse_contract_metadata(Input::new(deps(), target(strict([1, 2])).await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_003));
    assert_eq!(err.data().unwrap()["evidence"]["target"]["wasmLength"], 2);
}

#[tokio::test]
async fn unwinding_metadata_clock_is_mapped_once() {
    let err = parse_contract_metadata(Input::new(panic_clock(), target(request()).await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_078));
    assert_eq!(
        err.data().unwrap()["evidence"]["metadata"]["sectionCount"],
        2
    );
}

#[tokio::test]
async fn strict_logging_failure_while_recording_parsed_metadata() {
    let err = parse_contract_metadata(Input::new(strict_logger(), target(strict(V1)).await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_074));
}

#[tokio::test]
async fn recipe_validation_forwards_a_completed_state() {
    let state = validate_build_recipe(Input::new(panic_clock(), Complete(end())))
        .await
        .unwrap();
    let Complete(report) = state else { panic!() };
    assert_eq!(report, end());
}

#[tokio::test]
async fn caller_recipe_is_checked_by_both_policies() {
    let a = Arc::new(Adapters::default());
    let state = validate_build_recipe(Input::new(
        dependencies(a.options()),
        metadata(request()).await,
    ))
    .await
    .unwrap();
    let f = state.evidence().recipe.as_ref().unwrap();
    assert_eq!(a.calls(), ["command", "options"]);
    assert!(f.command_policy.accepted && f.option_policy.accepted);
    assert_eq!(f.provenance, RecipeProvenance::CallerSupplied);
    assert_eq!(data(&state).recipe.options, ["--package=demo-account"]);
    assert!(f.recipe.source_sha256.is_none());
}

#[tokio::test]
async fn exact_producer_option_and_metadata_order() {
    let state = validate_build_recipe(Input::new(deps(), metadata(strict(V1)).await))
        .await
        .unwrap();
    let f = state.evidence().recipe.as_ref().unwrap();
    assert_eq!(f.provenance, RecipeProvenance::OnChainSep58Metadata);
    assert_eq!(
        data(&state).recipe.options,
        [
            "--locked",
            "--package=build-verification-upgradeable-contract",
            "--optimize"
        ]
    );
    assert_eq!(
        data(&state).recipe.metadata,
        &extract_contract_metadata(V1).unwrap()[1..]
    );
}

#[tokio::test]
async fn removed_recipe_fields_make_strict_build_inapplicable() {
    let mut prev = metadata(strict(V1)).await;
    data_mut(&mut prev).metadata.entries.clear();
    let state = validate_build_recipe(Input::new(deps(), prev))
        .await
        .unwrap();
    assert_eq!(state.evidence().logs[3].code, "BLDV_SEP58_RECIPE_MISSING");
    assert!(matches!(
        state,
        Complete(Report::NotApplicable {
            reason: NotApplicableReason::MissingSep58Metadata,
            ..
        })
    ));
}

#[test]
fn missing_explicit_recipe_is_a_distinct_error() {
    assert!(
        requested_recipe(Mode::OutOfBand, &[], None)
            .unwrap_err()
            .is(BLDV_007)
    );
}

#[tokio::test]
async fn untrusted_command_is_rejected_before_options() {
    let a = Arc::new(Adapters::default());
    let r = OutOfBandBuildRecipe {
        arguments: Some(vec!["other".into()]),
        ..recipe()
    };
    let req = Request::out_of_band(VerificationTarget::wasm(V1), archive(), r);
    let e = validate_build_recipe(Input::new(dependencies(a.options()), metadata(req).await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_053));
    assert_eq!(a.calls(), ["command"]);
}

#[tokio::test]
async fn unknown_flags_are_rejected_after_command_approval() {
    let r = OutOfBandBuildRecipe {
        options: Some(vec!["--other".into()]),
        ..recipe()
    };
    let req = Request::out_of_band(VerificationTarget::wasm(V1), archive(), r);
    let e = validate_build_recipe(Input::new(deps(), metadata(req).await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_054));
}
#[async_trait]
impl BuildCommandPolicy for Broken {
    async fn evaluate(&self, _: &[String]) -> Result<PolicyDecision> {
        Err(unexpected())
    }
}
#[async_trait]
impl BuildOptionPolicy for Broken {
    async fn evaluate(&self, _: &[String], _: &[String]) -> Result<PolicyDecision> {
        Err(unexpected())
    }
}

#[tokio::test]
async fn command_policy_failure_gets_recipe_code() {
    let mut o = options();
    o.policy.command = Arc::new(Broken);
    let err = validate_build_recipe(Input::new(dependencies(o), metadata(request()).await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_079));
}

#[tokio::test]
async fn option_policy_failure_gets_recipe_code() {
    let mut o = options();
    o.policy.options = Arc::new(Broken);
    let err = validate_build_recipe(Input::new(dependencies(o), metadata(request()).await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_079));
}

#[tokio::test]
async fn malformed_recipe_fails_before_calling_policy() {
    let r = OutOfBandBuildRecipe::default();
    let req = Request::out_of_band(VerificationTarget::wasm(V1), archive(), r);
    let err = validate_build_recipe(Input::new(deps(), metadata(req).await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_006));
}

#[tokio::test]
async fn logger_failure_during_recipe_approval_retains_the_recipe() {
    let err = validate_build_recipe(Input::new(strict_logger(), metadata(request()).await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_074));
    assert!(err.data().unwrap()["evidence"]["recipe"].is_object());
}

#[tokio::test]
async fn logger_failure_when_recipe_was_removed() {
    let mut prev = metadata(strict(V1)).await;
    data_mut(&mut prev).metadata.entries.clear();
    let err = validate_build_recipe(Input::new(strict_logger(), prev))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_074));
}
