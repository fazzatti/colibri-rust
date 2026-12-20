use super::*;
use convee::{async_step_with, step::Contextual};

/// Asynchronous Convee adapter between verification stages.
pub type VerificationConnector<I, O> =
    Step<Contextual<I, O, ColibriError, BuildVerificationRuntime, Async>>;
/// Clone a typed predecessor output from the context or report the missing step ID.
pub fn get_required_build_verification_step_output<T: Data>(
    ctx: &BuildVerificationContext,
    id: &str,
) -> Result<T> {
    ctx.get(id)
        .and_then(|s| s.output::<T>().cloned())
        .ok_or_else(|| BLDV_094.data(json!({"stepId":id})))
}
/// Identifier for the initial request adapter.
pub const INPUT_TO_RESOLVE_TARGET_CONNECTOR_ID: &str = "build-verification-input-to-resolve-target";
/// Wrap the caller's request and shared dependencies for target resolution.
pub fn build_verification_input_to_resolve_target()
-> VerificationConnector<BuildVerificationPipelineInput, ResolveVerificationTargetInput> {
    async_step_with(|request, ctx: BuildVerificationContext| async move {
        Ok(VerificationProcessInput::new(
            ctx.state().dependencies.clone(),
            Arc::new(request),
        ))
    })
    .named(INPUT_TO_RESOLVE_TARGET_CONNECTOR_ID)
}
macro_rules! connector {
    ($f:ident,$id:ident,$name:literal,$prior:ident,$input:ty,$output:ty) => {
        #[doc = concat!("Graph ID for `", stringify!($f), "`.")]
        pub const $id: &str = $name;
        #[doc = concat!("Pair the recorded `", stringify!($input), "` with the run’s adapters as `", stringify!($output), "`.")]
        pub fn $f() -> VerificationConnector<$input, $output> {
            async_step_with(|_, ctx: BuildVerificationContext| async move {
                get_required_build_verification_step_output::<$input>(&ctx, $prior)
                    .map(|v| VerificationProcessInput::new(ctx.state().dependencies.clone(), v))
            })
            .named($id)
        }
    };
}
connector!(
    build_verification_target_to_metadata,
    TARGET_TO_METADATA_CONNECTOR_ID,
    "build-verification-target-to-metadata",
    RESOLVE_VERIFICATION_TARGET_STEP_ID,
    ResolveVerificationTargetOutput,
    ParseContractMetadataInput
);
connector!(
    build_verification_metadata_to_recipe,
    METADATA_TO_RECIPE_CONNECTOR_ID,
    "build-verification-metadata-to-recipe",
    PARSE_CONTRACT_METADATA_STEP_ID,
    ParseContractMetadataOutput,
    ValidateBuildRecipeInput
);
connector!(
    build_verification_recipe_to_source,
    RECIPE_TO_SOURCE_CONNECTOR_ID,
    "build-verification-recipe-to-source",
    VALIDATE_BUILD_RECIPE_STEP_ID,
    ValidateBuildRecipeOutput,
    ResolveSourceArchiveInput
);
connector!(
    build_verification_source_to_image,
    SOURCE_TO_IMAGE_CONNECTOR_ID,
    "build-verification-source-to-image",
    RESOLVE_SOURCE_ARCHIVE_STEP_ID,
    ResolveSourceArchiveOutput,
    ResolveBuildImageInput
);
connector!(
    build_verification_image_to_execution,
    IMAGE_TO_EXECUTION_CONNECTOR_ID,
    "build-verification-image-to-execution",
    RESOLVE_BUILD_IMAGE_STEP_ID,
    ResolveBuildImageOutput,
    ExecuteContractBuildInput
);
connector!(
    build_verification_execution_to_artifact,
    EXECUTION_TO_ARTIFACT_CONNECTOR_ID,
    "build-verification-execution-to-artifact",
    EXECUTE_CONTRACT_BUILD_STEP_ID,
    ExecuteContractBuildOutput,
    SelectBuildArtifactInput
);
connector!(
    build_verification_artifact_to_comparison,
    ARTIFACT_TO_COMPARISON_CONNECTOR_ID,
    "build-verification-artifact-to-comparison",
    SELECT_BUILD_ARTIFACT_STEP_ID,
    SelectBuildArtifactOutput,
    CompareContractWasmInput
);
