# stellar_colibri_verify::pipelines::connectors

[API reference](../README.md) · [Customize the verification pipeline](../../guides/stages.md)

Typed adapters between the eight verification processes.

## On this page

**Type alias** [`VerificationConnector`](#type-alias-verificationconnector)

**Function** [`build_verification_artifact_to_comparison`](#function-build_verification_artifact_to_comparison) · [`build_verification_execution_to_artifact`](#function-build_verification_execution_to_artifact) · [`build_verification_image_to_execution`](#function-build_verification_image_to_execution) · [`build_verification_input_to_resolve_target`](#function-build_verification_input_to_resolve_target) · [`build_verification_metadata_to_recipe`](#function-build_verification_metadata_to_recipe) · [`build_verification_recipe_to_source`](#function-build_verification_recipe_to_source) · [`build_verification_source_to_image`](#function-build_verification_source_to_image) · [`build_verification_target_to_metadata`](#function-build_verification_target_to_metadata) · [`get_required_build_verification_step_output`](#function-get_required_build_verification_step_output)

**Constant** [`ARTIFACT_TO_COMPARISON_CONNECTOR_ID`](#constant-artifact_to_comparison_connector_id) · [`EXECUTION_TO_ARTIFACT_CONNECTOR_ID`](#constant-execution_to_artifact_connector_id) · [`IMAGE_TO_EXECUTION_CONNECTOR_ID`](#constant-image_to_execution_connector_id) · [`INPUT_TO_RESOLVE_TARGET_CONNECTOR_ID`](#constant-input_to_resolve_target_connector_id) · [`METADATA_TO_RECIPE_CONNECTOR_ID`](#constant-metadata_to_recipe_connector_id) · [`RECIPE_TO_SOURCE_CONNECTOR_ID`](#constant-recipe_to_source_connector_id) · [`SOURCE_TO_IMAGE_CONNECTOR_ID`](#constant-source_to_image_connector_id) · [`TARGET_TO_METADATA_CONNECTOR_ID`](#constant-target_to_metadata_connector_id)

## Constant ARTIFACT_TO_COMPARISON_CONNECTOR_ID

Graph ID for `build_verification_artifact_to_comparison`.

`pub const ARTIFACT_TO_COMPARISON_CONNECTOR_ID: &str = "build-verification-artifact-to-comparison";` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L91)

## Function build_verification_artifact_to_comparison

Pair the recorded `SelectBuildArtifactOutput` with the run’s adapters as `CompareContractWasmInput`.

`pub fn build_verification_artifact_to_comparison() -> VerificationConnector<SelectBuildArtifactOutput, CompareContractWasmInput>` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L91)

## Function build_verification_execution_to_artifact

Pair the recorded `ExecuteContractBuildOutput` with the run’s adapters as `SelectBuildArtifactInput`.

`pub fn build_verification_execution_to_artifact() -> VerificationConnector<ExecuteContractBuildOutput, SelectBuildArtifactInput>` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L83)

## Function build_verification_image_to_execution

Pair the recorded `ResolveBuildImageOutput` with the run’s adapters as `ExecuteContractBuildInput`.

`pub fn build_verification_image_to_execution() -> VerificationConnector<ResolveBuildImageOutput, ExecuteContractBuildInput>` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L75)

## Function build_verification_input_to_resolve_target

Wrap the caller's request and shared dependencies for target resolution.

`pub fn build_verification_input_to_resolve_target() -> VerificationConnector<BuildVerificationPipelineInput, ResolveVerificationTargetInput>` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L19)

## Function build_verification_metadata_to_recipe

Pair the recorded `ParseContractMetadataOutput` with the run’s adapters as `ValidateBuildRecipeInput`.

`pub fn build_verification_metadata_to_recipe() -> VerificationConnector<ParseContractMetadataOutput, ValidateBuildRecipeInput>` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L51)

## Function build_verification_recipe_to_source

Pair the recorded `ValidateBuildRecipeOutput` with the run’s adapters as `ResolveSourceArchiveInput`.

`pub fn build_verification_recipe_to_source() -> VerificationConnector<ValidateBuildRecipeOutput, ResolveSourceArchiveInput>` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L59)

## Function build_verification_source_to_image

Pair the recorded `ResolveSourceArchiveOutput` with the run’s adapters as `ResolveBuildImageInput`.

`pub fn build_verification_source_to_image() -> VerificationConnector<ResolveSourceArchiveOutput, ResolveBuildImageInput>` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L67)

## Function build_verification_target_to_metadata

Pair the recorded `ResolveVerificationTargetOutput` with the run’s adapters as `ParseContractMetadataInput`.

`pub fn build_verification_target_to_metadata() -> VerificationConnector<ResolveVerificationTargetOutput, ParseContractMetadataInput>` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L43)

## Constant EXECUTION_TO_ARTIFACT_CONNECTOR_ID

Graph ID for `build_verification_execution_to_artifact`.

`pub const EXECUTION_TO_ARTIFACT_CONNECTOR_ID: &str = "build-verification-execution-to-artifact";` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L83)

## Function get_required_build_verification_step_output

Clone a typed predecessor output from the context or report the missing step ID.

`pub fn get_required_build_verification_step_output<T: Data>(ctx: &BuildVerificationContext, id: &str) -> Result<T>` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L8)

## Constant IMAGE_TO_EXECUTION_CONNECTOR_ID

Graph ID for `build_verification_image_to_execution`.

`pub const IMAGE_TO_EXECUTION_CONNECTOR_ID: &str = "build-verification-image-to-execution";` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L75)

## Constant INPUT_TO_RESOLVE_TARGET_CONNECTOR_ID

Identifier for the initial request adapter.

`pub const INPUT_TO_RESOLVE_TARGET_CONNECTOR_ID: &str = "build-verification-input-to-resolve-target";` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L17)

## Constant METADATA_TO_RECIPE_CONNECTOR_ID

Graph ID for `build_verification_metadata_to_recipe`.

`pub const METADATA_TO_RECIPE_CONNECTOR_ID: &str = "build-verification-metadata-to-recipe";` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L51)

## Constant RECIPE_TO_SOURCE_CONNECTOR_ID

Graph ID for `build_verification_recipe_to_source`.

`pub const RECIPE_TO_SOURCE_CONNECTOR_ID: &str = "build-verification-recipe-to-source";` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L59)

## Constant SOURCE_TO_IMAGE_CONNECTOR_ID

Graph ID for `build_verification_source_to_image`.

`pub const SOURCE_TO_IMAGE_CONNECTOR_ID: &str = "build-verification-source-to-image";` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L67)

## Constant TARGET_TO_METADATA_CONNECTOR_ID

Graph ID for `build_verification_target_to_metadata`.

`pub const TARGET_TO_METADATA_CONNECTOR_ID: &str = "build-verification-target-to-metadata";` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L43)

## Type alias VerificationConnector

Asynchronous Convee adapter between verification stages.

`pub type VerificationConnector<I, O> = Step<Contextual<I, O, ColibriError, BuildVerificationRuntime, Async>>;` · [Source](../../../stellar-colibri-verify/src/pipelines/connectors.rs#L5)
