use super::*;
use convee::{plugin, step};

#[test]
fn connector_names_match_the_public_contract() {
    assert_eq!(
        INPUT_TO_RESOLVE_TARGET_CONNECTOR_ID,
        "build-verification-input-to-resolve-target"
    );
    assert_eq!(
        TARGET_TO_METADATA_CONNECTOR_ID,
        "build-verification-target-to-metadata"
    );
    assert_eq!(
        METADATA_TO_RECIPE_CONNECTOR_ID,
        "build-verification-metadata-to-recipe"
    );
    assert_eq!(
        RECIPE_TO_SOURCE_CONNECTOR_ID,
        "build-verification-recipe-to-source"
    );
    assert_eq!(
        SOURCE_TO_IMAGE_CONNECTOR_ID,
        "build-verification-source-to-image"
    );
    assert_eq!(
        IMAGE_TO_EXECUTION_CONNECTOR_ID,
        "build-verification-image-to-execution"
    );
    assert_eq!(
        EXECUTION_TO_ARTIFACT_CONNECTOR_ID,
        "build-verification-execution-to-artifact"
    );
    assert_eq!(
        ARTIFACT_TO_COMPARISON_CONNECTOR_ID,
        "build-verification-artifact-to-comparison"
    );
}

#[test]
fn reads_a_required_result() {
    let ctx = pipe().context();
    step(|_: ()| 42_u64)
        .named("previous")
        .run_with(&ctx, ())
        .unwrap();
    assert_eq!(
        get_required_build_verification_step_output::<u64>(&ctx, "previous").unwrap(),
        42
    );
}

#[test]
fn missing_snapshot_is_a_typed_connector_failure() {
    let err = get_required_build_verification_step_output::<u64>(&pipe().context(), "missing")
        .unwrap_err();
    assert!(err.is(BLDV_094));
    assert_eq!(err.data().unwrap()["stepId"], "missing");
}

#[test]
fn wrong_type_is_a_typed_connector_failure() {
    let ctx = pipe().context();
    step(|_: ()| 42_u64)
        .named("previous")
        .run_with(&ctx, ())
        .unwrap();
    let err = get_required_build_verification_step_output::<String>(&ctx, "previous").unwrap_err();
    assert!(err.is(BLDV_094));
}

#[tokio::test]
async fn maps_the_public_request_and_injected_runtime() {
    let p = pipe();
    let out = p
        .steps
        .input
        .run_with(&p.context(), request())
        .await
        .unwrap();
    assert!(Arc::ptr_eq(&out.dependencies, p.dependencies()));
    assert_eq!(*out.state, request());
}

#[tokio::test]
async fn connectors_forward_the_correct_context_outputs() {
    let p = pipe();
    let ctx = p.context();
    p.run_with(&ctx, request()).await.unwrap();
    let parse = get_required_build_verification_step_output::<ParseContractMetadataInput>(
        &ctx,
        TARGET_TO_METADATA_CONNECTOR_ID,
    )
    .unwrap();
    assert_eq!(data(&parse.state).wasm_hash, sha256_hex(V1));
    assert!(Arc::ptr_eq(&parse.dependencies, p.dependencies()));
    let recipe = get_required_build_verification_step_output::<ValidateBuildRecipeInput>(
        &ctx,
        METADATA_TO_RECIPE_CONNECTOR_ID,
    )
    .unwrap();
    assert_eq!(data(&recipe.state).metadata.selected_section, Some(1));
    let source = get_required_build_verification_step_output::<ResolveSourceArchiveInput>(
        &ctx,
        RECIPE_TO_SOURCE_CONNECTOR_ID,
    )
    .unwrap();
    assert_eq!(data(&source.state).recipe.image, IMAGE);
    let image = get_required_build_verification_step_output::<ResolveBuildImageInput>(
        &ctx,
        SOURCE_TO_IMAGE_CONNECTOR_ID,
    )
    .unwrap();
    assert_eq!(data(&image.state).source.evidence.size, Some(3));
    let execute = get_required_build_verification_step_output::<ExecuteContractBuildInput>(
        &ctx,
        IMAGE_TO_EXECUTION_CONNECTOR_ID,
    )
    .unwrap();
    assert_eq!(data(&execute.state).rustup_toolchain, "1.95.0");
    let artifact = get_required_build_verification_step_output::<SelectBuildArtifactInput>(
        &ctx,
        EXECUTION_TO_ARTIFACT_CONNECTOR_ID,
    )
    .unwrap();
    assert_eq!(data(&artifact.state).execution.exit_code, 0);
    let compare = get_required_build_verification_step_output::<CompareContractWasmInput>(
        &ctx,
        ARTIFACT_TO_COMPARISON_CONNECTOR_ID,
    )
    .unwrap();
    assert_eq!(data(&compare.state).artifact.path, OUTPUT);
}

#[tokio::test]
async fn a_value_passed_to_a_connector_cannot_substitute_for_the_preceding_step() {
    let error = build_verification_target_to_metadata()
        .run_with(&pipe().context(), target(request()).await)
        .await
        .err()
        .unwrap();
    assert!(error.domain().unwrap().is(BLDV_094));
}

#[test]
fn stable_pipeline_with_sixteen_ordered_children() {
    let p = pipe();
    assert_eq!(p.id(), "BuildVerificationPipeline");
    assert_eq!(
        p.steps.compare_contract_wasm.id(),
        COMPARE_CONTRACT_WASM_STEP_ID
    );
    let ids = p.graph().children();
    assert_eq!(
        ids.iter().map(AsRef::<str>::as_ref).collect::<Vec<_>>(),
        [
            "build-verification-input-to-resolve-target",
            "resolve-verification-target",
            "build-verification-target-to-metadata",
            "parse-contract-metadata",
            "build-verification-metadata-to-recipe",
            "validate-build-recipe",
            "build-verification-recipe-to-source",
            "resolve-source-archive",
            "build-verification-source-to-image",
            "resolve-build-image",
            "build-verification-image-to-execution",
            "execute-contract-build",
            "build-verification-execution-to-artifact",
            "select-build-artifact",
            "build-verification-artifact-to-comparison",
            "compare-contract-wasm"
        ]
    );
    p.validate().unwrap();
}

#[tokio::test]
async fn each_boundary_runs_once_in_the_expected_order() {
    let a = Arc::new(Adapters::default());
    let p = create_build_verification_pipeline((*dependencies(a.options())).clone()).unwrap();
    let result = p.run(request()).await.unwrap();
    assert_eq!(result.status(), Status::Verified);
    assert_eq!(
        a.calls(),
        [
            "target",
            "command",
            "options",
            "source",
            "reference",
            "image",
            "approve",
            "extract",
            "snapshot",
            "run",
            "collect"
        ]
    );
    assert_eq!(result.evidence().logs.len(), 9);
}

#[tokio::test]
async fn different_release_bytes_yield_mismatch() {
    let a = Arc::new(Adapters {
        bytes: V2.to_vec(),
        ..Default::default()
    });
    let p = ContractBuildVerifier::new(a.options())
        .unwrap()
        .verification_pipe;
    let result = p.run(request()).await.unwrap();
    assert_eq!(result.status(), Status::Mismatch);
    assert_eq!(
        result.evidence().artifact.as_ref().unwrap().sha256,
        sha256_hex(V2)
    );
}

#[tokio::test]
async fn strict_sep58_uses_authoritative_producer_arguments() {
    let bytes = strict_module();
    let a = Arc::new(Adapters {
        bytes: bytes.clone(),
        ..Default::default()
    });
    let p = ContractBuildVerifier::new(a.options())
        .unwrap()
        .verification_pipe;
    let result = p.run(strict(bytes)).await.unwrap();
    assert_eq!(result.status(), Status::Verified);
    let facts = result.evidence();
    assert_eq!(
        facts.recipe_provenance,
        Some(RecipeProvenance::OnChainSep58Metadata)
    );
    let args = &facts.execution.as_ref().unwrap().arguments;
    assert_eq!(
        args[..4],
        ["contract", "build", "--locked", "--package=demo-account"]
    );
    assert_eq!(args.last().unwrap(), &format!("source_uri={URI}"));
}

#[tokio::test]
async fn completed_states_flow_all_the_way_through_the_graph() {
    let a = Arc::new(Adapters::default());
    let p = ContractBuildVerifier::new(a.options())
        .unwrap()
        .verification_pipe;
    let ctx = p.context();
    let result = p.run_with(&ctx, strict(EMPTY)).await.unwrap();
    assert_eq!(result.status(), Status::NotApplicable);
    assert_eq!(a.calls(), ["target"]);
    let stage = get_required_build_verification_step_output::<ExecuteContractBuildOutput>(
        &ctx,
        EXECUTE_CONTRACT_BUILD_STEP_ID,
    )
    .unwrap();
    assert!(stage.is_complete());
    assert_eq!(stage.evidence(), result.evidence());
}

#[tokio::test]
async fn replace_one_native_convee_step_with_a_typed_plugin() {
    let mut p = pipe();
    let stage =
        create_resolve_source_archive_step().with_plugin(plugin().named("mark").edit_output(
            |value: &mut ResolveSourceArchiveOutput| {
                data_mut(value).source.evidence.requested_locator = Some("observed".into());
            },
        ));
    p.steps.resolve_source_archive = VerificationStep::new(stage);
    let ctx = p.context();
    let result = p.run_with(&ctx, request()).await.unwrap();
    assert_eq!(result.status(), Status::Verified);
    let state = get_required_build_verification_step_output::<ResolveSourceArchiveOutput>(
        &ctx,
        RESOLVE_SOURCE_ARCHIVE_STEP_ID,
    )
    .unwrap();
    assert_eq!(
        data(&state).source.evidence.requested_locator.as_deref(),
        Some("observed")
    );
}

#[tokio::test]
async fn invalid_wasm_identity_survives_convee() {
    let error = pipe().run(strict([42])).await.unwrap_err();
    assert!(error.is(BLDV_003));
    assert!(error.data().unwrap()["evidence"]["target"].is_object());
}

#[test]
fn required_limits_are_checked_before_any_stage_is_built() {
    let mut d = (*deps()).clone();
    d.runtime.limits.max_redirects = 0;
    assert!(
        create_build_verification_pipeline(d)
            .err()
            .unwrap()
            .is(BLDV_000)
    );
}

#[tokio::test]
async fn conflicting_native_step_ids_fail_graph_validation() {
    let mut p = pipe();
    p.steps.resolve_build_image = VerificationStep::new(
        create_resolve_build_image_step().named(RESOLVE_SOURCE_ARCHIVE_STEP_ID),
    );
    let error = p.run(request()).await.unwrap_err();
    assert!(error.is(BLDV_075));
}
