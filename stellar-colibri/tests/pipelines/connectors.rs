use super::*;
use stellar_colibri::convee::step;
fn context() -> PipelineContext {
    Rpc::default().client().invoke_pipeline().context()
}
fn simulation_result() -> Simulation {
    stellar_colibri::processes::parse_simulation(recorded()).unwrap()
}
fn recording(ctx: &PipelineContext) {
    step(|_: ()| simulation_result())
        .named(SIMULATE_TRANSACTION_STEP_ID)
        .run_with(ctx, ())
        .unwrap();
}
fn builder_output(ctx: &PipelineContext) {
    step(|_: ()| tx())
        .named(BUILD_TRANSACTION_STEP_ID)
        .run_with(ctx, ())
        .unwrap();
}

#[test]
fn simulate_requires_config() {
    assert!(
        build_to_simulate(tx(), &context())
            .err()
            .unwrap()
            .is(GEN_000)
    )
}

#[test]
fn sign_auth_requires_config() {
    assert!(
        simulate_to_sign_auth(simulation_result(), &context())
            .err()
            .unwrap()
            .is(GEN_000)
    )
}

#[test]
fn assemble_requires_recording() {
    assert!(
        sign_auth_to_enforcement(vec![], &context())
            .err()
            .unwrap()
            .message
            .contains(SIMULATE_TRANSACTION_STEP_ID)
    )
}

#[test]
fn assemble_requires_base() {
    let ctx = context();
    recording(&ctx);
    assert!(
        sign_auth_to_assemble(vec![], &ctx)
            .err()
            .unwrap()
            .message
            .contains(BUILD_TRANSACTION_STEP_ID)
    )
}

#[test]
fn assemble_requires_config() {
    let ctx = context();
    recording(&ctx);
    builder_output(&ctx);
    assert!(
        sign_auth_to_assemble(vec![], &ctx)
            .err()
            .unwrap()
            .message
            .contains(INVOKE_CONTRACT_INPUT_STEP_ID)
    )
}

#[test]
fn final_assembly_requires_base() {
    assert!(
        enforce_to_assemble(simulation_result(), &context())
            .err()
            .unwrap()
            .message
            .contains(BUILD_TRANSACTION_STEP_ID)
    )
}

#[test]
fn final_assembly_requires_signed_auth() {
    let ctx = context();
    builder_output(&ctx);
    assert!(
        enforce_to_assemble(simulation_result(), &ctx)
            .err()
            .unwrap()
            .message
            .contains(SIGN_AUTH_ENTRIES_STEP_ID)
    )
}

#[test]
fn final_assembly_requires_config() {
    let ctx = context();
    builder_output(&ctx);
    step(|_: ()| Vec::<SorobanAuthorizationEntry>::new())
        .named(SIGN_AUTH_ENTRIES_STEP_ID)
        .run_with(&ctx, ())
        .unwrap();
    assert!(
        enforce_to_assemble(simulation_result(), &ctx)
            .err()
            .unwrap()
            .message
            .contains(INVOKE_CONTRACT_INPUT_STEP_ID)
    )
}

#[test]
fn signing_requires_original_input() {
    assert!(
        requirements_to_sign(vec![], &context())
            .err()
            .unwrap()
            .message
            .contains(INVOKE_CONTRACT_INPUT_STEP_ID)
    )
}

#[tokio::test]
async fn default_input_and_send_hooks_preserve_outcome() {
    let p = Rpc::new([pending(), confirmed()])
        .client()
        .classic_pipeline()
        .with_plugin(ContractErrorMatcher::new(Default::default()));
    let outcome = p.run(cfg().operation(payment())).await.unwrap();
    assert_eq!(outcome.fee_charged, 125);
}
