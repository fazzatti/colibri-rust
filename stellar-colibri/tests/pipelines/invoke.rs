use super::*;
use stellar_colibri::{
    auth,
    processes::LedgerValidity,
    signer::{DelegatedSigner, signatures},
};
pub(super) fn address() -> ScAddress {
    ScAddress::Contract(ContractId(Hash([9; 32])))
}
pub(super) fn credential(address: ScAddress) -> SorobanAuthorizationEntry {
    SorobanAuthorizationEntry {
        credentials: SorobanCredentials::AddressV2(SorobanAddressCredentials {
            address,
            nonce: 19,
            signature: ScVal::Void,
            ..Default::default()
        }),
        ..Default::default()
    }
}
pub(super) fn delegated() -> TransactionConfig {
    let child = LocalSigner::from_seed([22; 32]);
    let signer_tree = DelegatedSigner::new(address())
        .with_delegates(vec![
            DelegatedSigner::new(child.address()).with_signer(child),
        ])
        .unwrap();
    cfg().with_signers(Signers::from(signer()).with_auth(signer_tree))
}
fn delegated_recording() -> Value {
    simulation(20_000, &[credential(address())])
}
fn delegated_rpc() -> Rpc {
    Rpc::new([
        delegated_recording(),
        latest(),
        simulation(30_000, &[]),
        pending(),
        invoked(),
    ])
}
fn normal_rpc() -> Rpc {
    Rpc::new([recorded(), latest(), pending(), invoked()])
}

#[tokio::test]
async fn delegated_pads_only_final_data() {
    let rpc = delegated_rpc();
    let output = rpc
        .client()
        .invoke(delegated().resources(padding(5_000)).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(
        rpc.called(),
        [
            "simulateTransaction",
            "getLatestLedger",
            "simulateTransaction",
            "sendTransaction",
            "getTransaction"
        ]
    );
    let preliminary = sent(&rpc, 2);
    let final_tx = sent(&rpc, 3);
    assert_eq!(tx::resource_fee(&preliminary), 20_000);
    assert_eq!(tx::resource_fee(&final_tx), 35_000);
    assert_eq!(tx::total_fee(&final_tx), 35_100);
    assert_eq!(output.return_value, Some(ScVal::U32(51)));
}

#[tokio::test]
async fn signed_auth_becomes_authorized_operation() {
    let rpc = delegated_rpc();
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    let mut operation = invoke();
    operation.source_account = Some(signer().public_key().into());
    p.run_with(
        &ctx,
        delegated().fee(Max(60_000)).operation(operation.clone()),
    )
    .await
    .unwrap();
    let request: AssembleForEnforcementInput = required(
        &ctx,
        "invoke-contract-sign-auth-to-assemble-for-enforcement",
    )
    .unwrap();
    assert_eq!(
        request.authorized_operation.source_account,
        operation.source_account
    );
    assert!(auth::operation_has_delegated_authorization(
        &request.authorized_operation
    ));
    assert_eq!(request.settings.transaction_fee, Some(Max(60_000)));
    assert_eq!(request.settings.data.unwrap().resource_fee, 20_000);
    assert_eq!(request.settings.resources, None)
}

#[tokio::test]
async fn base_inclusion_already_carried_into_enforcement() {
    let rpc = delegated_rpc();
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, delegated().fee(Base(307)).operation(invoke()))
        .await
        .unwrap();
    let request: AssembleForEnforcementInput = required(
        &ctx,
        "invoke-contract-sign-auth-to-assemble-for-enforcement",
    )
    .unwrap();
    assert_eq!(request.settings.transaction_fee, None);
    assert_eq!(tx::inclusion_fee(&sent(&rpc, 2)), 307)
}

#[tokio::test]
async fn non_invoke_operation_stops_before_envelope_signing() {
    let rpc = Rpc::new([recorded(), latest()]);
    let err = rpc
        .client()
        .invoke(cfg().operation(payment()))
        .await
        .unwrap_err();
    assert!(err.is(PIPE_INVC_003));
    assert_eq!(rpc.called(), ["simulateTransaction", "getLatestLedger"])
}

#[tokio::test]
async fn enforcement_receives_prepared_transaction() {
    let rpc = delegated_rpc();
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, delegated().operation(invoke()))
        .await
        .unwrap();
    let request: EnforceSimulationInput =
        required(&ctx, "invoke-contract-assemble-for-enforcement-to-simulate").unwrap();
    assert_eq!(request.transaction, sent(&rpc, 2));
    assert_eq!(request.recording.raw, delegated_recording())
}

#[tokio::test]
async fn final_assembly_uses_original_base_latest_resources_and_signed_auth() {
    let rpc = delegated_rpc();
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, delegated().fee(Inclusion(300)).operation(invoke()))
        .await
        .unwrap();
    let request: AssembleTransactionInput =
        required(&ctx, "invoke-contract-enforce-simulation-to-assemble").unwrap();
    assert_eq!(request.transaction, sent(&rpc, 0));
    assert_eq!(request.settings.data.unwrap().resource_fee, 30_000);
    let signed: Vec<SorobanAuthorizationEntry> = required(&ctx, SIGN_AUTH_ENTRIES_STEP_ID).unwrap();
    assert_eq!(request.settings.auth.as_slice(), signed.as_slice());
    assert_eq!(request.settings.transaction_fee, Some(Inclusion(300)));
    assert_eq!(tx::total_fee(&sent(&rpc, 3)), 30_300);
}

#[tokio::test]
async fn base_bid_not_counted_twice() {
    let rpc = delegated_rpc();
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, delegated().operation(invoke()))
        .await
        .unwrap();
    let request: AssembleTransactionInput =
        required(&ctx, "invoke-contract-enforce-simulation-to-assemble").unwrap();
    assert_eq!(request.settings.transaction_fee, None);
    assert_eq!(tx::total_fee(&sent(&rpc, 3)), 30_100)
}

#[tokio::test]
async fn original_inputs_forwarded_to_build() {
    let rpc = normal_rpc();
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    let input = cfg().timeout(21).memo(Memo::Id(99)).operation(invoke());
    p.run_with(&ctx, input.clone()).await.unwrap();
    let build: BuildTransactionInput = required(&ctx, "invoke-contract-build-input").unwrap();
    assert_eq!(build.transaction, input.builder());
    assert_eq!(
        rpc.called(),
        [
            "simulateTransaction",
            "getLatestLedger",
            "sendTransaction",
            "getTransaction"
        ]
    );
}

#[tokio::test]
async fn explicit_total_cap() {
    let rpc = normal_rpc();
    rpc.client()
        .invoke(cfg().fee(Max(1500)).operation(invoke()))
        .await
        .unwrap();
    assert_eq!(tx::total_fee(&sent(&rpc, 2)), 1500);
    assert_eq!(tx::inclusion_fee(&sent(&rpc, 2)), 1000)
}

#[tokio::test]
async fn direct_assembly_connector() {
    let rpc = normal_rpc();
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    p.run_with(
        &ctx,
        cfg()
            .fee(Inclusion(706))
            .resources(padding(20))
            .operation(invoke()),
    )
    .await
    .unwrap();
    let auth = vec![SorobanAuthorizationEntry::default()];
    let req = sign_auth_to_assemble(auth.clone(), &ctx).unwrap();
    assert_eq!(req.settings.auth.as_slice(), auth.as_slice());
    assert_eq!(req.settings.resources, Some(padding(20)));
    assert_eq!(req.settings.transaction_fee, Some(Inclusion(706)));
}

#[tokio::test]
async fn direct_assembly_uses_carried_base() {
    let rpc = normal_rpc();
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, cfg().operation(invoke())).await.unwrap();
    let req = sign_auth_to_assemble(vec![], &ctx).unwrap();
    assert_eq!(req.settings.transaction_fee, None)
}

#[tokio::test]
async fn signs_the_final_assembled_envelope() {
    let rpc = normal_rpc();
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, cfg().operation(invoke())).await.unwrap();
    let req: SignEnvelopeInput =
        required(&ctx, "invoke-contract-envelope-to-sign-envelope").unwrap();
    assert_eq!(req.requirements[0].address, signer().public_key());
    assert_eq!(tx::resource_fee(&req.transaction), 500);
    assert!(signatures(&req.transaction).is_empty());
}

#[tokio::test]
async fn submits_only_the_signed_envelope() {
    let rpc = normal_rpc();
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, cfg().operation(invoke())).await.unwrap();
    let req: SendTransactionInput = required(&ctx, "sign-envelope-to-send-transaction").unwrap();
    assert_eq!(req.transaction, sent(&rpc, 2));
    assert_eq!(signatures(&req.transaction).len(), 1)
}

#[tokio::test]
async fn records_then_signs_address_credentials() {
    let cred = credential(signer().address());
    let rpc = Rpc::new([
        simulation(500, std::slice::from_ref(&cred)),
        latest(),
        pending(),
        invoked(),
    ]);
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, cfg().operation(invoke())).await.unwrap();
    let request: SignAuthEntriesInput =
        required(&ctx, "invoke-contract-simulate-to-sign-auth").unwrap();
    assert_eq!(request.auth, [cred]);
    let tx = sent(&rpc, 2);
    let entry = tx::operations(&tx)[0].auths().next().unwrap();
    let c = auth::address_credentials(entry).unwrap();
    assert_eq!(c.signature_expiration_ledger, 425);
    assert!(auth::signature_present(&c.signature));
    assert_eq!(
        rpc.called(),
        [
            "simulateTransaction",
            "getLatestLedger",
            "sendTransaction",
            "getTransaction"
        ]
    );
}

#[tokio::test]
async fn handles_absent_auth_and_signers() {
    let rpc = Rpc::new([recorded(), latest()]);
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    let err = p
        .run_with(
            &ctx,
            cfg().with_signers(Signers::default()).operation(invoke()),
        )
        .await
        .unwrap_err();
    assert!(err.domain().unwrap().is(SEN_002));
    let req: SignAuthEntriesInput =
        required(&ctx, "invoke-contract-simulate-to-sign-auth").unwrap();
    assert!(req.auth.is_empty());
    assert!(req.signers.envelopes.is_empty());
}

#[tokio::test]
async fn padding_beyond_max_never_submits() {
    let rpc = Rpc::new([recorded(), latest()]);
    let err = rpc
        .client()
        .invoke(
            cfg()
                .fee(Max(601))
                .resources(padding(2))
                .operation(invoke()),
        )
        .await
        .unwrap_err();
    assert!(err.is(ASM_013));
    assert_eq!(rpc.called(), ["simulateTransaction", "getLatestLedger"])
}

#[tokio::test]
async fn assembled_requirement_input() {
    let rpc = normal_rpc();
    let p = rpc.client().invoke_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, cfg().operation(invoke())).await.unwrap();
    let assembled: TransactionEnvelope = required(&ctx, ASSEMBLE_TRANSACTION_STEP_ID).unwrap();
    let req: TransactionEnvelope =
        required(&ctx, "assemble-to-envelope-signing-requirements").unwrap();
    assert_eq!(req, assembled);
}

#[tokio::test]
async fn soroban_finite_timeout_with_extra_signer() {
    let rpc = normal_rpc();
    let mut config = cfg().extra_signer(signer().signer_key()).timeout(100);
    config.send.use_transaction_timeout = false;
    let now = tx::unix_seconds();
    rpc.client()
        .invoke(config.operation(invoke()))
        .await
        .unwrap();
    let e = sent(&rpc, 2);
    assert!(tx::timeout_seconds(&e, now).unwrap() >= 100);
    let TransactionEnvelope::Tx(e) = e else {
        panic!()
    };
    let Preconditions::V2(pre) = e.tx.cond else {
        panic!()
    };
    assert_eq!(pre.extra_signers.as_slice(), &[signer().signer_key()])
}

#[tokio::test]
async fn explicit_validity_skips_latest_ledger() {
    let mut config = cfg();
    config.auth.validity = LedgerValidity::Until(509);
    let rpc = Rpc::new([recorded(), pending(), invoked()]);
    rpc.client()
        .invoke(config.operation(invoke()))
        .await
        .unwrap();
    assert_eq!(
        rpc.called(),
        ["simulateTransaction", "sendTransaction", "getTransaction"]
    )
}

#[tokio::test]
async fn restore_precedes_any_signature() {
    let mut raw = recorded();
    raw["restorePreamble"] =
        json!({"transactionData":raw["transactionData"],"minResourceFee":"300"});
    let rpc = Rpc::new([raw]);
    let err = rpc
        .client()
        .invoke(cfg().operation(invoke()))
        .await
        .unwrap_err();
    assert!(err.is(RESTORE_REQUIRED));
    assert_eq!(rpc.called(), ["simulateTransaction"])
}

#[tokio::test]
async fn enforcement_restore_never_signs_the_envelope() {
    let mut raw = recorded();
    raw["restorePreamble"] =
        json!({"transactionData":raw["transactionData"],"minResourceFee":"300"});
    let rpc = Rpc::new([delegated_recording(), latest(), raw]);
    let err = rpc
        .client()
        .invoke(delegated().operation(invoke()))
        .await
        .unwrap_err();
    assert!(err.is(RESTORE_REQUIRED));
    assert_eq!(rpc.called().len(), 3)
}
