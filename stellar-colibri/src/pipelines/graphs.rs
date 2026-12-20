use super::*;
use super::{
    connectors::*,
    runtime::{after_send, before_input, before_send, map_simulation_error},
};
/// Public name of the classic transaction graph.
pub const CLASSIC_TRANSACTION_PIPELINE_ID: &str = "ClassicTransactionPipeline";
/// Public name of the signed Soroban invocation graph.
pub const INVOKE_CONTRACT_PIPELINE_ID: &str = "InvokeContractPipeline";
/// Public name of the read-only contract graph.
pub const READ_FROM_CONTRACT_PIPELINE_ID: &str = "ReadFromContractPipeline";
/// ID of the classic input stage after plugin transformation.
pub const CLASSIC_TRANSACTION_INPUT_STEP_ID: &str = "classic-transaction-input";
/// ID of the invocation input stage after plugin transformation.
pub const INVOKE_CONTRACT_INPUT_STEP_ID: &str = "invoke-contract-input";

fn identity<T: Data>(id: &str) -> NamedStep<T, T> {
    async_step(|input| async move { Ok(input) }).named(id)
}
macro_rules! input {
    ($id:expr) => {
        identity::<TransactionInput>($id)
            .with_plugin(plugin().named("colibri-input").async_input(before_input))
    };
}
macro_rules! connector {
    ($name:expr,$f:ident) => {
        try_step_with($f).named($name).as_async()
    };
}
macro_rules! simulate {
    () => {
        steps::simulate_transaction().with_plugin(
            plugin()
                .named("colibri-simulation-errors")
                .on_error_with(map_simulation_error),
        )
    };
}
macro_rules! send {
    () => {
        steps::send_transaction().with_plugin(
            plugin()
                .named("colibri-before-send")
                .async_input(before_send)
                .async_output(after_send),
        )
    };
}

super::runtime::graph!(
    /// Read a contract by simulating a single invocation.
    ReadSteps, READ_FROM_CONTRACT_PIPELINE_ID, PIPE_RFC_001, PIPE_RFC_002, PIPE_RFC_000,
    ReadFromContractInput => ScVal,
    /// Translate the read request into an unsigned build.
    input: BuildTransactionInput = connector!("read-from-contract-input", read_to_build),
    /// Build the unsigned transaction envelope.
    build_transaction: BuildTransactionInput => TransactionEnvelope = steps::build_transaction(),
    /// Pair the envelope with RPC access for recording simulation.
    build_to_simulate: TransactionEnvelope => SimulateTransactionInput =
        connector!("build-to-simulate", build_to_simulate),
    /// Record resource usage and required authorizations.
    simulate_transaction: SimulateTransactionInput => Simulation = simulate!(),
    /// Extract the invocation return value from the simulation.
    simulate_to_retval: Simulation => ScVal =
        convee::try_step(simulate_to_retval).named("simulate-to-retval").as_async(),
);
super::runtime::graph!(
    /// Build, sign, confirm and parse a classic transaction.
    ClassicSteps, CLASSIC_TRANSACTION_PIPELINE_ID, PIPE_CLTX_001, PIPE_CLTX_002, PIPE_CLTX_000,
    TransactionInput => ClassicOutcome,
    /// Apply transaction input plugins before building the envelope.
    input: TransactionInput = input!(CLASSIC_TRANSACTION_INPUT_STEP_ID),
    /// Select the source, fee, operations and sequence for the initial build.
    input_to_build: TransactionInput => BuildTransactionInput =
        connector!("classic-transaction-build-input", input_to_build),
    /// Build the unsigned transaction envelope.
    build_transaction: BuildTransactionInput => TransactionEnvelope = steps::build_transaction(),
    /// Forward the unsigned envelope for signer discovery.
    build_to_requirements: TransactionEnvelope => TransactionEnvelope =
        identity("build-to-envelope-signing-requirements"),
    /// Identify the accounts that must sign the current envelope.
    envelope_signing_requirements: TransactionEnvelope => Vec<EnvelopeRequirement> =
        steps::envelope_signing_requirements(),
    /// Combine signing requirements, network and available signers.
    requirements_to_sign: Vec<EnvelopeRequirement> => SignEnvelopeInput =
        connector!("classic-transaction-sign-envelope-input", requirements_to_sign),
    /// Collect the required envelope signatures.
    sign_envelope: SignEnvelopeInput => TransactionEnvelope = steps::sign_envelope(),
    /// Prepare a signed submission and its polling settings.
    sign_to_send: TransactionEnvelope => SendTransactionInput =
        connector!("sign-envelope-to-send-transaction", sign_to_send),
    /// Apply send plugins, submit once and wait for the final result.
    send_transaction: SendTransactionInput => Submission = send!(),
    /// Decode confirmed operation results and the fee charged.
    parse_classic_transaction_outcome: Submission => ClassicOutcome =
        steps::parse_classic_transaction_outcome(),
);
super::runtime::graph!(
    /// Prepare a Soroban invocation with recording and enforcement simulations.
    InvokeSteps, INVOKE_CONTRACT_PIPELINE_ID, PIPE_INVC_001, PIPE_INVC_002, PIPE_INVC_000,
    TransactionInput => Submission,
    /// Apply transaction input plugins before building the envelope.
    input: TransactionInput = input!(INVOKE_CONTRACT_INPUT_STEP_ID),
    /// Select the source, fee, operations and sequence for the initial build.
    input_to_build: TransactionInput => BuildTransactionInput =
        connector!("invoke-contract-build-input", input_to_build),
    /// Build the unsigned transaction envelope.
    build_transaction: BuildTransactionInput => TransactionEnvelope = steps::build_transaction(),
    /// Pair the envelope with RPC access for recording simulation.
    build_to_simulate: TransactionEnvelope => SimulateTransactionInput =
        connector!("build-to-simulate", build_to_simulate),
    /// Record resource usage and required authorizations.
    simulate_transaction: SimulateTransactionInput => Simulation = simulate!(),
    /// Prepare authorizations and their expiration rules for signing.
    simulate_to_sign_auth: Simulation => SignAuthEntriesInput =
        connector!("invoke-contract-simulate-to-sign-auth", simulate_to_sign_auth),
    /// Sign Soroban authorization entries with the selected signers.
    sign_auth_entries: SignAuthEntriesInput => Vec<SorobanAuthorizationEntry> =
        steps::sign_auth_entries(),
    /// Attach the signed entries to the recorded invocation.
    sign_auth_to_enforcement: Vec<SorobanAuthorizationEntry> => AssembleForEnforcementInput =
        connector!("invoke-contract-sign-auth-to-assemble-for-enforcement", sign_auth_to_enforcement),
    /// Produce a transaction suitable for enforcing simulation.
    assemble_for_enforcement: AssembleForEnforcementInput => TransactionEnvelope =
        steps::assemble_for_enforcement(),
    /// Supply the signed invocation and recording context for enforcement.
    prepared_to_enforce: TransactionEnvelope => EnforceSimulationInput =
        connector!("invoke-contract-assemble-for-enforcement-to-simulate", prepared_to_enforce),
    /// Simulate again with authorization checks enabled.
    enforce_simulation: EnforceSimulationInput => Simulation = steps::enforce_simulation(),
    /// Combine enforced resource usage with configured fee and resource policies.
    enforce_to_assemble: Simulation => AssembleTransactionInput =
        connector!("invoke-contract-enforce-simulation-to-assemble", enforce_to_assemble),
    /// Assemble the final unsigned envelope with its Soroban transaction data.
    assemble_transaction: AssembleTransactionInput => TransactionEnvelope =
        steps::assemble_transaction(),
    /// Forward the assembled envelope for signer discovery.
    assemble_to_requirements: TransactionEnvelope => TransactionEnvelope =
        identity("assemble-to-envelope-signing-requirements"),
    /// Identify the accounts that must sign the current envelope.
    envelope_signing_requirements: TransactionEnvelope => Vec<EnvelopeRequirement> =
        steps::envelope_signing_requirements(),
    /// Combine signing requirements, network and available signers.
    requirements_to_sign: Vec<EnvelopeRequirement> => SignEnvelopeInput =
        connector!("invoke-contract-envelope-to-sign-envelope", requirements_to_sign),
    /// Collect the required envelope signatures.
    sign_envelope: SignEnvelopeInput => TransactionEnvelope = steps::sign_envelope(),
    /// Prepare a signed submission and its polling settings.
    sign_to_send: TransactionEnvelope => SendTransactionInput =
        connector!("sign-envelope-to-send-transaction", sign_to_send),
    /// Apply send plugins, submit once and wait for the final result.
    send_transaction: SendTransactionInput => Submission = send!(),
);

/// Five-stage simulation pipeline returning the raw Soroban value.
pub type ReadFromContractPipeline = Pipeline<ReadSteps>;
/// Ten-stage pipeline for native operations and typed confirmation.
pub type ClassicTransactionPipeline = Pipeline<ClassicSteps>;
/// Nineteen-stage graph for simulated, authorized and confirmed invocations.
pub type InvokeContractPipeline = Pipeline<InvokeSteps>;

impl Client {
    /// Create an independent read pipeline using this client’s transports.
    pub fn read_pipeline(&self) -> ReadFromContractPipeline {
        Pipeline::new(self.clone())
    }
    /// Create a customizable native transaction graph.
    pub fn classic_pipeline(&self) -> ClassicTransactionPipeline {
        Pipeline::new(self.clone())
    }
    /// Create a customizable Soroban invocation graph.
    pub fn invoke_pipeline(&self) -> InvokeContractPipeline {
        Pipeline::new(self.clone())
    }
    /// Simulate a contract operation and return its Soroban value without submission.
    pub async fn read(&self, input: impl Into<ReadFromContractInput>) -> Result<ScVal> {
        self.read_pipeline().run(input.into()).await
    }
    /// Build, sign and submit a native transaction and interpret each result.
    pub async fn classic(&self, input: TransactionInput) -> Result<ClassicOutcome> {
        self.classic_pipeline().run(input).await
    }
    /// Simulate, authorize, assemble, sign and submit a contract transaction.
    pub async fn invoke(&self, input: TransactionInput) -> Result<Submission> {
        self.invoke_pipeline().run(input).await
    }
}
/// Public name of the outer fee-payer graph.
pub const FEE_BUMP_PIPELINE_ID: &str = "FeeBumpPipeline";
/// ID of the stage that receives the payer and signed inner transaction.
pub const FEE_BUMP_INPUT_STEP_ID: &str = "fee-bump-input";
super::runtime::graph!(
    /// Wrap a signed transaction and collect signatures for the fee source.
    FeeBumpSteps, FEE_BUMP_PIPELINE_ID, PLG_FBP_001, PLG_FBP_001, PLG_FBP_000,
    crate::plugins::FeeBumpInput => TransactionEnvelope,
    /// Prepare the inner envelope and the outer fee parameters.
    input: WrapFeeBumpInput = connector!(FEE_BUMP_INPUT_STEP_ID, fee_to_wrap),
    /// Construct the unsigned fee-bump envelope around the signed transaction.
    wrap_fee_bump: WrapFeeBumpInput => TransactionEnvelope = steps::wrap_fee_bump(),
    /// Forward the fee-bump envelope for outer signer discovery.
    wrap_to_requirements: TransactionEnvelope => TransactionEnvelope =
        identity("wrap-fee-bump-to-envelope-signing-requirements"),
    /// Identify the accounts that must sign the current envelope.
    envelope_signing_requirements: TransactionEnvelope => Vec<EnvelopeRequirement> =
        steps::envelope_signing_requirements(),
    /// Combine signing requirements, network and available signers.
    requirements_to_sign: Vec<EnvelopeRequirement> => SignEnvelopeInput =
        connector!("fee-bump-envelope-to-sign-envelope", fee_to_sign),
    /// Collect the required envelope signatures.
    sign_envelope: SignEnvelopeInput => TransactionEnvelope = steps::sign_envelope(),
);
/// Six-stage graph producing a signed outer envelope without submitting it.
pub type FeeBumpPipeline = Pipeline<FeeBumpSteps>;
impl Client {
    /// Create a fee-bump graph for the client’s network.
    pub fn fee_bump_pipeline(&self) -> FeeBumpPipeline {
        FeeBumpPipeline::new(self.clone())
    }
}
