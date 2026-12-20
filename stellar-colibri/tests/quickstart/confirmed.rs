use super::*;
use serde_json::json;
use stellar_colibri::{
    EnvelopeSigner, Ledger, TransactionBuilder, contract::upload_operation, event::ledger_events,
    processes::FailedSubmission, strkey::muxed_account,
};
const WASM: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/sep57_identity_claims_contract.wasm");
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn upload_without_explicit_source() -> TestResult {
    let c = client();
    let source = funded(&c).await?;
    let extra = funded(&c).await?;
    let start = tx::unix_seconds();
    let config = jointly(&source, &extra)
        .fee(TransactionFee::Max(100_000_000))
        .timeout(60);
    let r = c.invoke(config.operation(upload_operation(WASM)?)).await?;
    let env = &r.response.envelope_xdr;
    assert_eq!(tx::source(env), source.public_key().into());
    assert_eq!(tx::operations(env)[0].source_account, None);
    assert_eq!(tx::total_fee(env), 100_000_000);
    assert!(tx::resource_fee(env) + 100 <= tx::total_fee(env));
    let deadline = tx::time_bounds(env).unwrap().max_time.0;
    assert!((start + 60..=tx::unix_seconds() + 60).contains(&deadline));
    assert!(r.response.result_xdr.fee_charged <= 100_000_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn upload_with_distinct_signer() -> TestResult {
    let c = client();
    let source = funded(&c).await?;
    let extra = funded(&c).await?;
    let start = tx::unix_seconds();
    let config = jointly(&source, &extra)
        .fee(TransactionFee::Max(100_000_000))
        .timeout(60);
    let mut op = upload_operation(WASM)?;
    op.source_account = Some(extra.public_key().into());
    let r = c.invoke(config.operation(op)).await?;
    let env = &r.response.envelope_xdr;
    assert_eq!(tx::source(env), source.public_key().into());
    assert_eq!(
        tx::operations(env)[0].source_account,
        Some(extra.public_key().into())
    );
    assert_eq!(tx::total_fee(env), 100_000_000);
    assert!(tx::resource_fee(env) + 100 <= tx::total_fee(env));
    let deadline = tx::time_bounds(env).unwrap().max_time.0;
    assert!((start + 60..=tx::unix_seconds() + 60).contains(&deadline));
    assert!(r.response.result_xdr.fee_charged <= 100_000_000);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn muxed_operation_source_preserved_through_node_rejection() -> TestResult {
    let c = client();
    let source = funded(&c).await?;
    let extra = funded(&c).await?;
    let mux = muxed_account(&extra.public_key(), 456);
    let mut op = upload_operation(WASM)?;
    op.source_account = Some(mux.clone());
    let config = jointly(&source, &extra)
        .fee(TransactionFee::Base(100_000_000))
        .timeout(60);
    let e = c.invoke(config.operation(op)).await.unwrap_err();
    assert!(e.is(STX_007), "{e:?}");
    assert_eq!(
        e.data().unwrap()["errorResult"],
        json!(["txSorobanInvalid"])
    );
    let failure = FailedSubmission::from_error(&e).unwrap();
    assert_eq!(
        tx::operations(&failure.envelope)[0].source_account,
        Some(mux)
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn fee_bump_below_total_then_archive() -> TestResult {
    let c = client();
    let source = funded(&c).await?;
    let extra = funded(&c).await?;
    let payment = op(OperationBody::Payment(PaymentOp {
        destination: extra.public_key().into(),
        asset: Asset::Native,
        amount: 100_000,
    }));
    let envelope = c
        .build(
            &TransactionBuilder::new(source.public_key())
                .timeout(60)
                .operations([payment, op(OperationBody::SetOptions(Default::default()))]),
        )
        .await?;
    let signed = source.sign_transaction(&envelope, c.passphrase()).await?;
    let outer = tx::wrap_fee_bump(&signed, extra.public_key(), 150)?;
    let signed = extra.sign_transaction(&outer, c.passphrase()).await?;
    let result = c.send(&signed).await?;
    let confirmed = &result.response.envelope_xdr;
    assert_eq!(tx::total_fee(confirmed), 450);
    let TransactionEnvelope::TxFeeBump(bump) = confirmed else {
        panic!()
    };
    assert_eq!(tx::inner(bump).tx.fee, 200);
    assert!(matches!(
        result.response.result_xdr.result,
        TransactionResultResult::TxFeeBumpInnerSuccess(_)
    ));
    let archive = c
        .rpc()
        .request(
            "getLedgers",
            json!({"startLedger":result.ledger,"pagination":{"limit":1}}),
        )
        .await?;
    let ledger = Ledger::from_json(archive["ledgers"][0].clone(), Some(c.passphrase()))?;
    let entry = ledger
        .transactions()?
        .into_iter()
        .find(|t| t.hash() == result.hash)
        .unwrap();
    assert!(entry.successful());
    assert_eq!(
        entry.result_code(),
        TransactionResultCode::TxFeeBumpInnerSuccess
    );
    assert_eq!(entry.to_envelope()?, confirmed);
    let events =
        ledger_events(ledger.meta()?, &[])?.collect::<stellar_colibri::Result<Vec<_>>>()?;
    let matched = events
        .iter()
        .filter(|e| e.tx_hash == result.hash)
        .collect::<Vec<_>>();
    assert!(!matched.is_empty());
    assert!(
        matched
            .iter()
            .all(|e| e.in_successful_contract_call == Some(true))
    );
    Ok(())
}
