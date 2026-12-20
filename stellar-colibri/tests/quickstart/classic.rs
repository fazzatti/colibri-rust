use super::*;
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn create_pipeline() -> TestResult {
    let c = client();
    let p = c.classic_pipeline();
    assert_eq!(p.id(), "ClassicTransactionPipeline");
    let network = c.rpc().network().await?;
    assert_eq!(network.passphrase, c.passphrase());
    eprintln!("Stellar protocol {}", network.protocol_version);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn submit_set_options() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let input = TransactionConfig::signed_by(&user)
        .operation(op(OperationBody::SetOptions(Default::default())));
    let outcome = c.classic(input).await?;
    assert_eq!(
        outcome.operations[0].result,
        OperationResultTr::SetOptions(SetOptionsResult::Success)
    );
    assert_eq!(outcome.submission.hash.len(), 64);
    assert_eq!(
        outcome.submission.response.result_xdr.fee_charged,
        outcome.fee_charged
    );
    assert!(outcome.fee_charged > 0);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn ordered_claimable_balance_response() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let claimant = Claimant::ClaimantTypeV0(ClaimantV0 {
        destination: user.public_key(),
        predicate: ClaimPredicate::Unconditional,
    });
    let balance = op(OperationBody::CreateClaimableBalance(
        CreateClaimableBalanceOp {
            asset: Asset::Native,
            amount: 10_000_000,
            claimants: vec![claimant].try_into()?,
        },
    ));
    let input = TransactionConfig::signed_by(&user)
        .operations([op(OperationBody::SetOptions(Default::default())), balance]);
    let response = c.classic(input).await?;
    assert_eq!(response.operations[0].operation, OperationType::SetOptions);
    let OperationResultTr::CreateClaimableBalance(CreateClaimableBalanceResult::Success(id)) =
        &response.operations[1].result
    else {
        panic!()
    };
    assert_eq!(
        c.ledger_entries().claimable_balance(id).await?.amount,
        10_000_000
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn muxed_source() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let source = stellar_colibri::strkey::muxed_account(&user.public_key(), 987);
    let input = TransactionConfig::new(source.clone())
        .with_signers(user)
        .operation(data("muxed-source"));
    let outcome = c.classic(input).await?;
    assert_eq!(
        tx::source(&outcome.submission.response.envelope_xdr),
        source
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn base_per_operation_from_string() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let fee = TransactionFee::from_inputs(Some("101"), None)?;
    let input = TransactionConfig::signed_by(&user)
        .fee(fee)
        .operations([data("legacy-1"), data("legacy-2")]);
    let result = c.classic(input).await?;
    assert_eq!(tx::total_fee(&result.submission.response.envelope_xdr), 202);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn base_per_operation() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let input = TransactionConfig::signed_by(&user)
        .fee(TransactionFee::Base(102))
        .operations([data("base-1"), data("base-2")]);
    let result = c.classic(input).await?;
    assert_eq!(tx::total_fee(&result.submission.response.envelope_xdr), 204);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn non_divisible_inclusion_fee() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let input = TransactionConfig::signed_by(&user)
        .fee(TransactionFee::Inclusion(205))
        .operations([data("inc-1"), data("inc-2")]);
    let result = c.classic(input).await?;
    assert_eq!(tx::total_fee(&result.submission.response.envelope_xdr), 205);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn maximum_fee() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let input = TransactionConfig::signed_by(&user)
        .fee(TransactionFee::Max(207))
        .operations([data("max-1"), data("max-2")]);
    let result = c.classic(input).await?;
    assert_eq!(tx::total_fee(&result.submission.response.envelope_xdr), 207);
    assert!(result.fee_charged <= 207);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn inclusion_timeout_extra_signer() -> TestResult {
    let c = client();
    let user = funded(&c).await?;
    let extra = LocalSigner::generate_random();
    let signers = stellar_colibri::Signers::from(user.clone()).with_keypair(extra.clone());
    let input = TransactionConfig::signed_by(&user)
        .with_signers(signers)
        .extra_signer(extra.signer_key())
        .timeout(180)
        .fee(TransactionFee::Inclusion(205))
        .operations([data("a"), data("b")]);
    let result = c.classic(input).await?;
    let tx = &result.submission.response.envelope_xdr;
    assert_eq!(tx::inclusion_fee(tx), 205);
    assert!(tx::timeout_seconds(tx, tx::unix_seconds()).unwrap() > 0);
    assert_eq!(stellar_colibri::signer::signatures(tx).len(), 2);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn quickstart_with_pinned_image_handles_friendbot_and_classic_payment() -> TestResult {
    let c = client();
    let sender = funded(&c).await?;
    let recipient = funded(&c).await?;
    let recipient_id = recipient.public_key();
    let payment = op(OperationBody::Payment(PaymentOp {
        destination: recipient_id.clone().into(),
        asset: Asset::Native,
        amount: 10_000_000,
    }));
    let before = c.ledger_entries().account(&recipient_id).await?.balance;
    let result = c.classic(signed(&sender).operation(payment)).await?;
    assert_eq!(result.submission.hash.len(), 64);
    assert_eq!(
        result.operations[0].result,
        OperationResultTr::Payment(PaymentResult::Success)
    );
    let after = c.ledger_entries().account(&recipient_id).await?.balance;
    assert_eq!(after - before, 10_000_000);
    Ok(())
}
