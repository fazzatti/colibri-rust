use super::*;
use stellar_colibri::{
    TransactionBuilder, TransactionPlugin, plugins::*, steps::SendTransactionInput,
    strkey::muxed_account,
};
async fn setting(c: &Client, value: &[u8]) -> SetupResult<LocalSigner> {
    let user = funded(c).await?;
    let set = op(OperationBody::ManageData(ManageDataOp {
        data_name: String64(SEP29_MEMO_REQUIRED_DATA_NAME.try_into()?),
        data_value: Some(DataValue(value.try_into()?)),
    }));
    c.classic(signed(&user).operation(set)).await?;
    Ok(user)
}
fn pay(to: &LocalSigner) -> Operation {
    op(OperationBody::Payment(PaymentOp {
        destination: to.public_key().into(),
        asset: Asset::Native,
        amount: 10_000_000,
    }))
}
fn envelope(ops: Vec<Operation>) -> TransactionEnvelope {
    TransactionBuilder::new(LocalSigner::generate_random().public_key())
        .sequence(0)
        .operations(ops)
        .build()
        .unwrap()
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn payment() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let tx = envelope(vec![pay(&to)]);
    let original = tx.clone();
    let error = check_memo_required(&tx, c.rpc()).await.unwrap_err();
    assert!(error.is(PLG_SEP29_004));
    assert_eq!(
        error.data().unwrap()["destination"],
        to.public_key().to_string()
    );
    assert_eq!(tx, original);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn path_send() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let payment = PathPaymentStrictSendOp {
        destination: to.public_key().into(),
        send_amount: 1,
        dest_min: 1,
        ..Default::default()
    };
    let tx = envelope(vec![op(OperationBody::PathPaymentStrictSend(payment))]);
    let original = tx.clone();
    assert!(
        check_memo_required(&tx, c.rpc())
            .await
            .unwrap_err()
            .is(PLG_SEP29_004)
    );
    assert_eq!(tx, original);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn path_receive() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let payment = PathPaymentStrictReceiveOp {
        destination: to.public_key().into(),
        send_max: 1,
        dest_amount: 1,
        ..Default::default()
    };
    let tx = envelope(vec![op(OperationBody::PathPaymentStrictReceive(payment))]);
    let original = tx.clone();
    assert!(
        check_memo_required(&tx, c.rpc())
            .await
            .unwrap_err()
            .is(PLG_SEP29_004)
    );
    assert_eq!(tx, original);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn account_merge() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let tx = envelope(vec![op(OperationBody::AccountMerge(
        to.public_key().into(),
    ))]);
    let original = tx.clone();
    assert!(
        check_memo_required(&tx, c.rpc())
            .await
            .unwrap_err()
            .is(PLG_SEP29_004)
    );
    assert_eq!(tx, original);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn ascii_and_missing() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let zero = setting(&c, b"0").await?;
    let two = setting(&c, b"11").await?;
    let empty = setting(&c, b"").await?;
    let funded_only = funded(&c).await?;
    let mut ops = vec![
        pay(&zero),
        pay(&two),
        pay(&empty),
        pay(&funded_only),
        pay(&LocalSigner::generate_random()),
    ];
    check_memo_on_network(&envelope(ops.clone()), c.network()).await?;
    ops.extend([pay(&to), pay(&to)]);
    let error = check_memo_on_network(&envelope(ops), c.network())
        .await
        .unwrap_err();
    assert!(error.is(PLG_SEP29_004));
    assert_eq!(error.data().unwrap()["operationIndex"], 5);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn hundred_slots() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let mut ops = vec![pay(&LocalSigner::generate_random()); 99];
    ops.push(pay(&to));
    let tx = envelope(ops);
    assert_eq!(memo_destinations(&tx).len(), 2);
    let error = check_memo_required(&tx, c.rpc()).await.unwrap_err();
    assert_eq!(error.data().unwrap()["operationIndex"], 99);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn muxed() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let actor = funded(&c).await?;
    let result = c
        .native_xlm()
        .with_plugin(Sep29Plugin)
        .transfer(muxed_account(&to.public_key(), 29), "1", signed(&actor))
        .await?;
    assert_eq!(
        transaction_memo(&result.submission.response.envelope_xdr),
        &Memo::None
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn reject_before_sequence_consumed() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let actor = funded(&c).await?;
    let before = c
        .ledger_entries()
        .account(&actor.public_key())
        .await?
        .seq_num
        .clone();
    let err = c
        .classic_pipeline()
        .with_plugin(Sep29Plugin)
        .run(signed(&actor).operation(pay(&to)))
        .await
        .unwrap_err();
    assert!(err.is(PLG_SEP29_004));
    assert_eq!(
        c.ledger_entries()
            .account(&actor.public_key())
            .await?
            .seq_num,
        before
    );
    c.classic(signed(&actor).operation(pay(&to))).await?;
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn zero_id() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let actor = funded(&c).await?;
    let asset = c
        .native_xlm()
        .with_plugin(Sep29Plugin)
        .with_plugin(FeeBumpPlugin::signed_by(&actor, 200));
    let receipt = asset
        .transfer(to.public_key(), "1", signed(&actor).memo(Memo::Id(0)))
        .await?;
    let env = &receipt.submission.response.envelope_xdr;
    assert!(tx::is_fee_bump(env));
    assert_eq!(transaction_memo(env), &Memo::Id(0));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn empty_text() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let actor = funded(&c).await?;
    let asset = c
        .native_xlm()
        .with_plugin(Sep29Plugin)
        .with_plugin(FeeBumpPlugin::signed_by(&actor, 200));
    let receipt = asset
        .transfer(
            to.public_key(),
            "1",
            signed(&actor).memo(tx::text_memo("")?),
        )
        .await?;
    let env = &receipt.submission.response.envelope_xdr;
    assert!(tx::is_fee_bump(env));
    assert_eq!(transaction_memo(env), &tx::text_memo("")?);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn recipient_text() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let actor = funded(&c).await?;
    let asset = c
        .native_xlm()
        .with_plugin(Sep29Plugin)
        .with_plugin(FeeBumpPlugin::signed_by(&actor, 200));
    let memo = tx::text_memo("recipient reference")?;
    let receipt = asset
        .transfer(to.public_key(), "1", signed(&actor).memo(memo.clone()))
        .await?;
    let env = &receipt.submission.response.envelope_xdr;
    assert!(tx::is_fee_bump(env));
    assert_eq!(transaction_memo(env), &memo);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn memo_hash() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let actor = funded(&c).await?;
    let asset = c
        .native_xlm()
        .with_plugin(Sep29Plugin)
        .with_plugin(FeeBumpPlugin::signed_by(&actor, 200));
    let memo = Memo::Hash(Hash([3; 32]));
    let receipt = asset
        .transfer(to.public_key(), "1", signed(&actor).memo(memo.clone()))
        .await?;
    let env = &receipt.submission.response.envelope_xdr;
    assert!(tx::is_fee_bump(env));
    assert_eq!(transaction_memo(env), &memo);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn return_hash() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let actor = funded(&c).await?;
    let asset = c
        .native_xlm()
        .with_plugin(Sep29Plugin)
        .with_plugin(FeeBumpPlugin::signed_by(&actor, 200));
    let memo = Memo::Return(Hash([4; 32]));
    let receipt = asset
        .transfer(to.public_key(), "1", signed(&actor).memo(memo.clone()))
        .await?;
    let env = &receipt.submission.response.envelope_xdr;
    assert!(tx::is_fee_bump(env));
    assert_eq!(transaction_memo(env), &memo);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn before_fee_bump() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let actor = funded(&c).await?;
    let channel = funded(&c).await?;
    let plugin = ChannelAccountsPlugin::new([channel.clone().into()]);
    let asset = c
        .native_xlm()
        .with_plugin(plugin.clone())
        .with_plugin(Sep29Plugin)
        .with_plugin(FeeBumpPlugin::signed_by(&actor, 200));
    let err = asset
        .transfer(to.public_key(), "1", signed(&actor))
        .await
        .unwrap_err();
    assert!(err.is(PLG_SEP29_004));
    assert_eq!(plugin.pool.stats().active, 0);
    let result = asset
        .transfer(to.public_key(), "1", signed(&actor).memo(Memo::Id(29)))
        .await?;
    let TransactionEnvelope::TxFeeBump(env) = result.submission.response.envelope_xdr else {
        panic!()
    };
    assert_eq!(tx::inner(&env).tx.memo, Memo::Id(29));
    assert_eq!(
        tx::inner(&env).tx.source_account,
        channel.public_key().into()
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn after_fee_bump() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let actor = funded(&c).await?;
    let channel = funded(&c).await?;
    let plugin = ChannelAccountsPlugin::new([channel.clone().into()]);
    let asset = c
        .native_xlm()
        .with_plugin(plugin.clone())
        .with_plugin(FeeBumpPlugin::signed_by(&actor, 200))
        .with_plugin(Sep29Plugin);
    let err = asset
        .transfer(to.public_key(), "1", signed(&actor))
        .await
        .unwrap_err();
    assert!(err.is(PLG_SEP29_004));
    assert_eq!(plugin.pool.stats().active, 0);
    let result = asset
        .transfer(to.public_key(), "1", signed(&actor).memo(Memo::Id(29)))
        .await?;
    let TransactionEnvelope::TxFeeBump(env) = result.submission.response.envelope_xdr else {
        panic!()
    };
    assert_eq!(tx::inner(&env).tx.memo, Memo::Id(29));
    assert_eq!(
        tx::inner(&env).tx.source_account,
        channel.public_key().into()
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn signed_bytes_unchanged() -> TestResult {
    let c = client();
    let actor = funded(&c).await?;
    let to = funded(&c).await?;
    let unsigned = c
        .build(
            &TransactionBuilder::new(actor.public_key())
                .operation(pay(&to))
                .timeout(60),
        )
        .await?;
    let signed = actor.sign_envelope(&unsigned, c.passphrase())?;
    let input = SendTransactionInput {
        transaction: signed.clone(),
        client: c.clone(),
        options: Default::default(),
    };
    let out = Sep29Plugin
        .before_send(input, &c.classic_pipeline().context())
        .await?;
    assert_eq!(out.transaction, signed);
    let receipt = c.send(&out.transaction).await?;
    assert_eq!(receipt.response.envelope_xdr, signed);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn classic_forwards_memo_zero() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let user = funded(&c).await?;
    let send = c.classic_pipeline().with_plugin(Sep29Plugin);
    let receipt = send
        .run(signed(&user).memo(Memo::Id(0)).operation(pay(&to)))
        .await?;
    let env = &receipt.submission.response.envelope_xdr;
    assert!(matches!(env, TransactionEnvelope::Tx(_)));
    assert_eq!(transaction_memo(env), &Memo::Id(0));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn classic_forwards_empty_memo_text() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let user = funded(&c).await?;
    let send = c.classic_pipeline().with_plugin(Sep29Plugin);
    let receipt = send
        .run(signed(&user).memo(tx::text_memo("")?).operation(pay(&to)))
        .await?;
    assert_eq!(
        transaction_memo(&receipt.submission.response.envelope_xdr),
        &tx::text_memo("")?
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn classic_forwards_recipient_reference() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let user = funded(&c).await?;
    let send = c.classic_pipeline().with_plugin(Sep29Plugin);
    let memo = tx::text_memo("recipient reference")?;
    let receipt = send
        .run(signed(&user).memo(memo.clone()).operation(pay(&to)))
        .await?;
    assert_eq!(
        transaction_memo(&receipt.submission.response.envelope_xdr),
        &memo
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn classic_forwards_memo_hash() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let user = funded(&c).await?;
    let send = c.classic_pipeline().with_plugin(Sep29Plugin);
    let receipt = send
        .run(
            signed(&user)
                .memo(Memo::Hash(Hash([3; 32])))
                .operation(pay(&to)),
        )
        .await?;
    assert_eq!(
        transaction_memo(&receipt.submission.response.envelope_xdr),
        &Memo::Hash(Hash([3; 32]))
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn classic_forwards_return_hash() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let user = funded(&c).await?;
    let send = c.classic_pipeline().with_plugin(Sep29Plugin);
    let receipt = send
        .run(
            signed(&user)
                .memo(Memo::Return(Hash([4; 32])))
                .operation(pay(&to)),
        )
        .await?;
    assert_eq!(
        transaction_memo(&receipt.submission.response.envelope_xdr),
        &Memo::Return(Hash([4; 32]))
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn guard_before_fee_bump_reads_classic_payment_memo() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let user = funded(&c).await?;
    let send = c
        .classic_pipeline()
        .with_plugin(Sep29Plugin)
        .with_plugin(FeeBumpPlugin::signed_by(&user, 100));
    let rejected = send
        .run(signed(&user).operation(pay(&to)))
        .await
        .unwrap_err();
    assert!(rejected.is(PLG_SEP29_004));
    let confirmed = send
        .run(signed(&user).memo(Memo::Id(0)).operation(pay(&to)))
        .await?;
    assert!(tx::is_fee_bump(&confirmed.submission.response.envelope_xdr));
    assert_eq!(
        transaction_memo(&confirmed.submission.response.envelope_xdr),
        &Memo::Id(0)
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn guard_after_fee_bump_reads_inner_payment_memo() -> TestResult {
    let c = client();
    let to = setting(&c, b"1").await?;
    let user = funded(&c).await?;
    let send = c
        .classic_pipeline()
        .with_plugin(FeeBumpPlugin::signed_by(&user, 100))
        .with_plugin(Sep29Plugin);
    let rejected = send
        .run(signed(&user).operation(pay(&to)))
        .await
        .unwrap_err();
    assert!(rejected.is(PLG_SEP29_004));
    let confirmed = send
        .run(signed(&user).memo(Memo::Id(0)).operation(pay(&to)))
        .await?;
    assert!(tx::is_fee_bump(&confirmed.submission.response.envelope_xdr));
    assert_eq!(
        transaction_memo(&confirmed.submission.response.envelope_xdr),
        &Memo::Id(0)
    );
    Ok(())
}
