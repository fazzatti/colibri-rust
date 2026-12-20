# stellar_colibri_verify::steps

[API reference](../README.md) · [Customize the verification pipeline](../../guides/stages.md)

Stable, independently composable Convee process steps.

## On this page

**Function** [`create_compare_contract_wasm_step`](#function-create_compare_contract_wasm_step) · [`create_execute_contract_build_step`](#function-create_execute_contract_build_step) · [`create_parse_contract_metadata_step`](#function-create_parse_contract_metadata_step) · [`create_resolve_build_image_step`](#function-create_resolve_build_image_step) · [`create_resolve_source_archive_step`](#function-create_resolve_source_archive_step) · [`create_resolve_verification_target_step`](#function-create_resolve_verification_target_step) · [`create_select_build_artifact_step`](#function-create_select_build_artifact_step) · [`create_validate_build_recipe_step`](#function-create_validate_build_recipe_step)

**Constant** [`COMPARE_CONTRACT_WASM_STEP_ID`](#constant-compare_contract_wasm_step_id) · [`EXECUTE_CONTRACT_BUILD_STEP_ID`](#constant-execute_contract_build_step_id) · [`PARSE_CONTRACT_METADATA_STEP_ID`](#constant-parse_contract_metadata_step_id) · [`RESOLVE_BUILD_IMAGE_STEP_ID`](#constant-resolve_build_image_step_id) · [`RESOLVE_SOURCE_ARCHIVE_STEP_ID`](#constant-resolve_source_archive_step_id) · [`RESOLVE_VERIFICATION_TARGET_STEP_ID`](#constant-resolve_verification_target_step_id) · [`SELECT_BUILD_ARTIFACT_STEP_ID`](#constant-select_build_artifact_step_id) · [`VALIDATE_BUILD_RECIPE_STEP_ID`](#constant-validate_build_recipe_step_id)

**Import** [`NamedStep`](#import-namedstep)

## Constant COMPARE_CONTRACT_WASM_STEP_ID

Identifier for comparison and report completion.

`pub const COMPARE_CONTRACT_WASM_STEP_ID: &str = "compare-contract-wasm";` · [Source](../../../stellar-colibri-verify/src/steps.rs#L63)

## Function create_compare_contract_wasm_step

A standalone `compare_contract_wasm` step with its stable pipeline ID.

`pub fn create_compare_contract_wasm_step() -> NamedStep<CompareContractWasmInput, CompareContractWasmOutput>` · [Source](../../../stellar-colibri-verify/src/steps.rs#L65)

## Function create_execute_contract_build_step

A standalone `execute_contract_build` step with its stable pipeline ID.

`pub fn create_execute_contract_build_step() -> NamedStep<ExecuteContractBuildInput, ExecuteContractBuildOutput>` · [Source](../../../stellar-colibri-verify/src/steps.rs#L49)

## Function create_parse_contract_metadata_step

A standalone `parse_contract_metadata` step with its stable pipeline ID.

`pub fn create_parse_contract_metadata_step() -> NamedStep<ParseContractMetadataInput, ParseContractMetadataOutput>` · [Source](../../../stellar-colibri-verify/src/steps.rs#L17)

## Function create_resolve_build_image_step

A standalone `resolve_build_image` step with its stable pipeline ID.

`pub fn create_resolve_build_image_step() -> NamedStep<ResolveBuildImageInput, ResolveBuildImageOutput>` · [Source](../../../stellar-colibri-verify/src/steps.rs#L41)

## Function create_resolve_source_archive_step

A standalone `resolve_source_archive` step with its stable pipeline ID.

`pub fn create_resolve_source_archive_step() -> NamedStep<ResolveSourceArchiveInput, ResolveSourceArchiveOutput>` · [Source](../../../stellar-colibri-verify/src/steps.rs#L33)

## Function create_resolve_verification_target_step

A standalone `resolve_verification_target` step with its stable pipeline ID.

`pub fn create_resolve_verification_target_step() -> NamedStep<ResolveVerificationTargetInput, ResolveVerificationTargetOutput>` · [Source](../../../stellar-colibri-verify/src/steps.rs#L9)

## Function create_select_build_artifact_step

A standalone `select_build_artifact` step with its stable pipeline ID.

`pub fn create_select_build_artifact_step() -> NamedStep<SelectBuildArtifactInput, SelectBuildArtifactOutput>` · [Source](../../../stellar-colibri-verify/src/steps.rs#L57)

## Function create_validate_build_recipe_step

A standalone `validate_build_recipe` step with its stable pipeline ID.

`pub fn create_validate_build_recipe_step() -> NamedStep<ValidateBuildRecipeInput, ValidateBuildRecipeOutput>` · [Source](../../../stellar-colibri-verify/src/steps.rs#L25)

## Constant EXECUTE_CONTRACT_BUILD_STEP_ID

Identifier for workspace preparation and build execution.

`pub const EXECUTE_CONTRACT_BUILD_STEP_ID: &str = "execute-contract-build";` · [Source](../../../stellar-colibri-verify/src/steps.rs#L47)

## Import NamedStep

Re-export of [`stellar_colibri::steps::NamedStep`](../runtime/steps.md#type-alias-namedstep). Both import paths refer to the same definition. [Import](../../../stellar-colibri-verify/src/steps.rs#L4)

## Constant PARSE_CONTRACT_METADATA_STEP_ID

Identifier for extracting Wasm metadata.

`pub const PARSE_CONTRACT_METADATA_STEP_ID: &str = "parse-contract-metadata";` · [Source](../../../stellar-colibri-verify/src/steps.rs#L15)

## Constant RESOLVE_BUILD_IMAGE_STEP_ID

Identifier for resolving the builder image.

`pub const RESOLVE_BUILD_IMAGE_STEP_ID: &str = "resolve-build-image";` · [Source](../../../stellar-colibri-verify/src/steps.rs#L39)

## Constant RESOLVE_SOURCE_ARCHIVE_STEP_ID

Identifier for source retrieval.

`pub const RESOLVE_SOURCE_ARCHIVE_STEP_ID: &str = "resolve-source-archive";` · [Source](../../../stellar-colibri-verify/src/steps.rs#L31)

## Constant RESOLVE_VERIFICATION_TARGET_STEP_ID

Identifier for resolving target bytes and ledger observations.

`pub const RESOLVE_VERIFICATION_TARGET_STEP_ID: &str = "resolve-verification-target";` · [Source](../../../stellar-colibri-verify/src/steps.rs#L7)

## Constant SELECT_BUILD_ARTIFACT_STEP_ID

Identifier for selecting a single artifact.

`pub const SELECT_BUILD_ARTIFACT_STEP_ID: &str = "select-build-artifact";` · [Source](../../../stellar-colibri-verify/src/steps.rs#L55)

## Constant VALIDATE_BUILD_RECIPE_STEP_ID

Identifier for recipe parsing and policy checks.

`pub const VALIDATE_BUILD_RECIPE_STEP_ID: &str = "validate-build-recipe";` · [Source](../../../stellar-colibri-verify/src/steps.rs#L23)
