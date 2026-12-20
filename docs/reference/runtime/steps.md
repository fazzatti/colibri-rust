# stellar_colibri::steps

[API reference](../README.md) · [Change a pipeline with Convee](../../guides/pipelines.md)

Named Convee steps for composing or replacing one part of a transaction workflow. All are awaitable and use the original `ColibriError` as their domain error.

## On this page

**Type alias** [`NamedStep`](#type-alias-namedstep)

**Struct** [`AssembleForEnforcementInput`](#struct-assembleforenforcementinput) · [`AssembleTransactionInput`](#struct-assembletransactioninput) · [`BuildTransactionInput`](#struct-buildtransactioninput) · [`EnforceSimulationInput`](#struct-enforcesimulationinput) · [`SendTransactionInput`](#struct-sendtransactioninput) · [`SignAuthEntriesInput`](#struct-signauthentriesinput) · [`SignEnvelopeInput`](#struct-signenvelopeinput) · [`SimulateTransactionInput`](#struct-simulatetransactioninput) · [`WrapFeeBumpInput`](#struct-wrapfeebumpinput)

**Function** [`assemble_for_enforcement`](#function-assemble_for_enforcement) · [`assemble_transaction`](#function-assemble_transaction) · [`build_transaction`](#function-build_transaction) · [`enforce_simulation`](#function-enforce_simulation) · [`envelope_signing_requirements`](#function-envelope_signing_requirements) · [`parse_classic_transaction_outcome`](#function-parse_classic_transaction_outcome) · [`send_transaction`](#function-send_transaction) · [`sign_auth_entries`](#function-sign_auth_entries) · [`sign_envelope`](#function-sign_envelope) · [`simulate_transaction`](#function-simulate_transaction) · [`wrap_fee_bump`](#function-wrap_fee_bump)

**Constant** [`ASSEMBLE_FOR_ENFORCEMENT_STEP_ID`](#constant-assemble_for_enforcement_step_id) · [`ASSEMBLE_TRANSACTION_STEP_ID`](#constant-assemble_transaction_step_id) · [`BUILD_TRANSACTION_STEP_ID`](#constant-build_transaction_step_id) · [`ENFORCE_SIMULATION_STEP_ID`](#constant-enforce_simulation_step_id) · [`ENVELOPE_SIGNING_REQUIREMENTS_STEP_ID`](#constant-envelope_signing_requirements_step_id) · [`PARSE_CLASSIC_TRANSACTION_OUTCOME_STEP_ID`](#constant-parse_classic_transaction_outcome_step_id) · [`SEND_TRANSACTION_STEP_ID`](#constant-send_transaction_step_id) · [`SIGN_AUTH_ENTRIES_STEP_ID`](#constant-sign_auth_entries_step_id) · [`SIGN_ENVELOPE_STEP_ID`](#constant-sign_envelope_step_id) · [`SIMULATE_TRANSACTION_STEP_ID`](#constant-simulate_transaction_step_id) · [`WRAP_FEE_BUMP_STEP_ID`](#constant-wrap_fee_bump_step_id)

## Function assemble_for_enforcement

Create a named step that installs the authorized invocation before enforcement.

`pub fn assemble_for_enforcement() -> NamedStep<AssembleForEnforcementInput, TransactionEnvelope>` · [Source](../../../stellar-colibri/src/steps.rs#L159)

## Constant ASSEMBLE_FOR_ENFORCEMENT_STEP_ID

Stable graph ID for preparing the authorized simulation envelope.

`pub const ASSEMBLE_FOR_ENFORCEMENT_STEP_ID: &str = "assemble-for-enforcement";` · [Source](../../../stellar-colibri/src/steps.rs#L23)

## Function assemble_transaction

Create a named step that applies assembly settings to the base transaction.

`pub fn assemble_transaction() -> NamedStep<AssembleTransactionInput, TransactionEnvelope>` · [Source](../../../stellar-colibri/src/steps.rs#L173)

## Constant ASSEMBLE_TRANSACTION_STEP_ID

Stable graph ID for final assembly.

`pub const ASSEMBLE_TRANSACTION_STEP_ID: &str = "assemble-transaction";` · [Source](../../../stellar-colibri/src/steps.rs#L27)

## Struct AssembleForEnforcementInput

Assemble the transaction used by enforcing simulation.

`pub struct AssembleForEnforcementInput` · [Source](../../../stellar-colibri/src/steps.rs#L71)

| Public field | Behavior |
| --- | --- |
| [`transaction: TransactionEnvelope`](../../../stellar-colibri/src/steps.rs#L73) | Original unassembled envelope. |
| [`authorized_operation: Operation`](../../../stellar-colibri/src/steps.rs#L75) | The invocation with authorized entries installed. |
| [`settings: Assembly`](../../../stellar-colibri/src/steps.rs#L77) | Resource and fee inputs from recording. |

## Struct AssembleTransactionInput

Inputs for preparing the final envelope for signing.

`pub struct AssembleTransactionInput` · [Source](../../../stellar-colibri/src/steps.rs#L91)

| Public field | Behavior |
| --- | --- |
| [`transaction: TransactionEnvelope`](../../../stellar-colibri/src/steps.rs#L93) | Base envelope to assemble. |
| [`settings: Assembly`](../../../stellar-colibri/src/steps.rs#L95) | Authorization, resource and fee overrides. |

## Function build_transaction

Create a named step that builds a transaction and resolves a missing sequence.

`pub fn build_transaction() -> NamedStep<BuildTransactionInput, TransactionEnvelope>` · [Source](../../../stellar-colibri/src/steps.rs#L131)

## Constant BUILD_TRANSACTION_STEP_ID

Stable graph ID for transaction construction.

`pub const BUILD_TRANSACTION_STEP_ID: &str = "build-transaction";` · [Source](../../../stellar-colibri/src/steps.rs#L17)

## Struct BuildTransactionInput

Construction parameters, with optional sequence discovery.

`pub struct BuildTransactionInput` · [Source](../../../stellar-colibri/src/steps.rs#L41)

| Public field | Behavior |
| --- | --- |
| [`transaction: TransactionBuilder`](../../../stellar-colibri/src/steps.rs#L43) | Source, operations and transaction policies. |
| [`rpc: Option<RpcClient>`](../../../stellar-colibri/src/steps.rs#L45) | Service to use if the builder needs a source sequence. |

## Function enforce_simulation

Create a named step that evaluates the authorized invocation.

`pub fn enforce_simulation() -> NamedStep<EnforceSimulationInput, Simulation>` · [Source](../../../stellar-colibri/src/steps.rs#L166)

## Constant ENFORCE_SIMULATION_STEP_ID

Stable graph ID for simulation under authorization enforcement.

`pub const ENFORCE_SIMULATION_STEP_ID: &str = "enforce-simulation";` · [Source](../../../stellar-colibri/src/steps.rs#L25)

## Struct EnforceSimulationInput

Request to check signed credentials under enforcement.

`pub struct EnforceSimulationInput` · [Source](../../../stellar-colibri/src/steps.rs#L81)

| Public field | Behavior |
| --- | --- |
| [`transaction: TransactionEnvelope`](../../../stellar-colibri/src/steps.rs#L83) | Envelope containing the authorized invocation. |
| [`recording: Simulation`](../../../stellar-colibri/src/steps.rs#L85) | Earlier simulation with the resources and result to reconcile. |
| [`rpc: RpcClient`](../../../stellar-colibri/src/steps.rs#L87) | Service used to simulate with enforcement. |

## Function envelope_signing_requirements

Create a named step that derives signer roles from an envelope.

`pub fn envelope_signing_requirements() -> NamedStep<TransactionEnvelope, Vec<EnvelopeRequirement>>` · [Source](../../../stellar-colibri/src/steps.rs#L178)

## Constant ENVELOPE_SIGNING_REQUIREMENTS_STEP_ID

Stable graph ID for deriving required envelope signers.

`pub const ENVELOPE_SIGNING_REQUIREMENTS_STEP_ID: &str = "envelope-signing-requirements";` · [Source](../../../stellar-colibri/src/steps.rs#L29)

## Type alias NamedStep

An asynchronous Convee step whose domain failures are `ColibriError` values.

`pub type NamedStep<I, O> = Step<Function<I, O, ColibriError, Async>>;` · [Source](../../../stellar-colibri/src/steps.rs#L15)

## Function parse_classic_transaction_outcome

Create a named step that decodes confirmed native operation outcomes.

`pub fn parse_classic_transaction_outcome() -> NamedStep<Submission, ClassicOutcome>` · [Source](../../../stellar-colibri/src/steps.rs#L205)

## Constant PARSE_CLASSIC_TRANSACTION_OUTCOME_STEP_ID

Stable graph ID for reading confirmed classic operation results.

`pub const PARSE_CLASSIC_TRANSACTION_OUTCOME_STEP_ID: &str = "parse-classic-transaction-outcome";` · [Source](../../../stellar-colibri/src/steps.rs#L35)

## Function send_transaction

Create a named step that submits once and reconciles the transaction result.

`pub fn send_transaction() -> NamedStep<SendTransactionInput, Submission>` · [Source](../../../stellar-colibri/src/steps.rs#L192)

## Constant SEND_TRANSACTION_STEP_ID

Stable graph ID for submission and confirmation.

`pub const SEND_TRANSACTION_STEP_ID: &str = "send-transaction";` · [Source](../../../stellar-colibri/src/steps.rs#L33)

## Struct SendTransactionInput

Submission request including confirmation policy.

`pub struct SendTransactionInput` · [Source](../../../stellar-colibri/src/steps.rs#L111)

| Public field | Behavior |
| --- | --- |
| [`transaction: TransactionEnvelope`](../../../stellar-colibri/src/steps.rs#L113) | Signed envelope to submit. |
| [`client: Client`](../../../stellar-colibri/src/steps.rs#L115) | Client providing RPC and the passphrase for hash reconciliation. |
| [`options: SendOptions`](../../../stellar-colibri/src/steps.rs#L117) | Polling and timeout settings. |

## Function sign_auth_entries

Create a named step that signs the recorded authorization entries.

`pub fn sign_auth_entries() -> NamedStep<SignAuthEntriesInput, Vec<SorobanAuthorizationEntry>>` · [Source](../../../stellar-colibri/src/steps.rs#L145)

## Constant SIGN_AUTH_ENTRIES_STEP_ID

Stable graph ID for signing Soroban authorizations.

`pub const SIGN_AUTH_ENTRIES_STEP_ID: &str = "sign-auth-entries";` · [Source](../../../stellar-colibri/src/steps.rs#L21)

## Function sign_envelope

Create a named step that appends the required authorized signatures.

`pub fn sign_envelope() -> NamedStep<SignEnvelopeInput, TransactionEnvelope>` · [Source](../../../stellar-colibri/src/steps.rs#L185)

## Constant SIGN_ENVELOPE_STEP_ID

Stable graph ID for collecting envelope signatures.

`pub const SIGN_ENVELOPE_STEP_ID: &str = "sign-envelope";` · [Source](../../../stellar-colibri/src/steps.rs#L31)

## Struct SignAuthEntriesInput

Inputs for satisfying recorded Soroban address authorizations.

`pub struct SignAuthEntriesInput` · [Source](../../../stellar-colibri/src/steps.rs#L59)

| Public field | Behavior |
| --- | --- |
| [`auth: Vec<SorobanAuthorizationEntry>`](../../../stellar-colibri/src/steps.rs#L61) | Recorded entries in invocation order. |
| [`client: Client`](../../../stellar-colibri/src/steps.rs#L63) | Source of the network identity and current ledger. |
| [`signers: Signers`](../../../stellar-colibri/src/steps.rs#L65) | Available authorization capabilities. |
| [`options: AuthOptions`](../../../stellar-colibri/src/steps.rs#L67) | Expiration and handling of unsigned entries. |

## Struct SignEnvelopeInput

Request to gather signatures for one network and envelope.

`pub struct SignEnvelopeInput` · [Source](../../../stellar-colibri/src/steps.rs#L99)

| Public field | Behavior |
| --- | --- |
| [`transaction: TransactionEnvelope`](../../../stellar-colibri/src/steps.rs#L101) | Assembled envelope to sign. |
| [`requirements: Vec<EnvelopeRequirement>`](../../../stellar-colibri/src/steps.rs#L103) | Required signers by role. |
| [`signers: Signers`](../../../stellar-colibri/src/steps.rs#L105) | Available signing capabilities. |
| [`passphrase: String`](../../../stellar-colibri/src/steps.rs#L107) | Exact passphrase for the transaction hash. |

## Function simulate_transaction

Create a named step that simulates the candidate through RPC.

`pub fn simulate_transaction() -> NamedStep<SimulateTransactionInput, Simulation>` · [Source](../../../stellar-colibri/src/steps.rs#L138)

## Constant SIMULATE_TRANSACTION_STEP_ID

Stable graph ID for the initial RPC simulation.

`pub const SIMULATE_TRANSACTION_STEP_ID: &str = "simulate-transaction";` · [Source](../../../stellar-colibri/src/steps.rs#L19)

## Struct SimulateTransactionInput

Request for an RPC simulation without ledger submission.

`pub struct SimulateTransactionInput` · [Source](../../../stellar-colibri/src/steps.rs#L49)

| Public field | Behavior |
| --- | --- |
| [`transaction: TransactionEnvelope`](../../../stellar-colibri/src/steps.rs#L51) | Candidate envelope to simulate. |
| [`rpc: RpcClient`](../../../stellar-colibri/src/steps.rs#L53) | Service that will evaluate the invocation. |
| [`options: SimulationOptions`](../../../stellar-colibri/src/steps.rs#L55) | Recording and resource settings. |

## Function wrap_fee_bump

Create a named step that prepares an outer fee-bump envelope for signing.

`pub fn wrap_fee_bump() -> NamedStep<WrapFeeBumpInput, TransactionEnvelope>` · [Source](../../../stellar-colibri/src/steps.rs#L210)

## Constant WRAP_FEE_BUMP_STEP_ID

Stable graph ID for wrapping an inner transaction for an independent fee payer.

`pub const WRAP_FEE_BUMP_STEP_ID: &str = "wrap-fee-bump";` · [Source](../../../stellar-colibri/src/steps.rs#L37)

## Struct WrapFeeBumpInput

Request to wrap a signed transaction with a separate fee source.

`pub struct WrapFeeBumpInput` · [Source](../../../stellar-colibri/src/steps.rs#L121)

| Public field | Behavior |
| --- | --- |
| [`transaction: TransactionEnvelope`](../../../stellar-colibri/src/steps.rs#L123) | Signed inner transaction. |
| [`fee_source: MuxedAccount`](../../../stellar-colibri/src/steps.rs#L125) | Account responsible for the outer fee. |
| [`base_fee: u64`](../../../stellar-colibri/src/steps.rs#L127) | Per-operation bid in stroops, also applied to the fee-bump operation. |
