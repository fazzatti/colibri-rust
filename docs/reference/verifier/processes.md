# stellar_colibri_verify::processes

[API reference](../README.md) · [Customize the verification pipeline](../../guides/stages.md)

Each verification stage is independently callable. It consumes the previous typed state and records only redacted facts. Terminal states flow through later steps without invoking providers or executing builds.

## On this page

**Type alias** [`CompareContractWasmInput`](#type-alias-comparecontractwasminput) · [`CompareContractWasmOutput`](#type-alias-comparecontractwasmoutput) · [`ExecuteContractBuildInput`](#type-alias-executecontractbuildinput) · [`ExecuteContractBuildOutput`](#type-alias-executecontractbuildoutput) · [`ParseContractMetadataInput`](#type-alias-parsecontractmetadatainput) · [`ParseContractMetadataOutput`](#type-alias-parsecontractmetadataoutput) · [`ResolveBuildImageInput`](#type-alias-resolvebuildimageinput) · [`ResolveBuildImageOutput`](#type-alias-resolvebuildimageoutput) · [`ResolveSourceArchiveInput`](#type-alias-resolvesourcearchiveinput) · [`ResolveSourceArchiveOutput`](#type-alias-resolvesourcearchiveoutput) · [`ResolveVerificationTargetInput`](#type-alias-resolveverificationtargetinput) · [`ResolveVerificationTargetOutput`](#type-alias-resolveverificationtargetoutput) · [`SelectBuildArtifactInput`](#type-alias-selectbuildartifactinput) · [`SelectBuildArtifactOutput`](#type-alias-selectbuildartifactoutput) · [`ValidateBuildRecipeInput`](#type-alias-validatebuildrecipeinput) · [`ValidateBuildRecipeOutput`](#type-alias-validatebuildrecipeoutput)

**Struct** [`ExecutedBuild`](#struct-executedbuild) · [`ParsedMetadata`](#struct-parsedmetadata) · [`ResolvedBuildImage`](#struct-resolvedbuildimage) · [`ResolvedSource`](#struct-resolvedsource) · [`SelectedBuildArtifact`](#struct-selectedbuildartifact) · [`ValidatedRecipe`](#struct-validatedrecipe) · [`VerificationProcessInput`](#struct-verificationprocessinput) · [`VerificationTargetData`](#struct-verificationtargetdata)

**Function** [`compare_contract_wasm`](#function-compare_contract_wasm) · [`execute_contract_build`](#function-execute_contract_build) · [`parse_contract_metadata`](#function-parse_contract_metadata) · [`requested_recipe`](#function-requested_recipe) · [`resolve_build_image`](#function-resolve_build_image) · [`resolve_source_archive`](#function-resolve_source_archive) · [`resolve_verification_target`](#function-resolve_verification_target) · [`select_build_artifact`](#function-select_build_artifact) · [`validate_build_recipe`](#function-validate_build_recipe)

## Function compare_contract_wasm

Compare the selected artifact with the target and finalize the verification report.

`pub async fn compare_contract_wasm(input: CompareContractWasmInput) -> Result<CompareContractWasmOutput>` · [Source](../../../stellar-colibri-verify/src/processes/compare.rs#L29)

## Type alias CompareContractWasmInput

Selected build product ready for the final comparison.

`pub type CompareContractWasmInput = VerificationProcessInput<SelectBuildArtifactOutput>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L98)

## Type alias CompareContractWasmOutput

Completed evidence and verification status.

`pub type CompareContractWasmOutput = ContractBuildVerificationResult;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L100)

## Function execute_contract_build

Extract source, run the build, collect changed artifacts and reclaim the workspace.

`pub async fn execute_contract_build(input: ExecuteContractBuildInput) -> Result<ExecuteContractBuildOutput>` · [Source](../../../stellar-colibri-verify/src/processes/execute.rs#L73)

## Type alias ExecuteContractBuildInput

Preceding `ResolvedBuildImage` and adapters for the next verification process.

`pub type ExecuteContractBuildInput = VerificationProcessInput<VerificationState<ResolvedBuildImage>>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L85)

## Type alias ExecuteContractBuildOutput

Accumulated `ExecutedBuild` or an earlier terminal result.

`pub type ExecuteContractBuildOutput = VerificationState<ExecutedBuild>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L85)

## Struct ExecutedBuild

Evidence and data added to `ResolvedBuildImage` by this stage.

`pub struct ExecutedBuild` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L85)

| Public field | Behavior |
| --- | --- |
| [`build_arguments: Vec<String>`](../../../stellar-colibri-verify/src/processes/state.rs#L85) | Arguments passed to the approved builder. |
| [`candidates: Arc<[BuildArtifactCandidate]>`](../../../stellar-colibri-verify/src/processes/state.rs#L85) | New or changed Wasm modules collected before removing the workspace. |
| [`execution: Arc<ContractBuildRunnerOutput>`](../../../stellar-colibri-verify/src/processes/state.rs#L85) | Status, output and runtime identity reported by the build runner. |
| [`prior: Arc<ResolvedBuildImage>`](../../../stellar-colibri-verify/src/processes/state.rs#L85) | Shared preceding state, available through dereferencing. |

**Conversions and other implementations**

- [`impl Deref for ExecutedBuild`](../../../stellar-colibri-verify/src/processes/state.rs#L85)

## Function parse_contract_metadata

Extract build metadata from a resolved module.

`pub async fn parse_contract_metadata(input: ParseContractMetadataInput) -> Result<ParseContractMetadataOutput>` · [Source](../../../stellar-colibri-verify/src/processes/metadata.rs#L72)

## Type alias ParseContractMetadataInput

Preceding `VerificationTargetData` and adapters for the next verification process.

`pub type ParseContractMetadataInput = VerificationProcessInput<VerificationState<VerificationTargetData>>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L65)

## Type alias ParseContractMetadataOutput

Accumulated `ParsedMetadata` or an earlier terminal result.

`pub type ParseContractMetadataOutput = VerificationState<ParsedMetadata>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L65)

## Struct ParsedMetadata

Evidence and data added to `VerificationTargetData` by this stage.

`pub struct ParsedMetadata` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L65)

| Public field | Behavior |
| --- | --- |
| [`metadata: ExtractedContractMetadata`](../../../stellar-colibri-verify/src/processes/state.rs#L65) | Parsed metadata sections from the verification target. |
| [`prior: Arc<VerificationTargetData>`](../../../stellar-colibri-verify/src/processes/state.rs#L65) | Shared preceding state, available through dereferencing. |

**Conversions and other implementations**

- [`impl Deref for ParsedMetadata`](../../../stellar-colibri-verify/src/processes/state.rs#L65)

## Function requested_recipe

Parse the recipe for the requested mode, allowing absent strict metadata.

`pub fn requested_recipe(mode: ContractBuildVerificationMode, entries: &[ContractMetadataEntry], provided: Option<&OutOfBandBuildRecipe>) -> Result<Option<ContractBuildRecipe>>` · [Source](../../../stellar-colibri-verify/src/processes/metadata.rs#L118)

## Function resolve_build_image

Check the requested container image and resolve its identity and Rust toolchain.

`pub async fn resolve_build_image(input: ResolveBuildImageInput) -> Result<ResolveBuildImageOutput>` · [Source](../../../stellar-colibri-verify/src/processes/resolve.rs#L119)

## Function resolve_source_archive

Resolve the selected source and record its provenance.

`pub async fn resolve_source_archive(input: ResolveSourceArchiveInput) -> Result<ResolveSourceArchiveOutput>` · [Source](../../../stellar-colibri-verify/src/processes/resolve.rs#L78)

## Function resolve_verification_target

Resolve the requested target, recording its origin or a terminal outcome.

`pub async fn resolve_verification_target(input: ResolveVerificationTargetInput) -> Result<ResolveVerificationTargetOutput>` · [Source](../../../stellar-colibri-verify/src/processes/metadata.rs#L3)

## Type alias ResolveBuildImageInput

Preceding `ResolvedSource` and adapters for the next verification process.

`pub type ResolveBuildImageInput = VerificationProcessInput<VerificationState<ResolvedSource>>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L77)

## Type alias ResolveBuildImageOutput

Accumulated `ResolvedBuildImage` or an earlier terminal result.

`pub type ResolveBuildImageOutput = VerificationState<ResolvedBuildImage>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L77)

## Struct ResolvedBuildImage

Evidence and data added to `ResolvedSource` by this stage.

`pub struct ResolvedBuildImage` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L77)

| Public field | Behavior |
| --- | --- |
| [`image: Arc<ContainerImageDetails>`](../../../stellar-colibri-verify/src/processes/state.rs#L77) | Manifest and origin of the approved image. |
| [`image_policy: PolicyDecision`](../../../stellar-colibri-verify/src/processes/state.rs#L77) | Image policy result for the selected builder. |
| [`prior: Arc<ResolvedSource>`](../../../stellar-colibri-verify/src/processes/state.rs#L77) | Shared preceding state, available through dereferencing. |
| [`rustup_toolchain: String`](../../../stellar-colibri-verify/src/processes/state.rs#L77) | Toolchain selected for Rustup inside the builder. |

**Conversions and other implementations**

- [`impl Deref for ResolvedBuildImage`](../../../stellar-colibri-verify/src/processes/state.rs#L77)

## Struct ResolvedSource

Evidence and data added to `ValidatedRecipe` by this stage.

`pub struct ResolvedSource` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L73)

| Public field | Behavior |
| --- | --- |
| [`prior: Arc<ValidatedRecipe>`](../../../stellar-colibri-verify/src/processes/state.rs#L73) | Shared preceding state, available through dereferencing. |
| [`source: ResolvedVerificationSource`](../../../stellar-colibri-verify/src/processes/state.rs#L73) | Downloaded archive or local source and its provenance. |

**Conversions and other implementations**

- [`impl Deref for ResolvedSource`](../../../stellar-colibri-verify/src/processes/state.rs#L73)

## Type alias ResolveSourceArchiveInput

Preceding `ValidatedRecipe` and adapters for the next verification process.

`pub type ResolveSourceArchiveInput = VerificationProcessInput<VerificationState<ValidatedRecipe>>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L73)

## Type alias ResolveSourceArchiveOutput

Accumulated `ResolvedSource` or an earlier terminal result.

`pub type ResolveSourceArchiveOutput = VerificationState<ResolvedSource>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L73)

## Type alias ResolveVerificationTargetInput

Shared caller request for the first process.

`pub type ResolveVerificationTargetInput = VerificationProcessInput<Arc<ContractBuildVerificationInput>>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L20)

## Type alias ResolveVerificationTargetOutput

Target data or a terminal outcome propagated through later stages.

`pub type ResolveVerificationTargetOutput = VerificationState<VerificationTargetData>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L33)

## Function select_build_artifact

Choose the uniquely matching artifact and record its selection.

`pub async fn select_build_artifact(input: SelectBuildArtifactInput) -> Result<SelectBuildArtifactOutput>` · [Source](../../../stellar-colibri-verify/src/processes/compare.rs#L3)

## Type alias SelectBuildArtifactInput

Preceding `ExecutedBuild` and adapters for the next verification process.

`pub type SelectBuildArtifactInput = VerificationProcessInput<VerificationState<ExecutedBuild>>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L93)

## Type alias SelectBuildArtifactOutput

Accumulated `SelectedBuildArtifact` or an earlier terminal result.

`pub type SelectBuildArtifactOutput = VerificationState<SelectedBuildArtifact>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L93)

## Struct SelectedBuildArtifact

Evidence and data added to `ExecutedBuild` by this stage.

`pub struct SelectedBuildArtifact` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L93)

| Public field | Behavior |
| --- | --- |
| [`artifact: BuildArtifactCandidate`](../../../stellar-colibri-verify/src/processes/state.rs#L93) | Unique module chosen for comparison with the target bytes. |
| [`prior: Arc<ExecutedBuild>`](../../../stellar-colibri-verify/src/processes/state.rs#L93) | Shared preceding state, available through dereferencing. |

**Conversions and other implementations**

- [`impl Deref for SelectedBuildArtifact`](../../../stellar-colibri-verify/src/processes/state.rs#L93)

## Function validate_build_recipe

Validate recipe and policy, completing early when SEP-58 metadata is absent.

`pub async fn validate_build_recipe(input: ValidateBuildRecipeInput) -> Result<ValidateBuildRecipeOutput>` · [Source](../../../stellar-colibri-verify/src/processes/metadata.rs#L199)

## Type alias ValidateBuildRecipeInput

Preceding `ParsedMetadata` and adapters for the next verification process.

`pub type ValidateBuildRecipeInput = VerificationProcessInput<VerificationState<ParsedMetadata>>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L69)

## Type alias ValidateBuildRecipeOutput

Accumulated `ValidatedRecipe` or an earlier terminal result.

`pub type ValidateBuildRecipeOutput = VerificationState<ValidatedRecipe>;` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L69)

## Struct ValidatedRecipe

Evidence and data added to `ParsedMetadata` by this stage.

`pub struct ValidatedRecipe` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L69)

| Public field | Behavior |
| --- | --- |
| [`prior: Arc<ParsedMetadata>`](../../../stellar-colibri-verify/src/processes/state.rs#L69) | Shared preceding state, available through dereferencing. |
| [`recipe: ContractBuildRecipe`](../../../stellar-colibri-verify/src/processes/state.rs#L69) | Build command and options accepted by policy. |

**Conversions and other implementations**

- [`impl Deref for ValidatedRecipe`](../../../stellar-colibri-verify/src/processes/state.rs#L69)

## Struct VerificationProcessInput

Typed verification stage input paired with its shared adapters.

`pub struct VerificationProcessInput<T>` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L4)

| Public field | Behavior |
| --- | --- |
| [`dependencies: Arc<BuildVerificationPipelineDependencies>`](../../../stellar-colibri-verify/src/processes/state.rs#L6) | Runtime adapters for this process. |
| [`state: T`](../../../stellar-colibri-verify/src/processes/state.rs#L8) | Incoming request or accumulated verification state. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(dependencies: Arc<BuildVerificationPipelineDependencies>, state: T) -> Self`](../../../stellar-colibri-verify/src/processes/state.rs#L12) | Pair the preceding state with its execution dependencies. |

## Struct VerificationTargetData

Resolved contract bytes and the request that selected them.

`pub struct VerificationTargetData` · [Source](../../../stellar-colibri-verify/src/processes/state.rs#L24)

| Public field | Behavior |
| --- | --- |
| [`request: Arc<ContractBuildVerificationInput>`](../../../stellar-colibri-verify/src/processes/state.rs#L26) | Original strict or out-of-band verification request. |
| [`wasm: Arc<[u8]>`](../../../stellar-colibri-verify/src/processes/state.rs#L28) | Target module bytes used for metadata parsing and comparison. |
| [`wasm_hash: String`](../../../stellar-colibri-verify/src/processes/state.rs#L30) | Hex SHA-256 of the resolved target. |
