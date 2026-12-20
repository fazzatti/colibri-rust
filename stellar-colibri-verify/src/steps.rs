//! Stable, independently composable Convee process steps.
use super::*;
use convee::async_step;
pub use stellar_colibri::steps::NamedStep;

/// Identifier for resolving target bytes and ledger observations.
pub const RESOLVE_VERIFICATION_TARGET_STEP_ID: &str = "resolve-verification-target";
/// A standalone `resolve_verification_target` step with its stable pipeline ID.
pub fn create_resolve_verification_target_step()
-> NamedStep<ResolveVerificationTargetInput, ResolveVerificationTargetOutput> {
    async_step(processes::resolve_verification_target).named(RESOLVE_VERIFICATION_TARGET_STEP_ID)
}

/// Identifier for extracting Wasm metadata.
pub const PARSE_CONTRACT_METADATA_STEP_ID: &str = "parse-contract-metadata";
/// A standalone `parse_contract_metadata` step with its stable pipeline ID.
pub fn create_parse_contract_metadata_step()
-> NamedStep<ParseContractMetadataInput, ParseContractMetadataOutput> {
    async_step(processes::parse_contract_metadata).named(PARSE_CONTRACT_METADATA_STEP_ID)
}

/// Identifier for recipe parsing and policy checks.
pub const VALIDATE_BUILD_RECIPE_STEP_ID: &str = "validate-build-recipe";
/// A standalone `validate_build_recipe` step with its stable pipeline ID.
pub fn create_validate_build_recipe_step()
-> NamedStep<ValidateBuildRecipeInput, ValidateBuildRecipeOutput> {
    async_step(processes::validate_build_recipe).named(VALIDATE_BUILD_RECIPE_STEP_ID)
}

/// Identifier for source retrieval.
pub const RESOLVE_SOURCE_ARCHIVE_STEP_ID: &str = "resolve-source-archive";
/// A standalone `resolve_source_archive` step with its stable pipeline ID.
pub fn create_resolve_source_archive_step()
-> NamedStep<ResolveSourceArchiveInput, ResolveSourceArchiveOutput> {
    async_step(processes::resolve_source_archive).named(RESOLVE_SOURCE_ARCHIVE_STEP_ID)
}

/// Identifier for resolving the builder image.
pub const RESOLVE_BUILD_IMAGE_STEP_ID: &str = "resolve-build-image";
/// A standalone `resolve_build_image` step with its stable pipeline ID.
pub fn create_resolve_build_image_step()
-> NamedStep<ResolveBuildImageInput, ResolveBuildImageOutput> {
    async_step(processes::resolve_build_image).named(RESOLVE_BUILD_IMAGE_STEP_ID)
}

/// Identifier for workspace preparation and build execution.
pub const EXECUTE_CONTRACT_BUILD_STEP_ID: &str = "execute-contract-build";
/// A standalone `execute_contract_build` step with its stable pipeline ID.
pub fn create_execute_contract_build_step()
-> NamedStep<ExecuteContractBuildInput, ExecuteContractBuildOutput> {
    async_step(processes::execute_contract_build).named(EXECUTE_CONTRACT_BUILD_STEP_ID)
}

/// Identifier for selecting a single artifact.
pub const SELECT_BUILD_ARTIFACT_STEP_ID: &str = "select-build-artifact";
/// A standalone `select_build_artifact` step with its stable pipeline ID.
pub fn create_select_build_artifact_step()
-> NamedStep<SelectBuildArtifactInput, SelectBuildArtifactOutput> {
    async_step(processes::select_build_artifact).named(SELECT_BUILD_ARTIFACT_STEP_ID)
}

/// Identifier for comparison and report completion.
pub const COMPARE_CONTRACT_WASM_STEP_ID: &str = "compare-contract-wasm";
/// A standalone `compare_contract_wasm` step with its stable pipeline ID.
pub fn create_compare_contract_wasm_step()
-> NamedStep<CompareContractWasmInput, CompareContractWasmOutput> {
    async_step(processes::compare_contract_wasm).named(COMPARE_CONTRACT_WASM_STEP_ID)
}
