use super::*;
use stellar_colibri::transaction::{parse_error_result, parse_transaction_failure, wrap_fee_bump};

fn declared() -> TransactionEnvelope {
    let resource = SorobanTransactionData {
        resources: SorobanResources {
            instructions: 9_000_000,
            disk_read_bytes: 100,
            write_bytes: 1616,
            ..Default::default()
        },
        resource_fee: 29390,
        ..Default::default()
    };
    TransactionBuilder::new(AccountId::default())
        .operation(op(vec![]))
        .sequence(123)
        .soroban_data(resource)
        .build()
        .unwrap()
}
fn failed_operation(op: InvokeHostFunctionResult) -> TransactionResult {
    let ops = vec![OperationResult::OpInner(
        OperationResultTr::InvokeHostFunction(op),
    )];
    TransactionResult {
        fee_charged: 100,
        result: TransactionResultResult::TxFailed(ops.try_into().unwrap()),
        ..Default::default()
    }
}
fn metric(name: &str, val: ScVal) -> DiagnosticEvent {
    diagnostic(None, vec![sym("core_metrics"), sym(name)], val)
}
fn charged() -> SorobanTransactionMetaExt {
    SorobanTransactionMetaExt::V1(SorobanTransactionMetaExtV1 {
        total_non_refundable_resource_fee_charged: 100,
        total_refundable_resource_fee_charged: 20,
        rent_fee_charged: 5,
        ..Default::default()
    })
}

#[test]
fn usage_and_fees() {
    let result = failed_operation(InvokeHostFunctionResult::ResourceLimitExceeded);
    let events = [
        metric("ledger_write_byte", ScVal::U64(1664)),
        metric("cpu_insn", ScVal::U64(9_100_000)),
        metric("ledger_read_byte", ScVal::U64(80)),
    ];
    let details = parse_transaction_failure(&declared(), Some(&result), None, &events);
    let data = json!(details);
    assert_eq!(data["transactionCode"], "txFailed");
    assert_eq!(
        data["operations"],
        json!([{"index":0,"type":"invokeHostFunction","code":"invokeHostFunctionResourceLimitExceeded"}])
    );
    assert_eq!(
        data["resources"]["instructions"],
        json!({"declared":9000000,"used":"9100000","exceededBy":"100000"})
    );
    assert_eq!(
        data["resources"]["diskReadBytes"],
        json!({"declared":100,"used":"80","exceededBy":"0"})
    );
    assert_eq!(
        data["resources"]["writeBytes"],
        json!({"declared":1616,"used":"1664","exceededBy":"48"})
    );
    assert_eq!(
        data["fees"],
        json!({"declaredTotalFee":"29490","declaredResourceFee":"29390","declaredInclusionFee":"100","chargedFee":"100"})
    );
}

#[test]
fn insufficient_refundable_fee_without_diagnostic() {
    let result = failed_operation(InvokeHostFunctionResult::InsufficientRefundableFee);
    let details = parse_transaction_failure(&declared(), Some(&result), None, &[]);
    assert_eq!(
        details.operations.unwrap()[0].code,
        "invokeHostFunctionInsufficientRefundableFee"
    );
    assert_eq!(details.resources.unwrap().write_bytes.exceeded_by, None);
    assert_eq!(details.fees.refundable_fee_charged, None);
}

#[test]
fn malformed_invocation() {
    let result = failed_operation(InvokeHostFunctionResult::Malformed);
    let details = parse_transaction_failure(&declared(), Some(&result), None, &[]);
    assert_eq!(
        details.operations.unwrap()[0].code,
        "invokeHostFunctionMalformed"
    );
    assert_eq!(details.resources.unwrap().instructions.used, None);
}

#[test]
fn archived_entry() {
    let result = failed_operation(InvokeHostFunctionResult::EntryArchived);
    let details = parse_transaction_failure(&declared(), Some(&result), None, &[]);
    assert_eq!(
        details.operations.unwrap()[0].code,
        "invokeHostFunctionEntryArchived"
    );
    assert_eq!(details.resources.unwrap().write_bytes.used, None);
}

#[test]
fn outer_bid_inner_failure() {
    let bump = wrap_fee_bump(&declared(), AccountId::default(), 200).unwrap();
    let mut pair = InnerTransactionResultPair::default();
    pair.result.result = InnerTransactionResultResult::TxFailed(
        vec![OperationResult::OpBadAuth].try_into().unwrap(),
    );
    let r = TransactionResult {
        fee_charged: 200,
        result: TransactionResultResult::TxFeeBumpInnerFailed(pair),
        ..Default::default()
    };
    let data = json!(parse_transaction_failure(&bump, Some(&r), None, &[]));
    assert_eq!(data["fees"]["declaredTotalFee"], "29790");
    assert_eq!(data["fees"]["declaredResourceFee"], "29390");
    assert_eq!(data["transactionCode"], "txFeeBumpInnerFailed");
    assert_eq!(data["innerTransactionCode"], "txFailed");
    assert_eq!(data["operations"], json!([{"index":0,"code":"opBadAuth"}]));
}

#[test]
fn fee_components_v3() {
    let meta = TransactionMeta::V3(TransactionMetaV3 {
        soroban_meta: Some(SorobanTransactionMeta {
            ext: charged(),
            ..Default::default()
        }),
        ..Default::default()
    });
    let fees = parse_transaction_failure(&tx(), None, Some(&meta), &[]).fees;
    assert_eq!(fees.rent_fee_charged.as_deref(), Some("5"));
    assert_eq!(fees.refundable_fee_charged.as_deref(), Some("20"));
    assert_eq!(fees.non_refundable_fee_charged.as_deref(), Some("100"));
}

#[test]
fn fee_components_v4() {
    let meta = TransactionMeta::V4(TransactionMetaV4 {
        soroban_meta: Some(SorobanTransactionMetaV2 {
            ext: charged(),
            ..Default::default()
        }),
        ..Default::default()
    });
    let fees = parse_transaction_failure(&tx(), None, Some(&meta), &[]).fees;
    assert_eq!(fees.rent_fee_charged.as_deref(), Some("5"));
    assert_eq!(fees.refundable_fee_charged.as_deref(), Some("20"));
    assert_eq!(fees.non_refundable_fee_charged.as_deref(), Some("100"));
}

#[test]
fn missing_soroban_meta_v3() {
    let meta = TransactionMeta::V3(Default::default());
    assert_eq!(
        parse_transaction_failure(&tx(), None, Some(&meta), &[])
            .fees
            .rent_fee_charged,
        None
    )
}

#[test]
fn missing_soroban_meta_v4() {
    let meta = TransactionMeta::V4(Default::default());
    assert_eq!(
        parse_transaction_failure(&tx(), None, Some(&meta), &[])
            .fees
            .rent_fee_charged,
        None
    )
}

#[test]
fn legacy_transaction() {
    let meta = TransactionMeta::V1(Default::default());
    let tx = TransactionEnvelope::TxV0(Default::default());
    let f = parse_transaction_failure(&tx, None, Some(&meta), &[]);
    assert!(f.resources.is_none());
    assert!(f.fees.refundable_fee_charged.is_none());
}

#[test]
fn reject_impostor_metrics() {
    let mut contract = metric("cpu_insn", ScVal::U64(33));
    contract.event.contract_id = Some(id(3));
    let mut non_diagnostic = metric("cpu_insn", ScVal::U64(33));
    non_diagnostic.event.type_ = ContractEventType::Contract;
    let events = [
        contract,
        non_diagnostic,
        root(),
        metric("other", ScVal::U64(35)),
        metric("cpu_insn", ScVal::I64(-1)),
        metric("ledger_read_byte", ScVal::U32(10)),
        metric("ledger_write_byte", ScVal::Void),
        diagnostic(
            None,
            vec![sym("unrecognized"), sym("cpu_insn")],
            ScVal::U64(2),
        ),
        diagnostic(None, vec![sym("core_metrics"), ScVal::Void], ScVal::U64(2)),
    ];
    let resources = parse_transaction_failure(&declared(), None, None, &events)
        .resources
        .unwrap();
    assert_eq!(resources.instructions.used, None);
    assert_eq!(resources.write_bytes.used, None);
    assert_eq!(resources.disk_read_bytes.used, None);
}

#[tokio::test]
async fn submission_retains_rejection_and_diagnostics() {
    let result = failed_operation(InvokeHostFunctionResult::ResourceLimitExceeded);
    let raw = json!({"status":"ERROR","errorResultXdr":text(&result),"diagnosticEventsXdr":[text(&metric("ledger_write_byte",ScVal::U64(1664)))]});
    let rpc = Rpc::new([raw.clone()]);
    let err = rpc.client().send(&declared()).await.unwrap_err();
    let data = err.data().unwrap();
    assert_eq!(data["resultXDR"], text(&result));
    assert_eq!(
        data["failure"]["resources"]["writeBytes"]["exceededBy"],
        "48"
    );
    assert_eq!(data["response"], raw);
}

#[tokio::test]
async fn polling_retains_failure_and_diagnostics() {
    let result = failed_operation(InvokeHostFunctionResult::ResourceLimitExceeded);
    let raw = json!({"status":"FAILED","resultXdr":text(&result),"diagnosticEventsXdr":[text(&metric("ledger_write_byte",ScVal::U64(1664)))]});
    let rpc = Rpc::new([support::pending(), raw.clone()]);
    let err = rpc.client().send(&declared()).await.unwrap_err();
    let data = err.data().unwrap();
    assert_eq!(data["resultXDR"], text(&result));
    assert_eq!(
        data["failure"]["operations"][0]["code"],
        "invokeHostFunctionResourceLimitExceeded"
    );
    assert_eq!(
        data["failure"]["resources"]["writeBytes"]["exceededBy"],
        "48"
    );
    assert_eq!(data["response"], raw);
}

#[test]
fn passive_offer_uses_sell_result_name() {
    let tr = OperationResultTr::CreatePassiveSellOffer(ManageSellOfferResult::CrossSelf);
    let result = TransactionResult {
        result: TransactionResultResult::TxFailed(
            vec![OperationResult::OpInner(tr)].try_into().unwrap(),
        ),
        ..Default::default()
    };
    let failure = parse_transaction_failure(&tx(), Some(&result), None, &[]);
    assert_eq!(
        failure.operations.unwrap()[0].code,
        "manageSellOfferCrossSelf"
    )
}

#[test]
fn fee_bump_failed_before_its_operations() {
    let mut pair = InnerTransactionResultPair::default();
    pair.result.result = InnerTransactionResultResult::TxBadAuth;
    let result = TransactionResult {
        result: TransactionResultResult::TxFeeBumpInnerFailed(pair),
        ..Default::default()
    };
    let failure = parse_transaction_failure(&tx(), Some(&result), None, &[]);
    assert_eq!(failure.inner_transaction_code.as_deref(), Some("txBadAuth"));
    assert_eq!(failure.operations, None);
}

#[test]
fn absent_error_result() {
    assert_eq!(parse_error_result(None), None)
}

#[test]
fn single_error() {
    let result = TransactionResult {
        result: TransactionResultResult::TxBadAuth,
        ..Default::default()
    };
    assert_eq!(parse_error_result(Some(&result)).unwrap(), ["txBadAuth"]);
}

#[test]
fn operation_errors_have_outer_tag() {
    let result = failed_operation(InvokeHostFunctionResult::Trapped);
    assert_eq!(parse_error_result(Some(&result)).unwrap(), ["txFailed"]);
}

#[test]
fn malformed_transaction_result() {
    assert!(
        wire::decode::<TransactionResult>(&[0; 7])
            .unwrap_err()
            .is(HLP_XDR_09)
    )
}

#[test]
fn fee_bump_success_can_be_inspected() {
    let mut pair = InnerTransactionResultPair::default();
    pair.result.result = InnerTransactionResultResult::TxSuccess(Default::default());
    let result = TransactionResult {
        result: TransactionResultResult::TxFeeBumpInnerSuccess(pair),
        ..Default::default()
    };
    let f = parse_transaction_failure(&tx(), Some(&result), None, &[]);
    assert_eq!(f.inner_transaction_code.as_deref(), Some("txSuccess"));
    assert_eq!(f.operations, Some(vec![]));
}

#[test]
fn direct_success_can_be_inspected() {
    let result = TransactionResult {
        result: TransactionResultResult::TxSuccess(Default::default()),
        ..Default::default()
    };
    let f = parse_transaction_failure(&tx(), Some(&result), None, &[]);
    assert_eq!(f.transaction_code.as_deref(), Some("txSuccess"));
    assert_eq!(f.operations, Some(vec![]));
}

#[test]
fn ordinary_error_has_no_submission() {
    assert!(FailedSubmission::from_error(&GEN_000.failure()).is_none())
}

#[test]
fn untagged_adapter_falls_back_to_operations() {
    let r = json!({"result":{"results":["first","second"]}});
    assert_eq!(
        stellar_colibri::transaction::parse_error_result_json(&r)
            .unwrap()
            .unwrap(),
        ["first", "second"]
    )
}

#[test]
fn outer_tag_wins_over_operations() {
    let r = json!({"result":{"type":"txFailed","results":["inner"]}});
    assert_eq!(
        stellar_colibri::transaction::parse_error_result_json(&r)
            .unwrap()
            .unwrap(),
        ["txFailed"]
    )
}

#[test]
fn absent_external_transaction_result() {
    assert_eq!(
        stellar_colibri::transaction::parse_error_result_json(&Value::Null).unwrap(),
        None
    )
}

#[test]
fn malformed_adapter_input_preserves_xdr() {
    let e =
        stellar_colibri::transaction::parse_error_result_json(&json!({"result":{},"xdr":"AAAA"}))
            .unwrap_err();
    assert!(e.is(HLP_XDR_04));
    assert_eq!(e.data().unwrap()["value"]["errorResultXDR"], "AAAA")
}

#[test]
fn malformed_result_member() {
    let e =
        stellar_colibri::transaction::parse_error_result_json(&json!({"result":{"results":[7]}}))
            .unwrap_err();
    assert!(e.is(HLP_XDR_04))
}
