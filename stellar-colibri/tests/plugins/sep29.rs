use super::*;
fn memo_rule(user: &LocalSigner, value: &[u8]) -> LedgerEntryData {
    LedgerEntryData::Data(DataEntry {
        account_id: user.public_key(),
        data_name: String64(SEP29_MEMO_REQUIRED_DATA_NAME.try_into().unwrap()),
        data_value: DataValue(value.try_into().unwrap()),
        ..Default::default()
    })
}

#[test]
fn extracts_destinations() {
    let ops = [
        payment(key(3).public_key()),
        op(OperationBody::SetOptions(Default::default())),
        op(OperationBody::PathPaymentStrictSend(
            PathPaymentStrictSendOp {
                destination: key(4).public_key().into(),
                ..Default::default()
            },
        )),
        op(OperationBody::PathPaymentStrictReceive(
            PathPaymentStrictReceiveOp {
                destination: key(5).public_key().into(),
                ..Default::default()
            },
        )),
        op(OperationBody::AccountMerge(key(6).public_key().into())),
        payment(key(3).public_key()),
        payment(muxed_account(&payer().public_key(), 5)),
    ];
    let tx = cfg().operations(ops).builder().build().unwrap();
    assert_eq!(
        memo_destinations(&tx),
        [
            MemoDestination {
                destination: key(3).public_key(),
                operation_index: 0
            },
            MemoDestination {
                destination: key(4).public_key(),
                operation_index: 2
            },
            MemoDestination {
                destination: key(5).public_key(),
                operation_index: 3
            },
            MemoDestination {
                destination: key(6).public_key(),
                operation_index: 4
            }
        ]
    );
}

#[tokio::test]
async fn explicit_memo_preserved() {
    let tx = cfg()
        .memo(Memo::Id(0))
        .operation(payment(payer().public_key()))
        .builder()
        .build()
        .unwrap();
    let bytes = wire::encode(&tx).unwrap();
    check_memo_required(&tx, &Rpc::default().rpc())
        .await
        .unwrap();
    assert_eq!(wire::encode(&tx).unwrap(), bytes);
}

#[tokio::test]
async fn skips_muxed() {
    let tx = cfg()
        .operation(payment(muxed_account(&payer().public_key(), 5)))
        .builder()
        .build()
        .unwrap();
    check_memo_required(&tx, &Rpc::default().rpc())
        .await
        .unwrap()
}

#[tokio::test]
async fn irrelevant_operations() {
    let tx = cfg()
        .operation(op(OperationBody::SetOptions(Default::default())))
        .builder()
        .build()
        .unwrap();
    check_memo_on_network(&tx, &NetworkConfig::custom("x"))
        .await
        .unwrap()
}

#[tokio::test]
async fn invalid_xdr() {
    assert!(
        check_memo_xdr("malformed", &Rpc::default().rpc())
            .await
            .unwrap_err()
            .is(PLG_SEP29_001)
    )
}

#[tokio::test]
async fn invalid_network() {
    assert!(
        check_memo_on_network(&tx(), &NetworkConfig::custom("x"))
            .await
            .unwrap_err()
            .is(PLG_SEP29_002)
    )
}

#[tokio::test]
async fn failed_rpc() {
    let rpc = Rpc::default();
    rpc.push(Err(GEN_000.failure()));
    let error = check_memo_required(&tx(), &rpc.rpc()).await.unwrap_err();
    assert!(error.is(PLG_SEP29_003));
    assert_eq!(
        error.data().unwrap()["destinations"],
        json!([payer().public_key().to_string()])
    );
}

#[test]
fn identifiers() {
    assert_eq!(Sep29Plugin.id(), "Sep29Plugin");
    assert_eq!(SEP29_PLUGIN_TARGET, "send-transaction");
    assert_eq!(SEP29_MEMO_REQUIRED_DATA_NAME, "config.memo_required");
    assert_eq!(PLG_SEP29_004.condition, "MEMO_REQUIRED")
}

#[tokio::test]
async fn later_destination() {
    let rpc = Rpc::new([batch([memo_rule(&key(4), b"1"), memo_rule(&key(3), b"11")])]);
    let t = cfg()
        .operations([
            payment(key(3).public_key()),
            payment(payer().public_key()),
            payment(key(4).public_key()),
            payment(key(3).public_key()),
        ])
        .builder()
        .build()
        .unwrap();
    let e = check_memo_xdr(&wire::base64(&t).unwrap(), &rpc.rpc())
        .await
        .unwrap_err();
    assert!(e.is(PLG_SEP29_004));
    assert_eq!(e.data().unwrap()["operationIndex"], 2);
    assert_eq!(rpc.params(0)["keys"].as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn ignore_zero() {
    let rpc = Rpc::new([batch([memo_rule(&payer(), b"0")])]);
    let after = Sep29Plugin
        .before_send(send(rpc.client()), &client().classic_pipeline().context())
        .await
        .unwrap();
    assert_eq!(after.transaction, signed());
}

#[tokio::test]
async fn no_entry() {
    let rpc = Rpc::new([batch([])]);
    check_memo_required(&tx(), &rpc.rpc()).await.unwrap();
}

#[tokio::test]
async fn inner_requirement() {
    let rpc = Rpc::new([batch([memo_rule(&payer(), b"1")])]);
    let t = tx::wrap_fee_bump(&signed(), key(3).public_key(), 200).unwrap();
    assert!(
        check_memo_required(&t, &rpc.rpc())
            .await
            .unwrap_err()
            .is(PLG_SEP29_004)
    );
}

#[test]
fn legacy_memo() {
    let mut envelope = TransactionV0Envelope::default();
    envelope.tx.memo = Memo::Id(15);
    assert_eq!(
        transaction_memo(&TransactionEnvelope::TxV0(envelope)),
        &Memo::Id(15)
    )
}
