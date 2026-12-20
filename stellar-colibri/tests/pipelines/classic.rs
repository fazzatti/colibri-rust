use super::*;
use stellar_colibri::signer::signatures;

#[tokio::test]
async fn retains_original_input() {
    let input = cfg().memo(Memo::Id(412)).operation(payment());
    let p = Rpc::new([pending(), confirmed()])
        .client()
        .classic_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, input.clone()).await.unwrap();
    let saved: TransactionInput = required(&ctx, CLASSIC_TRANSACTION_INPUT_STEP_ID).unwrap();
    assert_eq!(input.builder(), saved.builder());
    assert_eq!(saved.config.signers.envelopes.len(), 1)
}

#[tokio::test]
async fn builds_with_rpc_sequence() {
    let source = signer().public_key();
    let rpc = Rpc::new([
        support::batch([support::account(source.clone(), 32)]),
        pending(),
        confirmed(),
    ]);
    let p = rpc.client().classic_pipeline();
    let ctx = p.context();
    let output = p
        .run_with(
            &ctx,
            TransactionConfig::signed_by(&signer()).operation(payment()),
        )
        .await
        .unwrap();
    let build: BuildTransactionInput = required(&ctx, "classic-transaction-build-input").unwrap();
    assert!(build.rpc.is_some());
    assert_eq!(build.transaction.source, source.into());
    assert_eq!(
        rpc.called(),
        ["getLedgerEntries", "sendTransaction", "getTransaction"]
    );
    let TransactionEnvelope::Tx(submission) = sent(&rpc, 1) else {
        panic!()
    };
    assert_eq!(submission.tx.seq_num, SequenceNumber(33));
    assert_eq!(submission.signatures.len(), 1);
    assert_eq!(output.fee_charged, 125);
    assert_eq!(output.operations[0].operation, OperationType::Payment);
}

#[tokio::test]
async fn forwards_extra_signers() {
    let key = signer().signer_key();
    let rpc = Rpc::new([pending(), confirmed()]);
    rpc.client()
        .classic(cfg().extra_signer(key.clone()).operation(payment()))
        .await
        .unwrap();
    let TransactionEnvelope::Tx(tx) = sent(&rpc, 0) else {
        panic!()
    };
    let Preconditions::V2(p) = tx.tx.cond else {
        panic!()
    };
    assert_eq!(p.extra_signers.as_slice(), &[key]);
}

#[tokio::test]
async fn signing_inputs() {
    let p = Rpc::new([pending(), confirmed()])
        .client()
        .classic_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, cfg().operation(payment())).await.unwrap();
    let req: SignEnvelopeInput = required(&ctx, "classic-transaction-sign-envelope-input").unwrap();
    assert_eq!(req.passphrase, TESTNET);
    assert_eq!(req.requirements[0].address, signer().public_key());
    assert_eq!(req.signers.envelopes.len(), 1);
    assert!(signatures(&req.transaction).is_empty());
}

#[tokio::test]
async fn forwards_signed_envelope_and_options() {
    let p = Rpc::new([pending(), confirmed()])
        .client()
        .classic_pipeline();
    let ctx = p.context();
    let mut config = cfg();
    config.send.use_transaction_timeout = false;
    p.run_with(&ctx, config.operation(payment())).await.unwrap();
    let send: SendTransactionInput = required(&ctx, "sign-envelope-to-send-transaction").unwrap();
    assert_eq!(signatures(&send.transaction).len(), 1);
    assert!(!send.options.use_transaction_timeout)
}

#[tokio::test]
async fn classic_requirements_see_original_transaction() {
    let p = Rpc::new([pending(), confirmed()])
        .client()
        .classic_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, cfg().operation(payment())).await.unwrap();
    let built: TransactionEnvelope = required(&ctx, BUILD_TRANSACTION_STEP_ID).unwrap();
    let for_signing: TransactionEnvelope =
        required(&ctx, "build-to-envelope-signing-requirements").unwrap();
    assert_eq!(built, for_signing)
}

#[tokio::test]
async fn preserves_hash_memo() {
    let rpc = Rpc::new([pending(), confirmed()]);
    rpc.client()
        .classic(cfg().memo(Memo::Hash(Hash([1; 32]))).operation(payment()))
        .await
        .unwrap();
    let TransactionEnvelope::Tx(inner) = sent(&rpc, 0) else {
        panic!()
    };
    assert_eq!(inner.tx.memo, Memo::Hash(Hash([1; 32])));
}

#[tokio::test]
async fn preserves_text_memo() {
    let rpc = Rpc::new([pending(), confirmed()]);
    let memo = tx::text_memo("café").unwrap();
    rpc.client()
        .classic(cfg().memo(memo.clone()).operation(payment()))
        .await
        .unwrap();
    let TransactionEnvelope::Tx(inner) = sent(&rpc, 0) else {
        panic!()
    };
    assert_eq!(inner.tx.memo, memo);
}

#[tokio::test]
async fn preserves_return_memo() {
    let rpc = Rpc::new([pending(), confirmed()]);
    rpc.client()
        .classic(cfg().memo(Memo::Return(Hash([2; 32]))).operation(payment()))
        .await
        .unwrap();
    let TransactionEnvelope::Tx(inner) = sent(&rpc, 0) else {
        panic!()
    };
    assert_eq!(inner.tx.memo, Memo::Return(Hash([2; 32])));
}

#[tokio::test]
async fn required_typed_output() {
    let p = Rpc::new([pending(), confirmed()])
        .client()
        .classic_pipeline();
    let ctx = p.context();
    p.run_with(&ctx, cfg().operation(payment())).await.unwrap();
    let submitted: Submission = required(&ctx, SEND_TRANSACTION_STEP_ID).unwrap();
    assert_eq!(submitted.ledger, 411)
}

#[test]
fn missing_typed_output() {
    let p = Rpc::default().client().classic_pipeline();
    let err = required::<Submission>(&p.context(), SEND_TRANSACTION_STEP_ID).unwrap_err();
    assert!(err.is(GEN_000));
    assert!(err.message.contains(SEND_TRANSACTION_STEP_ID))
}

#[tokio::test]
async fn classic_with_timeout_and_extra_signature() {
    let rpc = Rpc::new([pending(), confirmed()]);
    let second = LocalSigner::from_seed([1; 32]);
    let signers = Signers::from(signer()).with_keypair(second.clone());
    let config = cfg()
        .extra_signer(second.signer_key())
        .timeout(90)
        .with_signers(signers);
    let now = tx::unix_seconds();
    rpc.client()
        .classic(config.operation(payment()))
        .await
        .unwrap();
    let transaction = sent(&rpc, 0);
    assert_eq!(signatures(&transaction).len(), 2);
    assert!(tx::timeout_seconds(&transaction, now).unwrap() >= 90)
}

#[tokio::test]
async fn classic_with_zero_timeout() {
    let rpc = Rpc::new([pending(), confirmed()]);
    rpc.client()
        .classic(cfg().timeout(0).operation(payment()))
        .await
        .unwrap();
    assert_eq!(tx::timeout_seconds(&sent(&rpc, 0), 0), None)
}

#[tokio::test]
async fn rejects_classic_resources_before_rpc() {
    let rpc = Rpc::default();
    let err = rpc
        .client()
        .classic(cfg().resources(padding(100)).operation(payment()))
        .await
        .unwrap_err();
    assert!(err.is(RES_005));
    assert!(rpc.called().is_empty())
}

#[tokio::test]
async fn retains_signing_failure() {
    let rpc = Rpc::default();
    let err = rpc
        .client()
        .classic(cfg().with_signers(Signers::default()).operation(payment()))
        .await
        .unwrap_err();
    assert!(err.is(SEN_002));
    assert!(rpc.called().is_empty())
}
