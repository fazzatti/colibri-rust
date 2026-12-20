use super::*;
use std::time::Duration;
use stellar_colibri::signer::transaction_hash;
use support::{deep_envelope, pending, submitted};
fn missing() -> Value {
    json!({"status":"NOT_FOUND"})
}
fn hash() -> String {
    hex::encode(transaction_hash(&tx(), "net").unwrap())
}

#[tokio::test(start_paused = true)]
async fn send_then_confirm() {
    let rpc = Rpc::new([
        json!({"status":"PENDING","hash":hash()}),
        submitted(&tx(), ScVal::U32(123)),
    ]);
    let result = send_transaction(&tx(), &rpc.rpc(), "net", SendOptions::default())
        .await
        .unwrap();
    assert_eq!(rpc.called(), ["sendTransaction", "getTransaction"]);
    assert_eq!(rpc.params(0), json!({"transaction":text(&tx())}));
    assert_eq!(rpc.params(1), json!({"hash":hash()}));
    assert_eq!(result.hash, hash());
    assert_eq!(result.return_value, Some(ScVal::U32(123)));
    assert_eq!((result.ledger, result.created_at), (411, 1700000000));
    assert_eq!(result.response.envelope_xdr, tx());
}

#[tokio::test(start_paused = true)]
async fn override_expired_transaction_timeout() {
    let e = TransactionBuilder::new(AccountId::default())
        .operation(op(vec![]))
        .sequence(1)
        .timeout(2)
        .build_at(5)
        .unwrap();
    let rpc = Rpc::new([pending(), missing(), submitted(&e, ScVal::Void)]);
    let options = SendOptions {
        use_transaction_timeout: false,
        ..Default::default()
    };
    let result = send_transaction(&e, &rpc.rpc(), "net", options)
        .await
        .unwrap();
    assert_eq!(result.return_value, Some(ScVal::Void));
    assert_eq!(
        rpc.called(),
        ["sendTransaction", "getTransaction", "getTransaction"]
    );
}

#[tokio::test(start_paused = true)]
async fn timeout_must_be_at_least_one_second() {
    let options = SendOptions {
        timeout: Duration::from_millis(999),
        ..Default::default()
    };
    let err = send_transaction(&tx(), &Rpc::default().rpc(), "net", options)
        .await
        .unwrap_err();
    assert!(err.is(STX_003))
}

#[tokio::test(start_paused = true)]
async fn polling_interval_must_be_at_least_100ms() {
    let options = SendOptions {
        wait_interval: Duration::from_millis(99),
        ..Default::default()
    };
    let err = send_transaction(&tx(), &Rpc::default().rpc(), "net", options)
        .await
        .unwrap_err();
    assert!(err.is(STX_004))
}

#[tokio::test(start_paused = true)]
async fn transport_failure_carries_reconciliation_hash() {
    let rpc = Rpc::default();
    rpc.push(Err(GEN_000.failure()));
    let err = send_transaction(&tx(), &rpc.rpc(), "net", SendOptions::default())
        .await
        .unwrap_err();
    assert!(err.is(STX_002));
    assert_eq!(err.data().unwrap()["txHash"], hash());
    assert_eq!(rpc.called(), ["sendTransaction"]);
}

#[tokio::test(start_paused = true)]
async fn duplicate_is_not_sent_twice() {
    let rpc = Rpc::new([json!({"status":"DUPLICATE"})]);
    let err = rpc.client().send(&tx()).await.unwrap_err();
    assert!(err.is(STX_005));
    assert_eq!(rpc.called(), ["sendTransaction"])
}

#[tokio::test(start_paused = true)]
async fn caller_decides_whether_to_retry() {
    let rpc = Rpc::new([json!({"status":"TRY_AGAIN_LATER"})]);
    assert!(rpc.client().send(&tx()).await.unwrap_err().is(STX_006));
    assert_eq!(rpc.called(), ["sendTransaction"]);
}

#[tokio::test(start_paused = true)]
async fn rejected_preserves_transaction_error() {
    let xdr = TransactionResult {
        result: TransactionResultResult::TxBadSeq,
        ..Default::default()
    };
    let raw = json!({"status":"ERROR","errorResultXdr":text(&xdr),"diagnosticEventsXdr":[text(&root()),"broken"]});
    let rpc = Rpc::new([raw.clone()]);
    let err = rpc.client().send(&tx()).await.unwrap_err();
    assert!(err.is(STX_007));
    assert_eq!(err.data().unwrap()["errorResult"], json!(["txBadSeq"]));
    let cause = FailedSubmission::from_error(&err).unwrap();
    assert_eq!(cause.result.as_ref(), Some(&xdr));
    assert_eq!(cause.diagnostic_events, [root()]);
    assert_eq!(cause.response, raw);
    assert!(cause.to_string().contains(&cause.hash));
}

#[tokio::test(start_paused = true)]
async fn unrecognized_initial_status() {
    let rpc = Rpc::new([json!({"status":"NEW"})]);
    let err = rpc.client().send(&tx()).await.unwrap_err();
    assert!(err.is(STX_008));
    assert_eq!(err.data().unwrap()["status"], "NEW")
}

#[tokio::test(start_paused = true)]
async fn unrecognized_polling_status() {
    let rpc = Rpc::new([pending(), json!({"status":"OTHER"})]);
    let err = rpc.client().send(&tx()).await.unwrap_err();
    assert!(err.is(STX_008));
    assert_eq!(err.data().unwrap()["status"], "OTHER")
}

#[tokio::test(start_paused = true)]
async fn failure_to_poll() {
    let rpc = Rpc::new([pending()]);
    rpc.push(Err(GEN_000.failure()));
    let err = rpc.client().send(&tx()).await.unwrap_err();
    assert!(err.is(STX_009));
    assert_eq!(rpc.called(), ["sendTransaction", "getTransaction"]);
}

#[tokio::test(start_paused = true)]
async fn failed_preserves_metadata() {
    let result = TransactionResult {
        result: TransactionResultResult::TxFailed(Default::default()),
        ..Default::default()
    };
    let meta = support::meta(None);
    let rpc = Rpc::new([
        pending(),
        json!({"status":"FAILED","resultXdr":text(&result),"resultMetaXdr":text(&meta)}),
    ]);
    let err = rpc.client().send(&tx()).await.unwrap_err();
    assert!(err.is(STX_010));
    let cause = FailedSubmission::from_error(&err).unwrap();
    assert_eq!(cause.result.as_ref(), Some(&result));
    assert_eq!(cause.result_meta.as_ref(), Some(&meta));
    assert_eq!(cause.failure.transaction_code.as_deref(), Some("txFailed"))
}

#[tokio::test(start_paused = true)]
async fn expired_polls_once() {
    let envelope = TransactionBuilder::new(AccountId::default())
        .operation(op(vec![]))
        .sequence(1)
        .timeout(1)
        .build_at(0)
        .unwrap();
    let rpc = Rpc::new([pending(), missing()]);
    assert!(rpc.client().send(&envelope).await.unwrap_err().is(STX_011));
    assert_eq!(rpc.called(), ["sendTransaction", "getTransaction"]);
}

#[tokio::test(start_paused = true)]
async fn repeated_not_found_until_deadline() {
    let rpc = Rpc::new([pending(), missing(), missing(), missing()]);
    let options = SendOptions {
        timeout: Duration::from_secs(1),
        wait_interval: Duration::from_millis(610),
        ..Default::default()
    };
    let before = tokio::time::Instant::now();
    let err = send_transaction(&tx(), &rpc.rpc(), "net", options)
        .await
        .unwrap_err();
    assert!(err.is(STX_011));
    assert_eq!(before.elapsed(), Duration::from_secs(1));
    assert_eq!(
        rpc.called(),
        [
            "sendTransaction",
            "getTransaction",
            "getTransaction",
            "getTransaction"
        ]
    );
    assert_eq!(err.data().unwrap()["txHash"], hash());
}

#[tokio::test(start_paused = true)]
async fn failed_encoding_does_not_send() {
    let rpc = Rpc::default();
    assert!(
        rpc.client()
            .send(&deep_envelope())
            .await
            .unwrap_err()
            .is(STX_002)
    );
    assert!(rpc.called().is_empty());
}

#[tokio::test(start_paused = true)]
async fn unexpected_acknowledgement_hash() {
    let rpc = Rpc::new([json!({"status":"PENDING","hash":"different"})]);
    assert!(rpc.client().send(&tx()).await.unwrap_err().is(STX_008));
    assert_eq!(rpc.called(), ["sendTransaction"]);
}

#[tokio::test(start_paused = true)]
async fn reconcile_without_sending() {
    let rpc = Rpc::new([missing(), submitted(&tx(), ScVal::Bool(true))]);
    let result = rpc
        .client()
        .reconcile(&tx(), SendOptions::default())
        .await
        .unwrap();
    assert_eq!(result.return_value, Some(ScVal::Bool(true)));
    assert_eq!(rpc.called(), ["getTransaction", "getTransaction"]);
}

#[tokio::test(start_paused = true)]
async fn invalid_reconciliation_options() {
    let options = SendOptions {
        timeout: Duration::ZERO,
        ..Default::default()
    };
    let err = Rpc::default()
        .client()
        .reconcile(&tx(), options)
        .await
        .unwrap_err();
    assert!(err.is(STX_003))
}

#[tokio::test(start_paused = true)]
async fn invalid_reconciliation_envelope() {
    let rpc = Rpc::default();
    assert!(
        rpc.client()
            .reconcile(&deep_envelope(), SendOptions::default())
            .await
            .unwrap_err()
            .is(HLP_XDR_09)
    );
    assert!(rpc.called().is_empty())
}

#[tokio::test(start_paused = true)]
async fn malformed_success() {
    let rpc = Rpc::new([pending(), json!({"status":"SUCCESS"})]);
    let err = rpc.client().send(&tx()).await.unwrap_err();
    assert!(err.is(STX_009));
    assert!(FailedSubmission::from_error(&err).is_none());
}

#[tokio::test(start_paused = true)]
async fn malformed_optional_diagnostics_do_not_hide_rejection() {
    let rpc = Rpc::new([
        json!({"status":"ERROR","errorResultXdr":"bad","diagnosticEventsXdr":[false,"bad"]}),
    ]);
    let err = rpc.client().send(&tx()).await.unwrap_err();
    assert!(err.is(STX_007));
    let cause = FailedSubmission::from_error(&err).unwrap();
    assert!(cause.diagnostic_events.is_empty());
    assert!(cause.failure.transaction_code.is_none());
}

#[tokio::test]
async fn absent_acknowledgement_hash_uses_local_digest() {
    let rpc = Rpc::new([json!({"status":"PENDING"}), submitted(&tx(), ScVal::Void)]);
    let result = send_transaction(&tx(), &rpc.rpc(), "net", SendOptions::default())
        .await
        .unwrap();
    assert_eq!(result.hash, hash());
    assert_eq!(rpc.params(1), json!({"hash":hash()}))
}
