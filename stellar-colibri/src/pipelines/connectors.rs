use super::*;

/// Retrieve the latest successful output of a step in the same run.
pub fn required<T: Clone + 'static>(ctx: &PipelineContext, id: &str) -> Result<T> {
    ctx.get(id)
        .and_then(|s| s.output::<T>().cloned())
        .ok_or_else(|| GEN_000.error(format!("Missing required step output '{id}'")))
}
/// Build a simulation-only request with an explicit sequence and no account lookup.
pub fn read_to_build(
    input: ReadFromContractInput,
    _: &PipelineContext,
) -> Result<BuildTransactionInput> {
    let source = input
        .source
        .unwrap_or_else(|| LocalSigner::generate_random().public_key().into());
    let transaction = TransactionBuilder::new(source)
        .sequence(1)
        .fee(TransactionFee::Base(10_000_000))
        .operations(input.operations);
    Ok(BuildTransactionInput {
        transaction,
        rpc: None,
    })
}
/// Transfer pipeline settings to the builder and reject Soroban settings on a classic
/// transaction.
pub fn input_to_build(
    input: TransactionInput,
    ctx: &PipelineContext,
) -> Result<BuildTransactionInput> {
    if ctx.state().pipeline == CLASSIC_TRANSACTION_PIPELINE_ID && input.config.resources.is_some() {
        return Err(RES_005.failure());
    }
    Ok(BuildTransactionInput {
        transaction: input.builder(),
        rpc: Some(ctx.state().client.rpc().clone()),
    })
}
fn invoke_input(ctx: &PipelineContext) -> Result<TransactionInput> {
    required(ctx, INVOKE_CONTRACT_INPUT_STEP_ID)
}
/// Select simulation settings and the client for this pipeline run.
pub fn build_to_simulate(
    transaction: TransactionEnvelope,
    ctx: &PipelineContext,
) -> Result<SimulateTransactionInput> {
    let options = if ctx.state().pipeline == INVOKE_CONTRACT_PIPELINE_ID {
        invoke_input(ctx)?.config.simulation
    } else {
        SimulationOptions::default()
    };
    Ok(SimulateTransactionInput {
        transaction,
        rpc: ctx.state().client.rpc().clone(),
        options,
    })
}
/// The simulator requires a separate restore transaction before proceeding.
pub const RESTORE_REQUIRED: ErrorCode = ErrorCode::new(
    "PIPE_RESTORE_001",
    "RESTORE_REQUIRED",
    "pipelines",
    "stellar-colibri/pipelines",
);
/// Native cause retaining the simulation and its restoration preamble.
#[derive(Debug, Clone, thiserror::Error)]
#[error("The simulation requires restoring archived entries")]
pub struct RestoreRequired(pub Simulation);

fn usable(sim: Simulation) -> Result<Simulation> {
    if sim.needs_restore() {
        return Err(RESTORE_REQUIRED
            .data(sim.raw.clone())
            .with_cause(RestoreRequired(sim)));
    }
    Ok(sim)
}
/// Require a usable simulation and extract its return value.
pub fn simulate_to_retval(sim: Simulation) -> Result<ScVal> {
    usable(sim)?
        .result
        .map(|r| r.retval)
        .ok_or_else(|| PIPE_SIMTRV_001.failure())
}
/// Pair recorded entries with the signers and authorization settings for this run.
pub fn simulate_to_sign_auth(
    sim: Simulation,
    ctx: &PipelineContext,
) -> Result<SignAuthEntriesInput> {
    let config = invoke_input(ctx)?.config;
    Ok(SignAuthEntriesInput {
        auth: usable(sim)?.result.map(|r| r.auth).unwrap_or_default(),
        client: ctx.state().client.clone(),
        signers: config.signers,
        options: config.auth,
    })
}
fn settings(
    sim: Simulation,
    config: TransactionConfig,
    auth: Vec<SorobanAuthorizationEntry>,
) -> Result<Assembly> {
    // A per-operation bid is already present on the base envelope. An exact
    // inclusion or total cap must be re-evaluated against the final resources.
    let transaction_fee = match config.fee {
        TransactionFee::Base(_) => None,
        other => Some(other),
    };
    Assembly {
        transaction_fee,
        data: Some(usable(sim)?.transaction_data),
        resources: config.resources,
        ..Default::default()
    }
    .with_auth(auth)
}
/// Replace the authorization list on one host-function operation, preserving its source.
pub fn authorized_operation(
    tx: &TransactionEnvelope,
    auth: VecM<SorobanAuthorizationEntry>,
) -> Result<Operation> {
    let [
        Operation {
            source_account,
            body: OperationBody::InvokeHostFunction(invocation),
        },
    ] = tx::operations(tx)
    else {
        return Err(PIPE_INVC_003.failure());
    };
    Ok(Operation {
        source_account: source_account.clone(),
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            auth,
            host_function: invocation.host_function.clone(),
        }),
    })
}
/// Combine the recorded budget and signed entries with the original envelope.
pub fn sign_auth_to_assemble(
    auth: Vec<SorobanAuthorizationEntry>,
    ctx: &PipelineContext,
) -> Result<AssembleTransactionInput> {
    let sim = required(ctx, SIMULATE_TRANSACTION_STEP_ID)?;
    let transaction = required(ctx, BUILD_TRANSACTION_STEP_ID)?;
    let config = invoke_input(ctx)?.config;
    settings(sim, config, auth).map(|settings| AssembleTransactionInput {
        transaction,
        settings,
    })
}
/// Prepare the authorized operation without applying final resource padding.
pub fn sign_auth_to_enforcement(
    auth: Vec<SorobanAuthorizationEntry>,
    ctx: &PipelineContext,
) -> Result<AssembleForEnforcementInput> {
    let AssembleTransactionInput {
        transaction,
        mut settings,
    } = sign_auth_to_assemble(auth, ctx)?;
    settings.resources = None;
    authorized_operation(&transaction, settings.auth.clone()).map(|authorized_operation| {
        AssembleForEnforcementInput {
            transaction,
            settings,
            authorized_operation,
        }
    })
}
/// Pass the prepared envelope and original recording to the enforcement step.
pub fn prepared_to_enforce(
    transaction: TransactionEnvelope,
    ctx: &PipelineContext,
) -> Result<EnforceSimulationInput> {
    let rpc = ctx.state().client.rpc().clone();
    required(ctx, SIMULATE_TRANSACTION_STEP_ID).map(|recording| EnforceSimulationInput {
        transaction,
        recording,
        rpc,
    })
}
/// Combine the effective simulation with the run’s signed entries and final budget
/// policy.
pub fn enforce_to_assemble(
    sim: Simulation,
    ctx: &PipelineContext,
) -> Result<AssembleTransactionInput> {
    let transaction = required(ctx, BUILD_TRANSACTION_STEP_ID)?;
    let auth = required(ctx, SIGN_AUTH_ENTRIES_STEP_ID)?;
    let config = invoke_input(ctx)?.config;
    settings(sim, config, auth).map(|settings| AssembleTransactionInput {
        transaction,
        settings,
    })
}
fn input(ctx: &PipelineContext) -> Result<TransactionInput> {
    if ctx.state().pipeline == CLASSIC_TRANSACTION_PIPELINE_ID {
        required(ctx, CLASSIC_TRANSACTION_INPUT_STEP_ID)
    } else {
        invoke_input(ctx)
    }
}
/// Select the envelope built or assembled in this run and its available signers.
pub fn requirements_to_sign(
    requirements: Vec<EnvelopeRequirement>,
    ctx: &PipelineContext,
) -> Result<SignEnvelopeInput> {
    let signers = input(ctx)?.config.signers;
    let id = if ctx.state().pipeline == CLASSIC_TRANSACTION_PIPELINE_ID {
        BUILD_TRANSACTION_STEP_ID
    } else {
        ASSEMBLE_TRANSACTION_STEP_ID
    };
    let passphrase = ctx.state().client.passphrase().to_owned();
    required(ctx, id).map(|transaction| SignEnvelopeInput {
        transaction,
        requirements,
        signers,
        passphrase,
    })
}
/// Combine a signed envelope with the client and confirmation settings.
pub fn sign_to_send(
    transaction: TransactionEnvelope,
    ctx: &PipelineContext,
) -> Result<SendTransactionInput> {
    input(ctx).map(|i| SendTransactionInput {
        transaction,
        client: ctx.state().client.clone(),
        options: i.config.send,
    })
}
/// Save the independent payer’s signers and construct the wrapping request.
pub fn fee_to_wrap(
    input: crate::plugins::FeeBumpInput,
    ctx: &PipelineContext,
) -> Result<WrapFeeBumpInput> {
    if ctx.state().client.passphrase().is_empty() {
        return Err(PLG_FBP_001.data(serde_json::json!({"argument":"networkPassphrase"})));
    }
    if tx::is_fee_bump(&input.transaction) {
        return Err(PLG_FBP_002.failure());
    }
    run_resources(ctx).set(FEE_BUMP_INPUT_STEP_ID, input.config.signers);
    Ok(WrapFeeBumpInput {
        transaction: input.transaction,
        fee_source: input.config.source,
        base_fee: input.config.base_fee,
    })
}
/// Sign the wrapped envelope using the fee payer’s capabilities.
pub fn fee_to_sign(
    requirements: Vec<EnvelopeRequirement>,
    ctx: &PipelineContext,
) -> Result<SignEnvelopeInput> {
    let transaction = required(ctx, WRAP_FEE_BUMP_STEP_ID)?;
    let signers = run_resources(ctx)
        .get::<Signers>(FEE_BUMP_INPUT_STEP_ID)
        .map(|s| (*s).clone())
        .ok_or_else(|| GEN_000.error("Missing required fee-bump input"))?;
    Ok(SignEnvelopeInput {
        transaction,
        requirements,
        signers,
        passphrase: ctx.state().client.passphrase().to_owned(),
    })
}
