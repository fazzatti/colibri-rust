# stellar_colibri::pipelines::connectors

[API reference](../README.md) · [Change a pipeline with Convee](../../guides/pipelines.md)

Typed transformations that pass step outputs and context to the next stage.

## On this page

**Struct** [`RestoreRequired`](#struct-restorerequired)

**Function** [`authorized_operation`](#function-authorized_operation) · [`build_to_simulate`](#function-build_to_simulate) · [`enforce_to_assemble`](#function-enforce_to_assemble) · [`fee_to_sign`](#function-fee_to_sign) · [`fee_to_wrap`](#function-fee_to_wrap) · [`input_to_build`](#function-input_to_build) · [`prepared_to_enforce`](#function-prepared_to_enforce) · [`read_to_build`](#function-read_to_build) · [`required`](#function-required) · [`requirements_to_sign`](#function-requirements_to_sign) · [`sign_auth_to_assemble`](#function-sign_auth_to_assemble) · [`sign_auth_to_enforcement`](#function-sign_auth_to_enforcement) · [`sign_to_send`](#function-sign_to_send) · [`simulate_to_retval`](#function-simulate_to_retval) · [`simulate_to_sign_auth`](#function-simulate_to_sign_auth)

**Constant** [`RESTORE_REQUIRED`](#constant-restore_required)

## Function authorized_operation

Replace the authorization list on one host-function operation, preserving its source.

`pub fn authorized_operation(tx: &TransactionEnvelope, auth: VecM<SorobanAuthorizationEntry>) -> Result<Operation>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L119)

## Function build_to_simulate

Select simulation settings and the client for this pipeline run.

`pub fn build_to_simulate(transaction: TransactionEnvelope, ctx: &PipelineContext) -> Result<SimulateTransactionInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L44)

## Function enforce_to_assemble

Combine the effective simulation with the run’s signed entries and final budget policy.

`pub fn enforce_to_assemble(sim: Simulation, ctx: &PipelineContext) -> Result<AssembleTransactionInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L185)

## Function fee_to_sign

Sign the wrapped envelope using the fee payer’s capabilities.

`pub fn fee_to_sign(requirements: Vec<EnvelopeRequirement>, ctx: &PipelineContext) -> Result<SignEnvelopeInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L253)

## Function fee_to_wrap

Save the independent payer’s signers and construct the wrapping request.

`pub fn fee_to_wrap(input: FeeBumpInput, ctx: &PipelineContext) -> Result<WrapFeeBumpInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L235)

## Function input_to_build

Transfer pipeline settings to the builder and reject Soroban settings on a classic transaction.

`pub fn input_to_build(input: TransactionInput, ctx: &PipelineContext) -> Result<BuildTransactionInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L28)

## Function prepared_to_enforce

Pass the prepared envelope and original recording to the enforcement step.

`pub fn prepared_to_enforce(transaction: TransactionEnvelope, ctx: &PipelineContext) -> Result<EnforceSimulationInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L172)

## Function read_to_build

Build a simulation-only request with an explicit sequence and no account lookup.

`pub fn read_to_build(input: ReadFromContractInput, _: &PipelineContext) -> Result<BuildTransactionInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L10)

## Function required

Retrieve the latest successful output of a step in the same run.

`pub fn required<T: Clone + 'static>(ctx: &PipelineContext, id: &str) -> Result<T>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L4)

## Function requirements_to_sign

Select the envelope built or assembled in this run and its available signers.

`pub fn requirements_to_sign(requirements: Vec<EnvelopeRequirement>, ctx: &PipelineContext) -> Result<SignEnvelopeInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L205)

## Constant RESTORE_REQUIRED

The simulator requires a separate restore transaction before proceeding.

`pub const RESTORE_REQUIRED: ErrorCode;` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L60)

## Struct RestoreRequired

Native cause retaining the simulation and its restoration preamble.

`pub struct RestoreRequired(pub Simulation);` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L69)

| Trait implementation | Behavior |
| --- | --- |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri/src/pipelines/connectors.rs#L67) | Format the value with the standard Rust display formatter. |

**Conversions and other implementations**

- [`impl Error for RestoreRequired`](../../../stellar-colibri/src/pipelines/connectors.rs#L67)

## Function sign_auth_to_assemble

Combine the recorded budget and signed entries with the original envelope.

`pub fn sign_auth_to_assemble(auth: Vec<SorobanAuthorizationEntry>, ctx: &PipelineContext) -> Result<AssembleTransactionInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L141)

## Function sign_auth_to_enforcement

Prepare the authorized operation without applying final resource padding.

`pub fn sign_auth_to_enforcement(auth: Vec<SorobanAuthorizationEntry>, ctx: &PipelineContext) -> Result<AssembleForEnforcementInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L154)

## Function sign_to_send

Combine a signed envelope with the client and confirmation settings.

`pub fn sign_to_send(transaction: TransactionEnvelope, ctx: &PipelineContext) -> Result<SendTransactionInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L224)

## Function simulate_to_retval

Require a usable simulation and extract its return value.

`pub fn simulate_to_retval(sim: Simulation) -> Result<ScVal>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L80)

## Function simulate_to_sign_auth

Pair recorded entries with the signers and authorization settings for this run.

`pub fn simulate_to_sign_auth(sim: Simulation, ctx: &PipelineContext) -> Result<SignAuthEntriesInput>` · [Source](../../../stellar-colibri/src/pipelines/connectors.rs#L87)
