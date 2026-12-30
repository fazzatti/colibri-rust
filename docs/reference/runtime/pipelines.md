# stellar_colibri::pipelines

[API reference](../README.md) · [Change a pipeline with Convee](../../guides/pipelines.md)

Named, composable transaction pipelines. Use the client shortcuts for a single call. For customization, replace a typed field in `pipeline.steps` with a decorated Convee step or use `Pipeline::with_plugin`. A fresh context isolates each call. Use `Pipeline::context` and `Pipeline::run_with` to keep a trace.

## Modules

| Module | Purpose |
| --- | --- |
| [`connectors`](pipelines-connectors.md) | Typed transformations that pass step outputs and context to the next stage. |

## On this page

**Type alias** [`ClassicTransactionInput`](#type-alias-classictransactioninput) · [`ClassicTransactionPipeline`](#type-alias-classictransactionpipeline) · [`FeeBumpPipeline`](#type-alias-feebumppipeline) · [`InvokeContractInput`](#type-alias-invokecontractinput) · [`InvokeContractPipeline`](#type-alias-invokecontractpipeline) · [`PipelineContext`](#type-alias-pipelinecontext) · [`ReadFromContractPipeline`](#type-alias-readfromcontractpipeline)

**Struct** [`ClassicSteps`](#struct-classicsteps) · [`FeeBumpSteps`](#struct-feebumpsteps) · [`InvokeSteps`](#struct-invokesteps) · [`Pipeline`](#struct-pipeline) · [`PipelineEvent`](#struct-pipelineevent) · [`PipelineState`](#struct-pipelinestate) · [`ReadFromContractInput`](#struct-readfromcontractinput) · [`ReadSteps`](#struct-readsteps) · [`Stage`](#struct-stage) · [`TransactionCleanup`](#struct-transactioncleanup) · [`TransactionConfig`](#struct-transactionconfig) · [`TransactionInput`](#struct-transactioninput)

**Enum** [`Observation`](#enum-observation)

**Trait** [`Graph`](#trait-graph) · [`PipelineObserver`](#trait-pipelineobserver) · [`StepError`](#trait-steperror) · [`TransactionPlugin`](#trait-transactionplugin)

**Function** [`domain_error`](#function-domain_error) · [`run_resources`](#function-run_resources)

**Constant** [`CLASSIC_TRANSACTION_INPUT_STEP_ID`](#constant-classic_transaction_input_step_id) · [`CLASSIC_TRANSACTION_PIPELINE_ID`](#constant-classic_transaction_pipeline_id) · [`FEE_BUMP_INPUT_STEP_ID`](#constant-fee_bump_input_step_id) · [`FEE_BUMP_PIPELINE_ID`](#constant-fee_bump_pipeline_id) · [`INVOKE_CONTRACT_INPUT_STEP_ID`](#constant-invoke_contract_input_step_id) · [`INVOKE_CONTRACT_PIPELINE_ID`](#constant-invoke_contract_pipeline_id) · [`READ_FROM_CONTRACT_PIPELINE_ID`](#constant-read_from_contract_pipeline_id)

## Constant CLASSIC_TRANSACTION_INPUT_STEP_ID

ID of the classic input stage after plugin transformation.

`pub const CLASSIC_TRANSACTION_INPUT_STEP_ID: &str = "classic-transaction-input";` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L13)

## Constant CLASSIC_TRANSACTION_PIPELINE_ID

Public name of the classic transaction graph.

`pub const CLASSIC_TRANSACTION_PIPELINE_ID: &str = "ClassicTransactionPipeline";` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L7)

## Struct ClassicSteps

Build, sign, confirm and parse a classic transaction.

`pub struct ClassicSteps` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L68)

[Default implementation](../../../stellar-colibri/src/pipelines/graphs.rs#L68) selects the standard steps and connectors for this pipeline.

| Public field | Behavior |
| --- | --- |
| [`build_to_requirements: Stage<TransactionEnvelope, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L68) | Forward the unsigned envelope for signer discovery. |
| [`build_transaction: Stage<BuildTransactionInput, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L68) | Build the unsigned transaction envelope. |
| [`envelope_signing_requirements: Stage<TransactionEnvelope, Vec<EnvelopeRequirement>>`](../../../stellar-colibri/src/pipelines/graphs.rs#L68) | Identify the accounts that must sign the current envelope. |
| [`input: Stage<TransactionInput, TransactionInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L68) | Apply transaction input plugins before building the envelope. |
| [`input_to_build: Stage<TransactionInput, BuildTransactionInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L68) | Select the source, fee, operations and sequence for the initial build. |
| [`parse_classic_transaction_outcome: Stage<Submission, ClassicOutcome>`](../../../stellar-colibri/src/pipelines/graphs.rs#L68) | Decode confirmed operation results and the fee charged. |
| [`requirements_to_sign: Stage<Vec<EnvelopeRequirement>, SignEnvelopeInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L68) | Combine signing requirements, network and available signers. |
| [`send_transaction: Stage<SendTransactionInput, Submission>`](../../../stellar-colibri/src/pipelines/graphs.rs#L68) | Apply send plugins, submit once and wait for the final result. |
| [`sign_envelope: Stage<SignEnvelopeInput, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L68) | Collect the required envelope signatures. |
| [`sign_to_send: Stage<TransactionEnvelope, SendTransactionInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L68) | Prepare a signed submission and its polling settings. |

**Conversions and other implementations**

- [`impl Graph for ClassicSteps`](../../../stellar-colibri/src/pipelines/graphs.rs#L68)

## Type alias ClassicTransactionInput

Input to the native transaction pipeline.

`pub type ClassicTransactionInput = TransactionInput;` · [Source](../../../stellar-colibri/src/pipelines/config.rs#L159)

## Type alias ClassicTransactionPipeline

Ten-stage pipeline for native operations and typed confirmation.

`pub type ClassicTransactionPipeline = Pipeline<ClassicSteps>;` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L159)

## Function domain_error

Recover a clean domain error or retain Convee’s infrastructure and cleanup context as a cause.

`pub fn domain_error(error: ConveeError<ColibriError>) -> ColibriError` · [Source](../../../stellar-colibri/src/pipelines/runtime.rs#L31)

## Constant FEE_BUMP_INPUT_STEP_ID

ID of the stage that receives the payer and signed inner transaction.

`pub const FEE_BUMP_INPUT_STEP_ID: &str = "fee-bump-input";` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L192)

## Constant FEE_BUMP_PIPELINE_ID

Public name of the outer fee-payer graph.

`pub const FEE_BUMP_PIPELINE_ID: &str = "FeeBumpPipeline";` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L190)

## Type alias FeeBumpPipeline

Six-stage graph producing a signed outer envelope without submitting it.

`pub type FeeBumpPipeline = Pipeline<FeeBumpSteps>;` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L214)

## Struct FeeBumpSteps

Wrap a signed transaction and collect signatures for the fee source.

`pub struct FeeBumpSteps` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L193)

[Default implementation](../../../stellar-colibri/src/pipelines/graphs.rs#L193) selects the standard steps and connectors for this pipeline.

| Public field | Behavior |
| --- | --- |
| [`envelope_signing_requirements: Stage<TransactionEnvelope, Vec<EnvelopeRequirement>>`](../../../stellar-colibri/src/pipelines/graphs.rs#L193) | Identify the accounts that must sign the current envelope. |
| [`input: Stage<FeeBumpInput, WrapFeeBumpInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L193) | Prepare the inner envelope and the outer fee parameters. |
| [`requirements_to_sign: Stage<Vec<EnvelopeRequirement>, SignEnvelopeInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L193) | Combine signing requirements, network and available signers. |
| [`sign_envelope: Stage<SignEnvelopeInput, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L193) | Collect the required envelope signatures. |
| [`wrap_fee_bump: Stage<WrapFeeBumpInput, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L193) | Construct the unsigned fee-bump envelope around the signed transaction. |
| [`wrap_to_requirements: Stage<TransactionEnvelope, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L193) | Forward the fee-bump envelope for outer signer discovery. |

**Conversions and other implementations**

- [`impl Graph for FeeBumpSteps`](../../../stellar-colibri/src/pipelines/graphs.rs#L193)

## Trait Graph

Typed Convee chain with per-pipeline configuration diagnostics.

`pub trait Graph: Execute<PipelineState, Error = ColibriError, Mode = Async> + Default` · [Source](../../../stellar-colibri/src/pipelines/runtime.rs#L241)

| Associated item | Behavior |
| --- | --- |
| [`const NAME: &'static str`](../../../stellar-colibri/src/pipelines/runtime.rs#L243) | Stable graph identity. |
| [`const MISSING: ErrorCode`](../../../stellar-colibri/src/pipelines/runtime.rs#L245) | Code for a missing network identity. |
| [`const NO_RPC: ErrorCode`](../../../stellar-colibri/src/pipelines/runtime.rs#L247) | Code for a missing RPC endpoint. |
| [`const UNEXPECTED: ErrorCode`](../../../stellar-colibri/src/pipelines/runtime.rs#L249) | Code used when client initialization fails. |

**Available implementations**

- [`impl Graph for ClassicSteps`](../../../stellar-colibri/src/pipelines/graphs.rs#L68)
- [`impl Graph for FeeBumpSteps`](../../../stellar-colibri/src/pipelines/graphs.rs#L193)
- [`impl Graph for InvokeSteps`](../../../stellar-colibri/src/pipelines/graphs.rs#L99)
- [`impl Graph for ReadSteps`](../../../stellar-colibri/src/pipelines/graphs.rs#L51)

## Constant INVOKE_CONTRACT_INPUT_STEP_ID

ID of the invocation input stage after plugin transformation.

`pub const INVOKE_CONTRACT_INPUT_STEP_ID: &str = "invoke-contract-input";` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L15)

## Constant INVOKE_CONTRACT_PIPELINE_ID

Public name of the signed Soroban invocation graph.

`pub const INVOKE_CONTRACT_PIPELINE_ID: &str = "InvokeContractPipeline";` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L9)

## Type alias InvokeContractInput

Input to the Soroban invocation pipeline.

`pub type InvokeContractInput = TransactionInput;` · [Source](../../../stellar-colibri/src/pipelines/config.rs#L161)

## Type alias InvokeContractPipeline

Nineteen-stage graph for simulated, authorized and confirmed invocations.

`pub type InvokeContractPipeline = Pipeline<InvokeSteps>;` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L161)

## Struct InvokeSteps

Prepare a Soroban invocation with recording and enforcement simulations.

`pub struct InvokeSteps` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L99)

[Default implementation](../../../stellar-colibri/src/pipelines/graphs.rs#L99) selects the standard steps and connectors for this pipeline.

| Public field | Behavior |
| --- | --- |
| [`assemble_for_enforcement: Stage<AssembleForEnforcementInput, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Produce a transaction suitable for enforcing simulation. |
| [`assemble_to_requirements: Stage<TransactionEnvelope, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Forward the assembled envelope for signer discovery. |
| [`assemble_transaction: Stage<AssembleTransactionInput, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Assemble the final unsigned envelope with its Soroban transaction data. |
| [`build_to_simulate: Stage<TransactionEnvelope, SimulateTransactionInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Pair the envelope with RPC access for recording simulation. |
| [`build_transaction: Stage<BuildTransactionInput, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Build the unsigned transaction envelope. |
| [`enforce_simulation: Stage<EnforceSimulationInput, Simulation>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Simulate again with authorization checks enabled. |
| [`enforce_to_assemble: Stage<Simulation, AssembleTransactionInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Combine enforced resource usage with configured fee and resource policies. |
| [`envelope_signing_requirements: Stage<TransactionEnvelope, Vec<EnvelopeRequirement>>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Identify the accounts that must sign the current envelope. |
| [`input: Stage<TransactionInput, TransactionInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Apply transaction input plugins before building the envelope. |
| [`input_to_build: Stage<TransactionInput, BuildTransactionInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Select the source, fee, operations and sequence for the initial build. |
| [`prepared_to_enforce: Stage<TransactionEnvelope, EnforceSimulationInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Supply the signed invocation and recording context for enforcement. |
| [`requirements_to_sign: Stage<Vec<EnvelopeRequirement>, SignEnvelopeInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Combine signing requirements, network and available signers. |
| [`send_transaction: Stage<SendTransactionInput, Submission>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Apply send plugins, submit once and wait for the final result. |
| [`sign_auth_entries: Stage<SignAuthEntriesInput, Vec<SorobanAuthorizationEntry>>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Sign Soroban authorization entries with the selected signers. |
| [`sign_auth_to_enforcement: Stage<Vec<SorobanAuthorizationEntry>, AssembleForEnforcementInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Attach the signed entries to the recorded invocation. |
| [`sign_envelope: Stage<SignEnvelopeInput, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Collect the required envelope signatures. |
| [`sign_to_send: Stage<TransactionEnvelope, SendTransactionInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Prepare a signed submission and its polling settings. |
| [`simulate_to_sign_auth: Stage<Simulation, SignAuthEntriesInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Prepare authorizations and their expiration rules for signing. |
| [`simulate_transaction: Stage<SimulateTransactionInput, Simulation>`](../../../stellar-colibri/src/pipelines/graphs.rs#L99) | Record resource usage and required authorizations. |

**Conversions and other implementations**

- [`impl Graph for InvokeSteps`](../../../stellar-colibri/src/pipelines/graphs.rs#L99)

## Enum Observation

Values are borrowed only while delivering a notification. Downcast them to the input or output of the corresponding public stage. Cancelled includes futures dropped by their owner.

`pub enum Observation<'a>` · [Source](../../../stellar-colibri/src/pipelines/observe.rs#L14)

| Variant and payload | Behavior |
| --- | --- |
| [`Started(&'a dyn Any)`](../../../stellar-colibri/src/pipelines/observe.rs#L16) | The stage received the supplied input. |
| [`Succeeded(&'a dyn Any)`](../../../stellar-colibri/src/pipelines/observe.rs#L18) | The stage produced the supplied output. |
| [`Failed(&'a ConveeError<ColibriError>)`](../../../stellar-colibri/src/pipelines/observe.rs#L20) | Execution failed, including any Convee cleanup evidence. |
| [`Cancelled`](../../../stellar-colibri/src/pipelines/observe.rs#L22) | The future was dropped before a result became available. |

## Struct Pipeline

Reusable typed graph with a client and ordered application hooks.

`pub struct Pipeline<G>` · [Source](../../../stellar-colibri/src/pipelines/runtime.rs#L254)

| Public field | Behavior |
| --- | --- |
| [`steps: G`](../../../stellar-colibri/src/pipelines/runtime.rs#L256) | Replaceable stages. Keep the IDs expected by later connectors. |

| Method | Behavior |
| --- | --- |
| [`pub fn observe(&mut self, observer: Arc<dyn PipelineObserver>)`](../../../stellar-colibri/src/pipelines/observe.rs#L69) | Attach to this pipeline without mutating separate copies of it. |
| [`pub fn new(client: Client) -> Self`](../../../stellar-colibri/src/pipelines/runtime.rs#L261) | Build the default stage graph using an existing client. |
| [`pub fn from_network(network: NetworkConfig) -> Result<Self>`](../../../stellar-colibri/src/pipelines/runtime.rs#L272) | Validate pipeline prerequisites and initialize the default transports. |
| [`pub fn id(&self) -> &str`](../../../stellar-colibri/src/pipelines/runtime.rs#L284) | Return the pipeline’s stable graph ID. |
| [`pub fn client(&self) -> &Client`](../../../stellar-colibri/src/pipelines/runtime.rs#L288) | Borrow the client retained by this pipeline. |
| [`pub fn plugins(&self) -> impl Iterator<Item = &dyn TransactionPlugin>`](../../../stellar-colibri/src/pipelines/runtime.rs#L292) | Iterate installed transaction plugins in order. |
| [`pub fn with_plugin(&self, plugin: impl TransactionPlugin + 'static) -> Self`](../../../stellar-colibri/src/pipelines/runtime.rs#L297) | Derive a pipeline with one additional transaction plugin. |
| [`pub fn with_shared_plugin(&self, plugin: Arc<dyn TransactionPlugin>) -> Self`](../../../stellar-colibri/src/pipelines/runtime.rs#L302) | Share a stateful plugin with a new pipeline and retain the original pipeline. |
| [`pub fn without_plugin(&self, id: &str) -> Self`](../../../stellar-colibri/src/pipelines/runtime.rs#L309) | Derive a pipeline with all plugins matching the supplied ID removed. |
| [`pub fn context(&self) -> PipelineContext`](../../../stellar-colibri/src/pipelines/runtime.rs#L315) | Use a fresh context per execution. The named connectors retain outputs. |
| [`pub fn graph(&self) -> Step<Pipe<G>>`](../../../stellar-colibri/src/pipelines/runtime.rs#L320) | Access the underlying stage chain without the outer finalizer. Use `convee` for execution with finalization. |
| [`pub fn convee(&self) -> Step<impl Process<PipelineState, Input = G::Input, Output = G::Output, Mode = Async, BodyError = ColibriError, Error = ColibriError, Gates = Infallible> + use<G>>`](../../../stellar-colibri/src/pipelines/runtime.rs#L325) | Native Convee definition including finalization. Extend it with `with_plugin`, `pipe` or `start` and supply `self.context()` at runtime. |
| [`pub async fn run_with(&self, ctx: &PipelineContext, input: G::Input) -> Outcome<G::Output, ColibriError>`](../../../stellar-colibri/src/pipelines/runtime.rs#L343) | Run against a fresh context and preserve Convee errors, cleanup failures and trace data. |
| [`pub async fn run(&self, input: G::Input) -> Result<G::Output>`](../../../stellar-colibri/src/pipelines/runtime.rs#L353) | Allocate a context, run the complete graph and return a domain-level result. |

## Type alias PipelineContext

Native Convee context retaining stage outputs and isolated plugin state.

`pub type PipelineContext = Context<PipelineState>;` · [Source](../../../stellar-colibri/src/pipelines/runtime.rs#L96)

## Struct PipelineEvent

One notification for a whole pipeline or one stage within it.

`pub struct PipelineEvent<'a>` · [Source](../../../stellar-colibri/src/pipelines/observe.rs#L26)

| Public field | Behavior |
| --- | --- |
| [`context: &'a PipelineContext`](../../../stellar-colibri/src/pipelines/observe.rs#L28) | Context shared by stages of the same execution. |
| [`stage: Option<&'a str>`](../../../stellar-colibri/src/pipelines/observe.rs#L30) | Named step ID, or `None` for a notification about the whole run. |
| [`observation: Observation<'a>`](../../../stellar-colibri/src/pipelines/observe.rs#L32) | Current lifecycle event borrowing the actual input, output or failure. |

## Trait PipelineObserver

Read-only synchronous listener for pipeline lifecycle events.

`pub trait PipelineObserver: Send + Sync` · [Source](../../../stellar-colibri/src/pipelines/observe.rs#L35)

| Method | Behavior |
| --- | --- |
| [`fn id(&self) -> &str`](../../../stellar-colibri/src/pipelines/observe.rs#L37) | Stable per observer, used to avoid double attachment to cloned clients. |
| [`fn capture_inputs(&self) -> bool`](../../../stellar-colibri/src/pipelines/observe.rs#L40) | Request Convee's in-memory input and error history for this run. These inputs may include signer handles. Normal runs retain outputs only. |
| [`fn observe(&self, event: PipelineEvent<'_>)`](../../../stellar-colibri/src/pipelines/observe.rs#L44) | Inspect this event immediately. Clone only the data needed after returning. |

## Struct PipelineState

Immutable dependencies shared by the stages of one run.

`pub struct PipelineState` · [Source](../../../stellar-colibri/src/pipelines/runtime.rs#L88)

| Public field | Behavior |
| --- | --- |
| [`client: Client`](../../../stellar-colibri/src/pipelines/runtime.rs#L90) | Network and transports available to this graph. |
| [`pipeline: &'static str`](../../../stellar-colibri/src/pipelines/runtime.rs#L92) | Stable graph ID used for selecting pipeline-specific hooks. |

| Method | Behavior |
| --- | --- |
| [`pub fn plugins(&self) -> impl Iterator<Item = &dyn TransactionPlugin>`](../../../stellar-colibri/src/pipelines/runtime.rs#L99) | Iterate the hooks in their configured order. |

## Constant READ_FROM_CONTRACT_PIPELINE_ID

Public name of the read-only contract graph.

`pub const READ_FROM_CONTRACT_PIPELINE_ID: &str = "ReadFromContractPipeline";` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L11)

## Struct ReadFromContractInput

Simulation-only request, requiring no signing capabilities.

`pub struct ReadFromContractInput` · [Source](../../../stellar-colibri/src/pipelines/config.rs#L164)

| Public field | Behavior |
| --- | --- |
| [`operations: Vec<Operation>`](../../../stellar-colibri/src/pipelines/config.rs#L166) | Operations to include in the simulated transaction. |
| [`source: Option<MuxedAccount>`](../../../stellar-colibri/src/pipelines/config.rs#L168) | Optional transaction source. A temporary key is used when omitted. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(operations: impl IntoIterator<Item = Operation>) -> Self`](../../../stellar-colibri/src/pipelines/config.rs#L172) | Start a read with a single operation. |
| [`pub fn source(self, source: impl Into<MuxedAccount>) -> Self`](../../../stellar-colibri/src/pipelines/config.rs#L179) | Set an explicit source for simulation, for example to match caller identity. |

**Conversions and other implementations**

- [`impl From<Operation> for ReadFromContractInput`](../../../stellar-colibri/src/pipelines/config.rs#L184)

## Type alias ReadFromContractPipeline

Five-stage simulation pipeline returning the raw Soroban value.

`pub type ReadFromContractPipeline = Pipeline<ReadSteps>;` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L157)

## Struct ReadSteps

Read a contract by simulating a single invocation.

`pub struct ReadSteps` · [Source](../../../stellar-colibri/src/pipelines/graphs.rs#L51)

[Default implementation](../../../stellar-colibri/src/pipelines/graphs.rs#L51) selects the standard steps and connectors for this pipeline.

| Public field | Behavior |
| --- | --- |
| [`build_to_simulate: Stage<TransactionEnvelope, SimulateTransactionInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L51) | Pair the envelope with RPC access for recording simulation. |
| [`build_transaction: Stage<BuildTransactionInput, TransactionEnvelope>`](../../../stellar-colibri/src/pipelines/graphs.rs#L51) | Build the unsigned transaction envelope. |
| [`input: Stage<ReadFromContractInput, BuildTransactionInput>`](../../../stellar-colibri/src/pipelines/graphs.rs#L51) | Translate the read request into an unsigned build. |
| [`simulate_to_retval: Stage<Simulation, ScVal>`](../../../stellar-colibri/src/pipelines/graphs.rs#L51) | Extract the invocation return value from the simulation. |
| [`simulate_transaction: Stage<SimulateTransactionInput, Simulation>`](../../../stellar-colibri/src/pipelines/graphs.rs#L51) | Record resource usage and required authorizations. |

**Conversions and other implementations**

- [`impl Graph for ReadSteps`](../../../stellar-colibri/src/pipelines/graphs.rs#L51)

## Function run_resources

Resources kept here are released after finalizers. Pipeline::run_with also releases them if its future is dropped while a caller keeps the trace.

`pub fn run_resources(ctx: &PipelineContext) -> Store` · [Source](../../../stellar-colibri/src/pipelines/runtime.rs#L139)

## Struct Stage

A typed, replaceable location in a pipeline. Holds an actual Convee step. The input and output remain statically checked even after a plugin changes the step's error type.

`pub struct Stage<I, O>` · [Source](../../../stellar-colibri/src/pipelines/runtime.rs#L191)

| Method | Behavior |
| --- | --- |
| [`pub fn new<D>(step: Step<D>) -> Self where D: Process<PipelineState, Input = I, Output = O, Mode = Async>, D::Error: StepError`](../../../stellar-colibri/src/pipelines/runtime.rs#L200) | Wrap a named asynchronous Convee step and preserve its identity and supervision policy. |
| [`pub fn id(&self) -> &str`](../../../stellar-colibri/src/pipelines/runtime.rs#L220) | Step identifier used by Convee traces and dependent connectors. |
| [`pub fn run_with(&self, ctx: &PipelineContext, input: I) -> BoxFuture<'static, Outcome<O, ColibriError>>`](../../../stellar-colibri/src/pipelines/runtime.rs#L224) | Execute this individual step against a supplied run context. |

## Trait StepError

Flatten Convee's nested alternative errors at the SDK boundary. The full Convee trace and cleanup failures are preserved by `Pipeline::run_with`.

`pub trait StepError: Domain` · [Source](../../../stellar-colibri/src/pipelines/runtime.rs#L7)

| Method | Behavior |
| --- | --- |
| [`fn into_colibri(self) -> ColibriError`](../../../stellar-colibri/src/pipelines/runtime.rs#L9) | Flatten an alternative error while preserving the underlying domain failure. |

**Available implementations**

- [`impl StepError for ColibriError`](../../../stellar-colibri/src/pipelines/runtime.rs#L11)
- [`impl StepError for Infallible`](../../../stellar-colibri/src/pipelines/runtime.rs#L16)
- [`impl<A: StepError, B: StepError> StepError for Either<A, B>`](../../../stellar-colibri/src/pipelines/runtime.rs#L21)

## Struct TransactionCleanup

All errors produced by transaction plugins during cleanup, in installation order. For a failed `Pipeline::run_with` call, use `diagnostic.cause::<TransactionCleanup>()` on the Convee cleanup diagnostics. The primary transaction error, if any, remains available through `domain()`.

`pub struct TransactionCleanup` · [Source](../../../stellar-colibri/src/pipelines/runtime.rs#L153)

| Public field | Behavior |
| --- | --- |
| [`failures: Vec<(usize, ColibriError)>`](../../../stellar-colibri/src/pipelines/runtime.rs#L156) | Each entry identifies the zero-based position in `Pipeline::plugins` and retains the complete plugin error. A panicking finalizer produces `GEN_000`. |

## Struct TransactionConfig

All transaction decisions stay explicit. The default transaction fee is charged per operation. The source sequence is looked up unless supplied. `Self::signed_by` uses the supplied signer for the source. Use `Self::new` and `Self::with_signers` when the source and signing providers differ. `Self::operations` prepares a batch locally. Submitting through `Client::classic` attempts the operations in order and can charge a fee even on included failure.

`pub struct TransactionConfig` · [Source](../../../stellar-colibri/src/pipelines/config.rs#L27)

| Public field | Behavior |
| --- | --- |
| [`source: MuxedAccount`](../../../stellar-colibri/src/pipelines/config.rs#L29) | Source account for both sequence and fees before plugins run. |
| [`signers: Signers`](../../../stellar-colibri/src/pipelines/config.rs#L35) | Capabilities available for this transaction and its authorization entries. |
| [`preconditions: TransactionPreconditions`](../../../stellar-colibri/src/pipelines/config.rs#L39) | Validity window, sequence constraints and additional signer keys. |
| [`auth: AuthOptions`](../../../stellar-colibri/src/pipelines/config.rs#L43) | Authorization expiry and unsigned-entry handling. |
| [`simulation: SimulationOptions`](../../../stellar-colibri/src/pipelines/config.rs#L45) | Recording settings for a contract invocation. |
| [`send: SendOptions`](../../../stellar-colibri/src/pipelines/config.rs#L47) | Confirmation deadline and poll interval. |
| [`sequence: Option<i64>`](../../../stellar-colibri/src/pipelines/config.rs#L31) | Current source sequence, or `None` for an RPC lookup. |
| [`fee: TransactionFee`](../../../stellar-colibri/src/pipelines/config.rs#L33) | Base, inclusion or maximum bid in stroops. |
| [`memo: Memo`](../../../stellar-colibri/src/pipelines/config.rs#L37) | Memo to sign with the transaction. |
| [`resources: Option<TransactionResources>`](../../../stellar-colibri/src/pipelines/config.rs#L41) | Optional Soroban budget adjustments. Classic pipelines reject this field. |

| Method | Behavior |
| --- | --- |
| [`pub fn operation_source(self, source: impl Into<MuxedAccount>) -> ClassicInvocation`](../../../stellar-colibri/src/asset/classic.rs#L27) | Choose an explicit source for the native operation without changing its fee payer. |
| [`pub fn with_authorizations(self, auth: VecM<SorobanAuthorizationEntry>) -> TokenInvocation`](../../../stellar-colibri/src/asset/token.rs#L21) | Include explicit authorization entries on a token invocation. |
| [`pub fn new(source: impl Into<MuxedAccount>) -> Self`](../../../stellar-colibri/src/pipelines/config.rs#L51) | Start with a source account and no signers. |
| [`pub fn from_account(account: &NativeAccount) -> Result<Self>`](../../../stellar-colibri/src/pipelines/config.rs#L68) | Use a native account's address and shared signing provider for both envelope and Soroban authorization. Address-only accounts require an explicit signer via `new` and `with_signers` instead. |
| [`pub fn signed_by(signer: &LocalSigner) -> Self`](../../../stellar-colibri/src/pipelines/config.rs#L78) | Use one local signer for the source, envelope and Soroban authorizations. |
| [`pub fn with_signers(self, signers: impl Into<Signers>) -> Self`](../../../stellar-colibri/src/pipelines/config.rs#L83) | Replace the entire signer set with the supplied capabilities. |
| [`pub fn sequence(self, sequence: i64) -> Self`](../../../stellar-colibri/src/pipelines/config.rs#L89) | Use the source’s current sequence, before the builder increments it. |
| [`pub fn fee(self, fee: TransactionFee) -> Self`](../../../stellar-colibri/src/pipelines/config.rs#L95) | Replace the bid policy for construction and assembly. |
| [`pub fn timeout(self, seconds: u64) -> Self`](../../../stellar-colibri/src/pipelines/config.rs#L101) | Set the number of seconds from construction until expiry. |
| [`pub fn extra_signer(self, key: SignerKey) -> Self`](../../../stellar-colibri/src/pipelines/config.rs#L107) | Require an additional envelope signer. Supply the capability separately. |
| [`pub fn memo(self, memo: Memo) -> Self`](../../../stellar-colibri/src/pipelines/config.rs#L113) | Set the transaction memo. |
| [`pub fn resources(self, resources: TransactionResources) -> Self`](../../../stellar-colibri/src/pipelines/config.rs#L119) | Set contract resource adjustments applied during final assembly. |
| [`pub fn operation(self, operation: Operation) -> TransactionInput`](../../../stellar-colibri/src/pipelines/config.rs#L124) | Create a pipeline input with one operation. |
| [`pub fn operations(self, operations: impl IntoIterator<Item = Operation>) -> TransactionInput`](../../../stellar-colibri/src/pipelines/config.rs#L128) | Collect operations in the order the transaction should execute them. |

**Conversions and other implementations**

- [`impl From<TransactionConfig> for ClassicInvocation`](../../../stellar-colibri/src/asset/classic.rs#L17)
- [`impl From<TransactionConfig> for TokenInvocation`](../../../stellar-colibri/src/asset/token.rs#L11)

## Struct TransactionInput

Common input to native and contract submission pipelines.

`pub struct TransactionInput` · [Source](../../../stellar-colibri/src/pipelines/config.rs#L137)

| Public field | Behavior |
| --- | --- |
| [`config: TransactionConfig`](../../../stellar-colibri/src/pipelines/config.rs#L139) | Source, credentials, fees and execution policy. |
| [`operations: Vec<Operation>`](../../../stellar-colibri/src/pipelines/config.rs#L141) | Ordered native operations or a single host-function invocation. |

| Method | Behavior |
| --- | --- |
| [`pub fn builder(&self) -> TransactionBuilder`](../../../stellar-colibri/src/pipelines/config.rs#L146) | Project build-time fields and leave Soroban data for the simulation and assembly stages. |

## Trait TransactionPlugin

Domain hooks shared by the native pipelines. Low-level Convee plugins may also be attached directly to any individual stage, including connectors.

`pub trait TransactionPlugin: Send + Sync` · [Source](../../../stellar-colibri/src/pipelines/runtime.rs#L42)

| Method | Behavior |
| --- | --- |
| [`fn id(&self) -> &str`](../../../stellar-colibri/src/pipelines/runtime.rs#L44) | Stable plugin identifier used for lookup and removal. |
| [`async fn input(&self, input: TransactionInput, _context: &PipelineContext) -> Result<TransactionInput>`](../../../stellar-colibri/src/pipelines/runtime.rs#L46) | Transform the transaction source, operations or policies before construction. |
| [`async fn before_send(&self, input: SendTransactionInput, _context: &PipelineContext) -> Result<SendTransactionInput>`](../../../stellar-colibri/src/pipelines/runtime.rs#L54) | Inspect or replace the signed envelope just before its single submission. |
| [`async fn after_send(&self, result: Submission, _context: &PipelineContext) -> Result<Submission>`](../../../stellar-colibri/src/pipelines/runtime.rs#L62) | Runs after a successful submission, while the run still owns its resources. |
| [`fn simulation_error(&self, error: ColibriError) -> ColibriError`](../../../stellar-colibri/src/pipelines/runtime.rs#L70) | Map a failed simulation into application-specific diagnostics. |
| [`async fn finally(&self, _context: &PipelineContext) -> Result<()>`](../../../stellar-colibri/src/pipelines/runtime.rs#L74) | Release resources after a completed run. Use drop guards for cancellation. |

**Available implementations**

- [`impl TransactionPlugin for ChannelAccountsPlugin`](../../../stellar-colibri/src/plugins/channel/mod.rs#L78)
- [`impl TransactionPlugin for ContractErrorMatcher`](../../../stellar-colibri/src/pipelines/runtime.rs#L78)
- [`impl TransactionPlugin for FeeBumpPlugin`](../../../stellar-colibri/src/plugins/fee_bump.rs#L91)
- [`impl TransactionPlugin for Sep29Plugin`](../../../stellar-colibri/src/plugins/sep29.rs#L127)
