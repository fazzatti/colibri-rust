# stellar_colibri_verify::pipelines

[API reference](../README.md) · [Customize the verification pipeline](../../guides/stages.md)

A typed, replaceable Convee chain. Replace a step with a decorated definition, or register a plugin by the stable process or connector ID.

## Modules

| Module | Purpose |
| --- | --- |
| [`connectors`](pipelines-connectors.md) | Typed adapters between the eight verification processes. |

## On this page

**Type alias** [`BuildVerificationChannel`](#type-alias-buildverificationchannel) · [`BuildVerificationContext`](#type-alias-buildverificationcontext) · [`BuildVerificationPipelineInput`](#type-alias-buildverificationpipelineinput)

**Struct** [`BuildVerificationPipeline`](#struct-buildverificationpipeline) · [`BuildVerificationRuntime`](#struct-buildverificationruntime) · [`BuildVerificationSteps`](#struct-buildverificationsteps) · [`VerificationStep`](#struct-verificationstep)

**Trait** [`BuildVerificationPipelinePlugin`](#trait-buildverificationpipelineplugin)

**Function** [`create_build_verification_pipeline`](#function-create_build_verification_pipeline)

**Constant** [`BUILD_VERIFICATION_PIPELINE_ID`](#constant-build_verification_pipeline_id)

## Re-exports

| Also available here | Definition |
| --- | --- |
| `ARTIFACT_TO_COMPARISON_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::ARTIFACT_TO_COMPARISON_CONNECTOR_ID`](pipelines-connectors.md#constant-artifact_to_comparison_connector_id) |
| `build_verification_artifact_to_comparison` | [`stellar_colibri_verify::pipelines::connectors::build_verification_artifact_to_comparison`](pipelines-connectors.md#function-build_verification_artifact_to_comparison) |
| `build_verification_execution_to_artifact` | [`stellar_colibri_verify::pipelines::connectors::build_verification_execution_to_artifact`](pipelines-connectors.md#function-build_verification_execution_to_artifact) |
| `build_verification_image_to_execution` | [`stellar_colibri_verify::pipelines::connectors::build_verification_image_to_execution`](pipelines-connectors.md#function-build_verification_image_to_execution) |
| `build_verification_input_to_resolve_target` | [`stellar_colibri_verify::pipelines::connectors::build_verification_input_to_resolve_target`](pipelines-connectors.md#function-build_verification_input_to_resolve_target) |
| `build_verification_metadata_to_recipe` | [`stellar_colibri_verify::pipelines::connectors::build_verification_metadata_to_recipe`](pipelines-connectors.md#function-build_verification_metadata_to_recipe) |
| `build_verification_recipe_to_source` | [`stellar_colibri_verify::pipelines::connectors::build_verification_recipe_to_source`](pipelines-connectors.md#function-build_verification_recipe_to_source) |
| `build_verification_source_to_image` | [`stellar_colibri_verify::pipelines::connectors::build_verification_source_to_image`](pipelines-connectors.md#function-build_verification_source_to_image) |
| `build_verification_target_to_metadata` | [`stellar_colibri_verify::pipelines::connectors::build_verification_target_to_metadata`](pipelines-connectors.md#function-build_verification_target_to_metadata) |
| `EXECUTION_TO_ARTIFACT_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::EXECUTION_TO_ARTIFACT_CONNECTOR_ID`](pipelines-connectors.md#constant-execution_to_artifact_connector_id) |
| `get_required_build_verification_step_output` | [`stellar_colibri_verify::pipelines::connectors::get_required_build_verification_step_output`](pipelines-connectors.md#function-get_required_build_verification_step_output) |
| `IMAGE_TO_EXECUTION_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::IMAGE_TO_EXECUTION_CONNECTOR_ID`](pipelines-connectors.md#constant-image_to_execution_connector_id) |
| `INPUT_TO_RESOLVE_TARGET_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::INPUT_TO_RESOLVE_TARGET_CONNECTOR_ID`](pipelines-connectors.md#constant-input_to_resolve_target_connector_id) |
| `METADATA_TO_RECIPE_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::METADATA_TO_RECIPE_CONNECTOR_ID`](pipelines-connectors.md#constant-metadata_to_recipe_connector_id) |
| `RECIPE_TO_SOURCE_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::RECIPE_TO_SOURCE_CONNECTOR_ID`](pipelines-connectors.md#constant-recipe_to_source_connector_id) |
| `SOURCE_TO_IMAGE_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::SOURCE_TO_IMAGE_CONNECTOR_ID`](pipelines-connectors.md#constant-source_to_image_connector_id) |
| `TARGET_TO_METADATA_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::TARGET_TO_METADATA_CONNECTOR_ID`](pipelines-connectors.md#constant-target_to_metadata_connector_id) |
| `VerificationConnector` | [`stellar_colibri_verify::pipelines::connectors::VerificationConnector`](pipelines-connectors.md#type-alias-verificationconnector) |

## Constant BUILD_VERIFICATION_PIPELINE_ID

Root graph identifier accepted by pipeline plugins.

`pub const BUILD_VERIFICATION_PIPELINE_ID: &str = "BuildVerificationPipeline";` · [Source](../../../stellar-colibri-verify/src/pipelines/mod.rs#L25)

## Type alias BuildVerificationChannel

Native input and output hooks contribute independent Convee error alternatives.

`pub type BuildVerificationChannel<T> = Either<ColibriError, Either<ColibriError, T>>;` · [Source](../../../stellar-colibri-verify/src/pipelines/mod.rs#L22)

## Type alias BuildVerificationContext

Per-execution Convee context containing step inputs, outputs and shared state.

`pub type BuildVerificationContext = Context<BuildVerificationRuntime>;` · [Source](../../../stellar-colibri-verify/src/pipelines/hook.rs#L3)

## Struct BuildVerificationPipeline

Customizable sequence for resolving, building and comparing a contract.

`pub struct BuildVerificationPipeline` · [Source](../../../stellar-colibri-verify/src/pipelines/mod.rs#L31)

| Public field | Behavior |
| --- | --- |
| [`steps: BuildVerificationSteps`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L33) | Public typed steps that callers can decorate or replace. |

| Method | Behavior |
| --- | --- |
| [`pub fn id(&self) -> &'static str`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L52) | Return the root identifier for step inspection and plugin targeting. |
| [`pub fn dependencies(&self) -> &Arc<BuildVerificationPipelineDependencies>`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L56) | Borrow the graph's shared dependencies. |
| [`pub fn context(&self) -> BuildVerificationContext`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L60) | Create a fresh context with the current plugin registrations. |
| [`pub fn graph(&self) -> Step<Pipe<BuildVerificationSteps>>`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L64) | Return the underlying typed graph for direct Convee inspection. |
| [`pub fn validate(&self) -> Result<()>`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L68) | Validate step identity and structure before execution. |
| [`pub fn plugins(&self) -> impl Iterator<Item = &dyn BuildVerificationPipelinePlugin>`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L72) | Iterate through registered hooks in execution order. |
| [`pub fn add_plugin(&mut self, plugin: Arc<dyn BuildVerificationPipelinePlugin>) -> Result<()>`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L76) | Register a uniquely named hook on an existing graph node. |
| [`pub fn with_plugin(&self, plugin: impl BuildVerificationPipelinePlugin + 'static) -> Result<Self>`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L93) | Clone the pipeline and register one additional hook on the clone. |
| [`pub fn remove_plugin(&mut self, id: &str)`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L102) | Unregister any hook with this name from future contexts. |
| [`pub fn convee(&self) -> Step<impl Process<BuildVerificationRuntime, Input = BuildVerificationPipelineInput, Output = ContractBuildVerificationResult, Mode = Async, BodyError = ColibriError, Error = BuildVerificationChannel<ColibriError>, Gates = BuildVerificationChannel<Infallible>> + use<>>`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L106) | Expose the graph as an executable Convee step with root hooks installed. |
| [`pub async fn run_with(&self, ctx: &BuildVerificationContext, input: BuildVerificationPipelineInput) -> Outcome<ContractBuildVerificationResult, ColibriError>`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L123) | Execute in a caller-owned context and retain Convee error information. |
| [`pub async fn run(&self, input: BuildVerificationPipelineInput) -> Result<ContractBuildVerificationResult>`](../../../stellar-colibri-verify/src/pipelines/mod.rs#L134) | Validate and run in a fresh context, returning domain errors directly. |

## Type alias BuildVerificationPipelineInput

Request type accepted by the verification graph.

`pub type BuildVerificationPipelineInput = ContractBuildVerificationInput;` · [Source](../../../stellar-colibri-verify/src/pipelines/mod.rs#L27)

## Trait BuildVerificationPipelinePlugin

Shared registrations can inspect or adjust a typed payload via `downcast_mut`. For static input and output types, decorate a `steps::create_*_step` directly with a native Convee plugin instead.

`pub trait BuildVerificationPipelinePlugin: Send + Sync` · [Source](../../../stellar-colibri-verify/src/pipelines/hook.rs#L16)

| Method | Behavior |
| --- | --- |
| [`fn id(&self) -> &str`](../../../stellar-colibri-verify/src/pipelines/hook.rs#L18) | Unique registration name within the pipeline. |
| [`fn target(&self) -> &str`](../../../stellar-colibri-verify/src/pipelines/hook.rs#L20) | Graph or step ID on which to run this hook. |
| [`async fn on_input(&self, _: &mut (dyn Any + Send + Sync), _: &BuildVerificationContext) -> Result<()>`](../../../stellar-colibri-verify/src/pipelines/hook.rs#L22) | Inspect or mutate the selected step's input before execution. |
| [`async fn on_output(&self, _: &mut (dyn Any + Send + Sync), _: &BuildVerificationContext) -> Result<()>`](../../../stellar-colibri-verify/src/pipelines/hook.rs#L30) | Inspect or mutate the selected step's output before forwarding it. |
| [`async fn on_error(&self, _: &ConveeError<ColibriError>, _: &BuildVerificationContext)`](../../../stellar-colibri-verify/src/pipelines/hook.rs#L38) | Observe a failed execution without replacing its error. |
| [`async fn finally(&self, _: &BuildVerificationContext) -> Result<()>`](../../../stellar-colibri-verify/src/pipelines/hook.rs#L40) | Perform final cleanup, including after a failed invocation. |

## Struct BuildVerificationRuntime

Adapters and hooks bound to a verification run.

`pub struct BuildVerificationRuntime` · [Source](../../../stellar-colibri-verify/src/pipelines/hook.rs#L6)

| Public field | Behavior |
| --- | --- |
| [`dependencies: Arc<BuildVerificationPipelineDependencies>`](../../../stellar-colibri-verify/src/pipelines/hook.rs#L8) | Shared provider and policy configuration for the current verification. |

## Struct BuildVerificationSteps

Replaceable Convee steps and connectors in execution order.

`pub struct BuildVerificationSteps` · [Source](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108)

[Default implementation](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) selects the standard steps and connectors for this pipeline.

| Public field | Behavior |
| --- | --- |
| [`artifact_to_comparison: VerificationStep<SelectBuildArtifactOutput, CompareContractWasmInput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Bind the target and the chosen build artifact for comparison. |
| [`compare_contract_wasm: VerificationStep<CompareContractWasmInput, CompareContractWasmOutput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Compare the modules and finalize the evidence. |
| [`execute_contract_build: VerificationStep<ExecuteContractBuildInput, ExecuteContractBuildOutput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Prepare a workspace, execute the build and collect artifacts. |
| [`execution_to_artifact: VerificationStep<ExecuteContractBuildOutput, SelectBuildArtifactInput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Pass changed Wasm modules to the selector. |
| [`image_to_execution: VerificationStep<ResolveBuildImageOutput, ExecuteContractBuildInput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Combine the resolved builder, source and runtime for execution. |
| [`input: VerificationStep<BuildVerificationPipelineInput, ResolveVerificationTargetInput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Pair the original request with execution dependencies. |
| [`metadata_to_recipe: VerificationStep<ParseContractMetadataOutput, ValidateBuildRecipeInput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Provide parsed metadata to the recipe validator. |
| [`parse_contract_metadata: VerificationStep<ParseContractMetadataInput, ParseContractMetadataOutput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Read build metadata from the target. |
| [`recipe_to_source: VerificationStep<ValidateBuildRecipeOutput, ResolveSourceArchiveInput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Pass the approved source request to its provider. |
| [`resolve_build_image: VerificationStep<ResolveBuildImageInput, ResolveBuildImageOutput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Resolve and approve the builder image. |
| [`resolve_source_archive: VerificationStep<ResolveSourceArchiveInput, ResolveSourceArchiveOutput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Load the requested source with provenance. |
| [`resolve_verification_target: VerificationStep<ResolveVerificationTargetInput, ResolveVerificationTargetOutput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Resolve a deployed target or record the supplied module. |
| [`select_build_artifact: VerificationStep<SelectBuildArtifactInput, SelectBuildArtifactOutput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Choose the unique matching package and profile. |
| [`source_to_image: VerificationStep<ResolveSourceArchiveOutput, ResolveBuildImageInput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Supply the builder reference and source evidence for image resolution. |
| [`target_to_metadata: VerificationStep<ResolveVerificationTargetOutput, ParseContractMetadataInput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Provide the resolved target to the metadata reader. |
| [`validate_build_recipe: VerificationStep<ValidateBuildRecipeInput, ValidateBuildRecipeOutput>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L108) | Parse and approve the build recipe. |

## Function create_build_verification_pipeline

Assemble the default graph over a resolved set of dependencies.

`pub fn create_build_verification_pipeline(dependencies: BuildVerificationPipelineDependencies) -> Result<BuildVerificationPipeline>` · [Source](../../../stellar-colibri-verify/src/pipelines/mod.rs#L37)

## Struct VerificationStep

Replaceable Convee step with fixed input and output types.

`pub struct VerificationStep<I, O>` · [Source](../../../stellar-colibri-verify/src/pipelines/chain.rs#L7)

| Method | Behavior |
| --- | --- |
| [`pub fn new<D>(step: Step<D>) -> Self where D: Process<BuildVerificationRuntime, Input = I, Output = O, Mode = Async>, D::Error: StepError`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L15) | Preserve the step's identity and convert its errors to the verifier's domain. |
| [`pub fn id(&self) -> &str`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L32) | Return the step identifier used in the graph and execution context. |
| [`pub fn run_with(&self, ctx: &BuildVerificationContext, input: I) -> BoxFuture<'static, Outcome<O, ColibriError>>`](../../../stellar-colibri-verify/src/pipelines/chain.rs#L36) | Execute the underlying step using an existing verification context. |
