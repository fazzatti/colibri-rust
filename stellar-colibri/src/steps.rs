//! Named Convee steps for composing or replacing one part of a transaction workflow.
//! All are awaitable and use the original `ColibriError` as their domain error.
use crate::{
    Assembly, Client, ColibriError, RpcClient, TransactionBuilder,
    processes::{
        self, AuthOptions, ClassicOutcome, EnvelopeRequirement, SendOptions, Simulation,
        SimulationOptions, Submission,
    },
    signer::Signers,
    xdr::{MuxedAccount, Operation, SorobanAuthorizationEntry, TransactionEnvelope},
};
use convee::{Async, Step, async_step, step::Function};

/// An asynchronous Convee step whose domain failures are `ColibriError` values.
pub type NamedStep<I, O> = Step<Function<I, O, ColibriError, Async>>;
/// Stable graph ID for transaction construction.
pub const BUILD_TRANSACTION_STEP_ID: &str = "build-transaction";
/// Stable graph ID for the initial RPC simulation.
pub const SIMULATE_TRANSACTION_STEP_ID: &str = "simulate-transaction";
/// Stable graph ID for signing Soroban authorizations.
pub const SIGN_AUTH_ENTRIES_STEP_ID: &str = "sign-auth-entries";
/// Stable graph ID for preparing the authorized simulation envelope.
pub const ASSEMBLE_FOR_ENFORCEMENT_STEP_ID: &str = "assemble-for-enforcement";
/// Stable graph ID for simulation under authorization enforcement.
pub const ENFORCE_SIMULATION_STEP_ID: &str = "enforce-simulation";
/// Stable graph ID for final assembly.
pub const ASSEMBLE_TRANSACTION_STEP_ID: &str = "assemble-transaction";
/// Stable graph ID for deriving required envelope signers.
pub const ENVELOPE_SIGNING_REQUIREMENTS_STEP_ID: &str = "envelope-signing-requirements";
/// Stable graph ID for collecting envelope signatures.
pub const SIGN_ENVELOPE_STEP_ID: &str = "sign-envelope";
/// Stable graph ID for submission and confirmation.
pub const SEND_TRANSACTION_STEP_ID: &str = "send-transaction";
/// Stable graph ID for reading confirmed classic operation results.
pub const PARSE_CLASSIC_TRANSACTION_OUTCOME_STEP_ID: &str = "parse-classic-transaction-outcome";
/// Stable graph ID for wrapping an inner transaction for an independent fee payer.
pub const WRAP_FEE_BUMP_STEP_ID: &str = "wrap-fee-bump";

/// Construction parameters, with optional sequence discovery.
#[derive(Clone)]
pub struct BuildTransactionInput {
    /// Source, operations and transaction policies.
    pub transaction: TransactionBuilder,
    /// Service to use if the builder needs a source sequence.
    pub rpc: Option<RpcClient>,
}
/// Request for an RPC simulation without ledger submission.
#[derive(Clone)]
pub struct SimulateTransactionInput {
    /// Candidate envelope to simulate.
    pub transaction: TransactionEnvelope,
    /// Service that will evaluate the invocation.
    pub rpc: RpcClient,
    /// Recording and resource settings.
    pub options: SimulationOptions,
}
/// Inputs for satisfying recorded Soroban address authorizations.
#[derive(Clone)]
pub struct SignAuthEntriesInput {
    /// Recorded entries in invocation order.
    pub auth: Vec<SorobanAuthorizationEntry>,
    /// Source of the network identity and current ledger.
    pub client: Client,
    /// Available authorization capabilities.
    pub signers: Signers,
    /// Expiration and handling of unsigned entries.
    pub options: AuthOptions,
}
/// Assemble the transaction used by enforcing simulation.
#[derive(Clone)]
pub struct AssembleForEnforcementInput {
    /// Original unassembled envelope.
    pub transaction: TransactionEnvelope,
    /// The invocation with authorized entries installed.
    pub authorized_operation: Operation,
    /// Resource and fee inputs from recording.
    pub settings: Assembly,
}
/// Request to check signed credentials under enforcement.
#[derive(Clone)]
pub struct EnforceSimulationInput {
    /// Envelope containing the authorized invocation.
    pub transaction: TransactionEnvelope,
    /// Earlier simulation with the resources and result to reconcile.
    pub recording: Simulation,
    /// Service used to simulate with enforcement.
    pub rpc: RpcClient,
}
/// Inputs for preparing the final envelope for signing.
#[derive(Clone)]
pub struct AssembleTransactionInput {
    /// Base envelope to assemble.
    pub transaction: TransactionEnvelope,
    /// Authorization, resource and fee overrides.
    pub settings: Assembly,
}
/// Request to gather signatures for one network and envelope.
#[derive(Clone)]
pub struct SignEnvelopeInput {
    /// Assembled envelope to sign.
    pub transaction: TransactionEnvelope,
    /// Required signers by role.
    pub requirements: Vec<EnvelopeRequirement>,
    /// Available signing capabilities.
    pub signers: Signers,
    /// Exact passphrase for the transaction hash.
    pub passphrase: String,
}
/// Submission request including confirmation policy.
#[derive(Clone)]
pub struct SendTransactionInput {
    /// Signed envelope to submit.
    pub transaction: TransactionEnvelope,
    /// Client providing RPC and the passphrase for hash reconciliation.
    pub client: Client,
    /// Polling and timeout settings.
    pub options: SendOptions,
}
/// Request to wrap a signed transaction with a separate fee source.
#[derive(Clone)]
pub struct WrapFeeBumpInput {
    /// Signed inner transaction.
    pub transaction: TransactionEnvelope,
    /// Account responsible for the outer fee.
    pub fee_source: MuxedAccount,
    /// Per-operation bid in stroops, also applied to the fee-bump operation.
    pub base_fee: u64,
}

/// Create a named step that builds a transaction and resolves a missing sequence.
pub fn build_transaction() -> NamedStep<BuildTransactionInput, TransactionEnvelope> {
    async_step(|i: BuildTransactionInput| async move {
        processes::build_transaction(&i.transaction, i.rpc.as_ref()).await
    })
    .named(BUILD_TRANSACTION_STEP_ID)
}
/// Create a named step that simulates the candidate through RPC.
pub fn simulate_transaction() -> NamedStep<SimulateTransactionInput, Simulation> {
    async_step(|i: SimulateTransactionInput| async move {
        i.rpc.simulate(&i.transaction, i.options).await
    })
    .named(SIMULATE_TRANSACTION_STEP_ID)
}
/// Create a named step that signs the recorded authorization entries.
pub fn sign_auth_entries() -> NamedStep<SignAuthEntriesInput, Vec<SorobanAuthorizationEntry>> {
    async_step(|i: SignAuthEntriesInput| async move {
        processes::sign_auth_entries(
            &i.auth,
            i.client.rpc(),
            &i.signers,
            i.client.passphrase(),
            i.options,
        )
        .await
    })
    .named(SIGN_AUTH_ENTRIES_STEP_ID)
}
/// Create a named step that installs the authorized invocation before enforcement.
pub fn assemble_for_enforcement() -> NamedStep<AssembleForEnforcementInput, TransactionEnvelope> {
    async_step(|i: AssembleForEnforcementInput| async move {
        processes::assemble_for_enforcement(&i.transaction, &i.authorized_operation, &i.settings)
    })
    .named(ASSEMBLE_FOR_ENFORCEMENT_STEP_ID)
}
/// Create a named step that evaluates the authorized invocation.
pub fn enforce_simulation() -> NamedStep<EnforceSimulationInput, Simulation> {
    async_step(|i: EnforceSimulationInput| async move {
        processes::enforce_simulation(&i.transaction, i.recording, &i.rpc).await
    })
    .named(ENFORCE_SIMULATION_STEP_ID)
}
/// Create a named step that applies assembly settings to the base transaction.
pub fn assemble_transaction() -> NamedStep<AssembleTransactionInput, TransactionEnvelope> {
    async_step(|i: AssembleTransactionInput| async move { i.settings.assemble(&i.transaction) })
        .named(ASSEMBLE_TRANSACTION_STEP_ID)
}
/// Create a named step that derives signer roles from an envelope.
pub fn envelope_signing_requirements() -> NamedStep<TransactionEnvelope, Vec<EnvelopeRequirement>> {
    async_step(|tx: TransactionEnvelope| async move {
        Ok(processes::envelope_signing_requirements(&tx))
    })
    .named(ENVELOPE_SIGNING_REQUIREMENTS_STEP_ID)
}
/// Create a named step that appends the required authorized signatures.
pub fn sign_envelope() -> NamedStep<SignEnvelopeInput, TransactionEnvelope> {
    async_step(|i: SignEnvelopeInput| async move {
        processes::sign_envelope(&i.transaction, &i.requirements, &i.signers, &i.passphrase).await
    })
    .named(SIGN_ENVELOPE_STEP_ID)
}
/// Create a named step that submits once and reconciles the transaction result.
pub fn send_transaction() -> NamedStep<SendTransactionInput, Submission> {
    async_step(|i: SendTransactionInput| async move {
        processes::send_transaction(
            &i.transaction,
            i.client.rpc(),
            i.client.passphrase(),
            i.options,
        )
        .await
    })
    .named(SEND_TRANSACTION_STEP_ID)
}
/// Create a named step that decodes confirmed native operation outcomes.
pub fn parse_classic_transaction_outcome() -> NamedStep<Submission, ClassicOutcome> {
    async_step(|i: Submission| async move { i.classic_outcome() })
        .named(PARSE_CLASSIC_TRANSACTION_OUTCOME_STEP_ID)
}
/// Create a named step that prepares an outer fee-bump envelope for signing.
pub fn wrap_fee_bump() -> NamedStep<WrapFeeBumpInput, TransactionEnvelope> {
    async_step(|i: WrapFeeBumpInput| async move {
        processes::wrap_fee_bump(&i.transaction, i.fee_source, i.base_fee)
    })
    .named(WRAP_FEE_BUMP_STEP_ID)
}
