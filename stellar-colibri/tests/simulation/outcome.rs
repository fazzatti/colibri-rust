use super::*;
use stellar_colibri::wire::XdrInput;
use support::{meta, submitted, transaction_response};
fn classic(result: TransactionResultResult) -> Submission {
    Submission::from_rpc(
        "hash",
        transaction_response(&tx(), result, TransactionMeta::V0(Default::default())),
    )
    .unwrap()
}
fn ok(ops: Vec<OperationResult>) -> TransactionResultResult {
    TransactionResultResult::TxSuccess(ops.try_into().unwrap())
}
fn fee_bump(result: InnerTransactionResultResult) -> TransactionResultResult {
    TransactionResultResult::TxFeeBumpInnerSuccess(InnerTransactionResultPair {
        result: InnerTransactionResult {
            result,
            ..Default::default()
        },
        ..Default::default()
    })
}

#[test]
fn successful_upload() {
    let s =
        Submission::from_rpc("hash", submitted(&tx(), values::bytes([18; 32]).unwrap())).unwrap();
    assert_eq!(s.wasm_hash().unwrap(), "12".repeat(32));
    assert_eq!(
        get_wasm_hash_from_meta(XdrInput::Base64(&text(&s.response.result_meta_xdr))).unwrap(),
        s.wasm_hash().unwrap()
    )
}

#[test]
fn malformed_upload_metadata() {
    assert!(
        get_wasm_hash_from_meta(XdrInput::Base64("?"))
            .unwrap_err()
            .is(HLP_GTR_01)
    )
}

#[test]
fn not_an_upload() {
    let s = Submission::from_rpc("hash", submitted(&tx(), ScVal::U32(0))).unwrap();
    assert!(s.wasm_hash().unwrap_err().is(HLP_GTR_04))
}

#[test]
fn pre_v4_upload() {
    let raw = transaction_response(
        &tx(),
        ok(vec![]),
        TransactionMeta::V3(TransactionMetaV3 {
            soroban_meta: Some(SorobanTransactionMeta {
                return_value: values::bytes([1; 32]).unwrap(),
                ..Default::default()
            }),
            ..Default::default()
        }),
    );
    let s = Submission::from_rpc("hash", raw).unwrap();
    assert_eq!(s.return_value, Some(values::bytes([1; 32]).unwrap()));
    assert!(s.wasm_hash().unwrap_err().is(HLP_GTR_04))
}

#[test]
fn successful_deployment() {
    let s = Submission::from_rpc(
        "hash",
        submitted(&tx(), ScVal::Address(ScAddress::Contract(id(3)))),
    )
    .unwrap();
    assert_eq!(s.contract_id().unwrap(), id(3));
    assert_eq!(
        get_contract_id_from_meta(XdrInput::Value(s.response.result_meta_xdr)).unwrap(),
        id(3)
    );
}

#[test]
fn account_is_not_a_contract() {
    let s = Submission::from_rpc(
        "hash",
        submitted(
            &tx(),
            ScVal::Address(ScAddress::Account(AccountId::default())),
        ),
    )
    .unwrap();
    assert!(s.contract_id().unwrap_err().is(HLP_GTR_03))
}

#[test]
fn malformed_contract_metadata() {
    assert!(
        get_contract_id_from_meta(XdrInput::Bytes(&[]))
            .unwrap_err()
            .is(HLP_GTR_02)
    )
}

#[test]
fn no_contract_return() {
    let s =
        Submission::from_rpc("hash", transaction_response(&tx(), ok(vec![]), meta(None))).unwrap();
    assert!(s.contract_id().unwrap_err().is(HLP_GTR_05))
}

#[test]
fn pre_v4_contract() {
    assert!(
        classic(ok(vec![]))
            .contract_id()
            .unwrap_err()
            .is(HLP_GTR_05)
    )
}

#[test]
fn mixed_operation_outcomes_retain_order_and_typed_payloads() {
    use OperationResult::OpInner as inner;
    use OperationResultTr::*;
    let submission = classic(ok(vec![
        inner(CreateAccount(CreateAccountResult::Success)),
        inner(Payment(PaymentResult::Success)),
        inner(PathPaymentStrictReceive(
            PathPaymentStrictReceiveResult::Success(Default::default()),
        )),
        inner(ManageSellOffer(ManageSellOfferResult::Success(
            Default::default(),
        ))),
        inner(CreatePassiveSellOffer(ManageSellOfferResult::Success(
            Default::default(),
        ))),
        inner(SetOptions(SetOptionsResult::Success)),
        inner(ChangeTrust(ChangeTrustResult::Success)),
        inner(AllowTrust(AllowTrustResult::Success)),
        inner(AccountMerge(AccountMergeResult::Success(518))),
        inner(Inflation(InflationResult::Success(Default::default()))),
        inner(ManageData(ManageDataResult::Success)),
        inner(BumpSequence(BumpSequenceResult::Success)),
        inner(ManageBuyOffer(ManageBuyOfferResult::Success(
            Default::default(),
        ))),
        inner(PathPaymentStrictSend(PathPaymentStrictSendResult::Success(
            Default::default(),
        ))),
        inner(CreateClaimableBalance(
            CreateClaimableBalanceResult::Success(ClaimableBalanceId::ClaimableBalanceIdTypeV0(
                Hash([5; 32]),
            )),
        )),
        inner(ClaimClaimableBalance(ClaimClaimableBalanceResult::Success)),
        inner(BeginSponsoringFutureReserves(
            BeginSponsoringFutureReservesResult::Success,
        )),
        inner(EndSponsoringFutureReserves(
            EndSponsoringFutureReservesResult::Success,
        )),
        inner(RevokeSponsorship(RevokeSponsorshipResult::Success)),
        inner(Clawback(ClawbackResult::Success)),
        inner(ClawbackClaimableBalance(
            ClawbackClaimableBalanceResult::Success,
        )),
        inner(SetTrustLineFlags(SetTrustLineFlagsResult::Success)),
        inner(LiquidityPoolDeposit(LiquidityPoolDepositResult::Success)),
        inner(LiquidityPoolWithdraw(LiquidityPoolWithdrawResult::Success)),
        inner(InvokeHostFunction(InvokeHostFunctionResult::Success(Hash(
            [9; 32],
        )))),
        inner(ExtendFootprintTtl(ExtendFootprintTtlResult::Success)),
        inner(RestoreFootprint(RestoreFootprintResult::Success)),
    ]));
    let parsed = submission.classic_outcome().unwrap();
    assert_eq!(parsed.fee_charged, 125);
    assert_eq!(parsed.operations.len(), 27);
    assert_eq!(
        parsed.operations[4].operation,
        OperationType::CreatePassiveSellOffer
    );
    assert_eq!(
        parsed.operations[8].result,
        AccountMerge(AccountMergeResult::Success(518))
    );
    assert_eq!(parsed.operations[26].index, 26);
    assert_eq!(
        parsed.operations[26].operation,
        OperationType::RestoreFootprint
    );
    assert_eq!(parsed.submission.hash, "hash");
}

#[test]
fn fee_bump_inner_results() {
    let ops = vec![OperationResult::OpInner(OperationResultTr::Payment(
        PaymentResult::Success,
    ))]
    .try_into()
    .unwrap();
    let parsed = classic(fee_bump(InnerTransactionResultResult::TxSuccess(ops)))
        .classic_outcome()
        .unwrap();
    assert_eq!(parsed.operations[0].operation, OperationType::Payment);
    assert_eq!(parsed.fee_charged, 125)
}

#[test]
fn non_success_transaction() {
    let err = classic(TransactionResultResult::TxBadSeq)
        .classic_outcome()
        .unwrap_err();
    assert!(err.is(PCTO_001))
}

#[test]
fn invalid_inner_result() {
    let err = classic(fee_bump(InnerTransactionResultResult::TxBadAuth))
        .classic_outcome()
        .unwrap_err();
    assert!(err.is(PCTO_002))
}

#[test]
fn non_inner_operation() {
    let err = classic(ok(vec![OperationResult::OpNoAccount]))
        .classic_outcome()
        .unwrap_err();
    assert!(err.is(PCTO_003))
}

#[test]
fn failed_inner_payment() {
    let err = classic(ok(vec![OperationResult::OpInner(
        OperationResultTr::Payment(PaymentResult::NoDestination),
    )]))
    .classic_outcome()
    .unwrap_err();
    assert!(err.is(PCTO_005));
    assert_eq!(err.data().unwrap()["result"], "paymentNoDestination");
}

#[test]
fn included_events() {
    let event = TransactionEvent {
        event: root().event,
        ..Default::default()
    };
    let mut raw = submitted(&tx(), ScVal::Void);
    raw["events"] =
        json!({"transactionEventsXdr":[text(&event)],"contractEventsXdr":[[text(&event.event)]]});
    raw["diagnosticEventsXdr"] = json!([text(&root())]);
    let response = Submission::from_rpc("hash", raw).unwrap().response;
    assert_eq!(response.diagnostic_events, [root()]);
    assert_eq!(response.contract_events, [vec![root().event]]);
    assert_eq!(response.transaction_events, [event])
}

#[test]
fn invalid_transaction_event() {
    let mut raw = submitted(&tx(), ScVal::Void);
    raw["events"] = json!({"transactionEventsXdr":["?"]});
    assert!(
        Submission::from_rpc("hash", raw)
            .unwrap_err()
            .is(HLP_XDR_09)
    )
}

#[test]
fn invalid_contract_event() {
    let mut raw = submitted(&tx(), ScVal::Void);
    raw["events"] = json!({"contractEventsXdr":[["?"]]});
    assert!(
        Submission::from_rpc("hash", raw)
            .unwrap_err()
            .is(HLP_XDR_09)
    )
}

#[test]
fn invalid_diagnostic_event() {
    let mut raw = submitted(&tx(), ScVal::Void);
    raw["diagnosticEventsXdr"] = json!(["?"]);
    assert!(
        Submission::from_rpc("hash", raw)
            .unwrap_err()
            .is(HLP_XDR_09)
    )
}

#[test]
fn invalid_result_metadata() {
    let mut raw = submitted(&tx(), ScVal::Void);
    raw["resultMetaXdr"] = json!("*");
    assert!(
        Submission::from_rpc("hash", raw)
            .unwrap_err()
            .is(HLP_XDR_09)
    )
}

#[test]
fn invalid_envelope() {
    let mut raw = submitted(&tx(), ScVal::Void);
    raw["envelopeXdr"] = json!("?");
    assert!(
        Submission::from_rpc("hash", raw)
            .unwrap_err()
            .is(HLP_XDR_09)
    )
}

#[test]
fn undefined_operation_discriminant_rejected_by_decoder() {
    let mut raw = transaction_response(
        &tx(),
        ok(vec![OperationResult::OpInner(OperationResultTr::Payment(
            PaymentResult::Success,
        ))]),
        meta(None),
    );
    let r: TransactionResult = wire::from_base64(raw["resultXdr"].as_str().unwrap()).unwrap();
    let mut bytes = wire::encode(&r).unwrap();
    bytes[20..24].copy_from_slice(&10000i32.to_be_bytes());
    use base64::Engine;
    raw["resultXdr"] = json!(base64::engine::general_purpose::STANDARD.encode(bytes));
    assert!(
        Submission::from_rpc("hash", raw)
            .unwrap_err()
            .is(HLP_XDR_09)
    )
}

#[test]
fn quoted_close_timestamp() {
    let mut raw = submitted(&tx(), ScVal::Void);
    raw["createdAt"] = json!("1797721996");
    assert_eq!(
        Submission::from_rpc("hash", raw).unwrap().created_at,
        1797721996
    )
}

#[test]
fn timestamp_cannot_be_an_object() {
    let mut raw = submitted(&tx(), ScVal::Void);
    raw["createdAt"] = json!({});
    assert!(Submission::from_rpc("hash", raw).is_err())
}

#[test]
fn invalid_quoted_timestamp() {
    let mut raw = submitted(&tx(), ScVal::Void);
    raw["createdAt"] = json!("broken");
    assert!(Submission::from_rpc("hash", raw).is_err())
}
