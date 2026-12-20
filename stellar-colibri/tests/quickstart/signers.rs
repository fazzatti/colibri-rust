use super::*;
use stellar_colibri::{
    TransactionBuilder, processes::envelope_signing_requirements, send_transaction, sign_envelope,
    signer::*,
};
async fn install(c: &Client, account: &LocalSigner, key: SignerKey) -> TestResult {
    let options = SetOptionsOp {
        low_threshold: Some(1),
        med_threshold: Some(1),
        high_threshold: Some(1),
        signer: Some(Signer { key, weight: 1 }),
        ..Default::default()
    };
    c.classic(
        TransactionConfig::signed_by(account).operation(op(OperationBody::SetOptions(options))),
    )
    .await?;
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn hash_x() -> TestResult {
    let c = client();
    let account = funded(&c).await?;
    let signer = HashXSigner::generate_random()?;
    install(&c, &account, signer.signer_key()).await?;
    signer.add_target(account.public_key());
    assert!(signer.signs_for(&account.address()));
    let signers = Signers::default().with_envelope(signer);
    let result = c
        .classic(
            TransactionConfig::new(account.public_key())
                .with_signers(signers)
                .operation(data("colibri-hash-x")),
        )
        .await?;
    assert!(!result.submission.hash.is_empty());
    assert_eq!(
        signatures(&result.submission.response.envelope_xdr).len(),
        1
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn signed_payload() -> TestResult {
    let c = client();
    let account = funded(&c).await?;
    let signer = Ed25519SignedPayloadSigner::from_payload(
        LocalSigner::generate_random(),
        stellar_colibri::generate_random_salt(),
    )?;
    install(&c, &account, signer.signer_key()).await?;
    signer.add_target(account.public_key());
    assert!(signer.signs_for(&account.address()));
    let signers = Signers::default().with_envelope(signer);
    let result = c
        .classic(
            TransactionConfig::new(account.public_key())
                .with_signers(signers)
                .operation(data("colibri-signed-payload")),
        )
        .await?;
    assert!(!result.submission.hash.is_empty());
    assert_eq!(
        signatures(&result.submission.response.envelope_xdr).len(),
        1
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn pre_authorized() -> TestResult {
    let c = client();
    let account = funded(&c).await?;
    let source = account.public_key();
    let seq = c.ledger_entries().account(&source).await?.seq_num.0;
    let tx = TransactionBuilder::new(source.clone())
        .operation(data("colibri-preauth"))
        .timeout(120)
        .sequence(seq + 1)
        .build()?;
    let signer = PreAuthorizedTransactionSigner::from_transaction(&tx, c.passphrase())?;
    install(&c, &account, signer.signer_key()).await?;
    signer.add_target(source);
    let signers = Signers::default().with_preauthorization(signer);
    let authorized = sign_envelope(
        &tx,
        &envelope_signing_requirements(&tx),
        &signers,
        c.passphrase(),
    )
    .await?;
    assert!(signatures(&authorized).is_empty());
    let result = send_transaction(&authorized, c.rpc(), c.passphrase(), Default::default()).await?;
    assert!(!result.hash.is_empty());
    Ok(())
}
