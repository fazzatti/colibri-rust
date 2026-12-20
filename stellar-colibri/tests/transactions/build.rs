use super::*;
use TransactionFee::*;

#[test]
fn legacy_not_a_number() {
    assert!(
        TransactionFee::from_inputs(Some("NaN"), None)
            .unwrap_err()
            .is(BTX_001)
    );
}

#[test]
fn legacy_zero() {
    let fee = TransactionFee::from_inputs(Some("0"), None).unwrap();
    assert!(classic().fee(fee).build().unwrap_err().is(BTX_002));
}

#[test]
fn legacy_negative() {
    assert!(
        TransactionFee::from_inputs(Some("-1"), None)
            .unwrap_err()
            .is(BTX_002)
    );
}

#[tokio::test]
async fn rpc_account_load_failure() {
    let rpc = Rpc::new([batch([])]);
    let builder = TransactionBuilder::new(id()).operation(classic_op());
    assert!(
        builder
            .build_with(&rpc.rpc())
            .await
            .unwrap_err()
            .is(BTX_003)
    );
}

#[test]
fn malformed_sequence() {
    assert!(classic().sequence_text("x").unwrap_err().is(BTX_007));
    assert!(classic().sequence(-1).build().unwrap_err().is(BTX_007));
}

#[test]
fn malformed_muxed_source() {
    assert!(
        TransactionBuilder::from_address(&format!("M{}", "A".repeat(68)))
            .unwrap_err()
            .is(BTX_018)
    );
}

#[tokio::test]
async fn invalid_muxed_rpc_sequence() {
    let rpc = Rpc::new([batch([account(id(), i64::MAX)])]);
    let err = TransactionBuilder::new(mux())
        .operation(classic_op())
        .build_with(&rpc.rpc())
        .await
        .unwrap_err();
    assert!(err.is(BTX_019));
}

#[test]
fn invalid_explicit_muxed_sequence() {
    let request = TransactionBuilder::new(mux())
        .operation(classic_op())
        .sequence(i64::MAX);
    assert!(request.build().unwrap_err().is(BTX_020));
}

#[test]
fn conflicting_time_constraints() {
    let pre = TransactionPreconditions {
        time_bounds: Some(Default::default()),
        timeout_seconds: Some(1),
        ..Default::default()
    };
    assert!(
        classic()
            .preconditions(pre)
            .build()
            .unwrap_err()
            .is(BTX_008)
    );
}

#[test]
fn malformed_source() {
    assert!(
        TransactionBuilder::from_address("invalid")
            .unwrap_err()
            .is(BTX_007)
    );
}

#[tokio::test]
async fn no_operations() {
    let request = TransactionBuilder::new(id());
    assert!(
        build_transaction(&request, None)
            .await
            .unwrap_err()
            .is(BTX_010)
    );
}

#[tokio::test]
async fn malformed_rpc_account() {
    let rpc = Rpc::new([Value::Null]);
    let request = TransactionBuilder::new(id()).operation(classic_op());
    assert!(
        request
            .build_with(&rpc.rpc())
            .await
            .unwrap_err()
            .is(BTX_003)
    );
}

#[test]
fn too_many_operations() {
    assert!(
        classic()
            .operations(vec![classic_op(); 100])
            .build()
            .unwrap_err()
            .is(BTX_006)
    );
}

#[test]
fn reversed_time_bounds() {
    let pre = TransactionPreconditions {
        time_bounds: Some(TimeBounds {
            min_time: TimePoint(3),
            max_time: TimePoint(2),
        }),
        ..Default::default()
    };
    assert!(
        classic()
            .preconditions(pre)
            .build()
            .unwrap_err()
            .is(BTX_009)
    );
}

#[test]
fn malformed_soroban_data() {
    assert!(call().soroban_xdr("???").unwrap_err().is(BTX_005));
}

#[test]
fn legacy_per_operation_bid() {
    let fee = TransactionFee::from_inputs(Some("101"), None).unwrap();
    let e = classic().operation(classic_op()).fee(fee).build().unwrap();
    assert_eq!(total_fee(&e), 202);
}

#[test]
fn explicit_base_fee() {
    let fee = TransactionFee::from_inputs(None, Some(&json!({"base":"110"}))).unwrap();
    assert_eq!(
        total_fee(&classic().operation(classic_op()).fee(fee).build().unwrap()),
        220
    );
}

#[test]
fn exact_inclusion_matches_expected_encoding() {
    let e = classic()
        .operation(classic_op())
        .sequence(9007199254740995)
        .fee(Inclusion(205))
        .build_at(0)
        .unwrap();
    assert_eq!(total_fee(&e), 205);
    assert_eq!(wire::base64(&e).unwrap(), read("classic"));
}

#[test]
fn exact_classic_maximum() {
    assert_eq!(
        total_fee(
            &classic()
                .operation(classic_op())
                .fee(Max(207))
                .build()
                .unwrap()
        ),
        207
    );
}

#[test]
fn resources_charged_once() {
    let e = call()
        .soroban_data(data(30000))
        .fee(Base(100))
        .build()
        .unwrap();
    assert_eq!(total_fee(&e), 30100);
    assert_eq!(inclusion_fee(&e), 100);
}

#[test]
fn inclusion_plus_resources() {
    let e = call()
        .soroban_data(data(30000))
        .fee(Inclusion(201))
        .build()
        .unwrap();
    assert_eq!(total_fee(&e), 30201);
    assert_eq!(inclusion_fee(&e), 201);
}

#[test]
fn resource_inclusive_max() {
    let e = call()
        .soroban_data(data(30000))
        .fee(Max(50000))
        .build()
        .unwrap();
    assert_eq!(total_fee(&e), 50000);
    assert_eq!(inclusion_fee(&e), 20000);
}

#[test]
fn accepts_wire_maximum() {
    let e = call()
        .soroban_data(data(30000))
        .fee(Max(u32::MAX.into()))
        .build()
        .unwrap();
    assert_eq!(tx(&e).fee, u32::MAX);
}

#[test]
fn exactly_one_mode() {
    assert!(
        TransactionFee::from_inputs(None, None)
            .unwrap_err()
            .is(BTX_012)
    );
    assert!(
        TransactionFee::from_inputs(Some("100"), Some(&json!({"max":"200"})))
            .unwrap_err()
            .is(BTX_012)
    );
}

#[test]
fn rejects_unknown_mode() {
    assert!(
        TransactionFee::from_json(&json!({"other":"10"}), FeeStage::Build)
            .unwrap_err()
            .is(BTX_012)
    );
}

#[test]
fn invalid_amount_codes() {
    assert!(
        TransactionFee::from_json(&json!({"base":"-1"}), FeeStage::Build)
            .unwrap_err()
            .is(BTX_001)
    );
    assert!(
        TransactionFee::from_json(&json!({"inclusion":1}), FeeStage::Build)
            .unwrap_err()
            .is(BTX_013)
    );
    assert!(
        TransactionFee::from_json(&json!({"max":""}), FeeStage::Build)
            .unwrap_err()
            .is(BTX_014)
    );
}

#[test]
fn rejects_zero_base_fee() {
    assert!(classic().fee(Base(0)).build().unwrap_err().is(BTX_002));
}

#[test]
fn classic_minimum_covers_all_operations() {
    let builder = classic().operation(classic_op());
    assert!(
        builder
            .clone()
            .fee(Inclusion(199))
            .build()
            .unwrap_err()
            .is(BTX_015)
    );
    assert!(builder.fee(Max(199)).build().unwrap_err().is(BTX_016));
}

#[test]
fn minimum_plus_soroban_resources() {
    assert!(
        call()
            .soroban_data(data(30000))
            .fee(Max(30099))
            .build()
            .unwrap_err()
            .is(BTX_016)
    );
}

#[test]
fn rejects_total_overflow() {
    assert!(
        call()
            .soroban_data(data(100))
            .fee(Inclusion(u32::MAX.into()))
            .build()
            .unwrap_err()
            .is(BTX_017)
    );
    assert!(
        classic()
            .operation(classic_op())
            .fee(Base(u64::MAX))
            .build()
            .unwrap_err()
            .is(BTX_017)
    );
    assert!(
        TransactionFee::from_json(&json!({"max":"18446744073709551616"}), FeeStage::Build)
            .unwrap_err()
            .is(BTX_017)
    );
}

#[test]
fn unique_build_codes() {
    let count = ALL
        .iter()
        .filter(|c| c.code.starts_with("BTX_"))
        .map(|v| v.code)
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    assert_eq!(count, 21);
    assert_eq!(ErrorCode::lookup("BTX_020"), Some(BTX_020));
}

#[test]
fn minimal_input_matches_expected_encoding() {
    let envelope = base();
    assert_eq!(wire::base64(&envelope).unwrap(), read("original"));
}

#[tokio::test]
async fn loads_sequence_from_rpc() {
    let rpc = Rpc::new([batch([account(id(), 11)])]);
    let e = rpc
        .client()
        .build(&TransactionBuilder::new(id()).operation(classic_op()))
        .await
        .unwrap();
    assert_eq!(tx(&e).seq_num.0, 12);
    assert_eq!(rpc.called(), ["getLedgerEntries"]);
}

#[tokio::test]
async fn supplied_sequence_skips_rpc() {
    let rpc = Rpc::default();
    let env = classic()
        .sequence_text("22")
        .unwrap()
        .build_with(&rpc.rpc())
        .await
        .unwrap();
    assert_eq!(tx(&env).seq_num.0, 23);
    assert!(rpc.called().is_empty());
}

#[tokio::test]
async fn muxed_source_queries_base_account() {
    let rpc = Rpc::new([batch([account(id(), 12)])]);
    let e = TransactionBuilder::new(mux())
        .operation(classic_op())
        .build_with(&rpc.rpc())
        .await
        .unwrap();
    assert_eq!(tx(&e).source_account, mux());
    assert_eq!(tx(&e).seq_num.0, 13);
    assert_eq!(
        rpc.params(0)["keys"][0],
        wire::base64(&account(id(), 0).to_key()).unwrap()
    );
}

#[test]
fn explicit_muxed_source() {
    let e = TransactionBuilder::from_address(&mux().to_string())
        .unwrap()
        .operation(classic_op())
        .sequence(4)
        .build()
        .unwrap();
    assert_eq!(source(&e), mux());
    assert_eq!(tx(&e).seq_num.0, 5);
}

#[test]
fn one_operation() {
    assert_eq!(operations(&classic().build().unwrap()), [classic_op()]);
}

#[test]
fn multiple_operations() {
    let e = classic()
        .operations([classic_op(), classic_op()])
        .build()
        .unwrap();
    assert_eq!(operations(&e).len(), 3);
}

#[test]
fn timeout_seconds() {
    let e = classic().timeout(9).build_at(30).unwrap();
    assert_eq!(time_bounds(&e).unwrap().max_time, TimePoint(39));
}

#[test]
fn explicit_time_bounds() {
    let time = TimeBounds {
        min_time: TimePoint(30),
        max_time: TimePoint(40),
    };
    let e = classic()
        .preconditions(TransactionPreconditions {
            time_bounds: Some(time.clone()),
            ..Default::default()
        })
        .build()
        .unwrap();
    assert_eq!(time_bounds(&e), Some(&time));
}

#[test]
fn only_max_time() {
    let time = TimeBounds {
        max_time: TimePoint(40),
        ..Default::default()
    };
    let e = classic()
        .preconditions(TransactionPreconditions {
            time_bounds: Some(time),
            ..Default::default()
        })
        .build()
        .unwrap();
    assert_eq!(time_bounds(&e).unwrap().min_time, TimePoint(0));
}

#[test]
fn only_min_time() {
    let time = TimeBounds {
        min_time: TimePoint(30),
        ..Default::default()
    };
    let e = classic()
        .preconditions(TransactionPreconditions {
            time_bounds: Some(time),
            ..Default::default()
        })
        .build()
        .unwrap();
    assert_eq!(time_bounds(&e).unwrap().max_time, TimePoint(0));
}

#[test]
fn full_ledger_bounds() {
    let bounds = LedgerBounds {
        min_ledger: 12,
        max_ledger: 20,
    };
    let e = classic()
        .preconditions(TransactionPreconditions {
            ledger_bounds: Some(bounds.clone()),
            ..Default::default()
        })
        .build()
        .unwrap();
    assert_eq!(v2(&e).ledger_bounds.as_ref(), Some(&bounds));
}

#[test]
fn only_max_ledger() {
    let bounds = LedgerBounds {
        max_ledger: 19,
        ..Default::default()
    };
    let e = classic()
        .preconditions(TransactionPreconditions {
            ledger_bounds: Some(bounds),
            ..Default::default()
        })
        .build()
        .unwrap();
    assert_eq!(v2(&e).ledger_bounds.as_ref().unwrap().min_ledger, 0);
}

#[test]
fn only_min_ledger() {
    let bounds = LedgerBounds {
        min_ledger: 12,
        ..Default::default()
    };
    let e = classic()
        .preconditions(TransactionPreconditions {
            ledger_bounds: Some(bounds),
            ..Default::default()
        })
        .build()
        .unwrap();
    assert_eq!(v2(&e).ledger_bounds.as_ref().unwrap().max_ledger, 0);
}

#[test]
fn minimum_account_sequence() {
    let e = classic()
        .preconditions(TransactionPreconditions {
            min_account_sequence: Some(4),
            ..Default::default()
        })
        .build()
        .unwrap();
    assert_eq!(v2(&e).min_seq_num, Some(SequenceNumber(4)));
}

#[test]
fn minimum_account_age() {
    let e = classic()
        .preconditions(TransactionPreconditions {
            min_sequence_age: Some(11),
            ..Default::default()
        })
        .build()
        .unwrap();
    assert_eq!(v2(&e).min_seq_age.0, 11);
}

#[test]
fn minimum_ledger_gap() {
    let e = classic()
        .preconditions(TransactionPreconditions {
            min_sequence_ledger_gap: Some(6),
            ..Default::default()
        })
        .build()
        .unwrap();
    assert_eq!(v2(&e).min_seq_ledger_gap, 6);
}

#[test]
fn extra_signers() {
    let s = SignerKey::Ed25519(Uint256([2; 32]));
    let e = classic()
        .preconditions(TransactionPreconditions {
            extra_signers: vec![s.clone()],
            ..Default::default()
        })
        .build()
        .unwrap();
    assert_eq!(v2(&e).extra_signers.as_slice(), &[s]);
}

#[test]
fn adds_text_memo() {
    let memo = text_memo("bird").unwrap();
    let e = classic().memo(memo.clone()).build().unwrap();
    assert_eq!(tx(&e).memo, memo);
}

#[test]
fn attaches_typed_soroban_data() {
    let e = call()
        .soroban_xdr(&wire::base64(&data(17)).unwrap())
        .unwrap()
        .build()
        .unwrap();
    assert_eq!(tx(&e).ext, TransactionExt::V1(data(17)));
}

#[test]
fn all_v2_preconditions_match_expected_encodings() {
    let request = TransactionBuilder::new(mux())
        .operation(classic_op())
        .sequence(9007199254740995)
        .fee(Base(101))
        .memo(text_memo("bird").unwrap())
        .preconditions(TransactionPreconditions {
            time_bounds: Some(TimeBounds {
                min_time: TimePoint(100),
                max_time: TimePoint(200),
            }),
            ledger_bounds: Some(LedgerBounds {
                min_ledger: 102,
                max_ledger: 222,
            }),
            min_account_sequence: Some(32),
            min_sequence_age: Some(11),
            min_sequence_ledger_gap: Some(3),
            extra_signers: vec![SignerKey::Ed25519(Uint256([2; 32]))],
            ..Default::default()
        });
    assert_eq!(
        wire::base64(&request.build().unwrap()).unwrap(),
        read("conditioned")
    );
}

#[test]
fn missing_explicit_sequence() {
    assert!(
        TransactionBuilder::new(id())
            .operation(classic_op())
            .build()
            .unwrap_err()
            .is(BTX_011)
    );
}

#[tokio::test]
async fn missing_rpc_and_sequence() {
    assert!(
        build_transaction(&TransactionBuilder::new(id()).operation(classic_op()), None)
            .await
            .unwrap_err()
            .is(BTX_011)
    );
}

#[test]
fn negative_resource_fee() {
    assert!(
        call()
            .soroban_data(data(-1))
            .build()
            .unwrap_err()
            .is(BTX_005)
    );
}

#[test]
fn timeout_overflow() {
    assert!(
        classic()
            .timeout(1)
            .build_at(u64::MAX)
            .unwrap_err()
            .is(BTX_009)
    );
}

#[test]
fn reversed_ledger_bounds() {
    let pre = TransactionPreconditions {
        ledger_bounds: Some(LedgerBounds {
            min_ledger: 2,
            max_ledger: 1,
        }),
        ..Default::default()
    };
    assert!(pre.build(0).unwrap_err().is(BTX_009));
}

#[test]
fn extra_signer_limit() {
    let pre = TransactionPreconditions {
        extra_signers: vec![SignerKey::default(); 3],
        ..Default::default()
    };
    assert!(pre.build(0).unwrap_err().is(BTX_009));
}

#[test]
fn oversized_invocation_rejected_before_use() {
    let mut op = invoke_op();
    let OperationBody::InvokeHostFunction(host) = &mut op.body else {
        panic!()
    };
    let HostFunction::InvokeContract(args) = &mut host.host_function else {
        panic!()
    };
    let mut value = ScVal::Void;
    for _ in 0..50 {
        value = values::vector(vec![value]).unwrap();
    }
    args.args = vec![value].try_into().unwrap();
    assert!(
        TransactionBuilder::new(id())
            .operation(op)
            .sequence(0)
            .build()
            .unwrap_err()
            .is(BTX_006)
    );
}
#[test]
fn malformed_negative_base() {
    assert!(
        TransactionFee::from_inputs(Some("-x"), None)
            .unwrap_err()
            .is(BTX_001)
    );
}

#[test]
fn refuses_to_assemble_bumped_transactions() {
    assert!(
        Assembly::default()
            .assemble(&fixture("bumpInvoke"))
            .unwrap_err()
            .is(ASM_002)
    );
}

#[test]
fn maximum_operation_count_is_inclusive() {
    let envelope = classic()
        .operations(vec![classic_op(); 99])
        .build()
        .unwrap();
    assert_eq!(transaction::operations(&envelope).len(), 100);
}
#[test]
fn zero_fee_diagnostic_keeps_only_safe_input_context() {
    let error = classic()
        .fee(Base(0))
        .memo(Memo::Text(b"private message".to_vec().try_into().unwrap()))
        .build()
        .unwrap_err();
    assert!(error.is(BTX_002));
    let data = error.data().unwrap();
    assert_eq!(
        data["input"],
        json!({"baseFee":"0","source":id().to_string()})
    );
    assert_eq!(data["operations"], 1);
    assert_eq!(data["resourceFee"], "0");
    assert_eq!(data["minimumInclusionFee"], "100");
    assert!(!error.to_json().to_string().contains("private message"));
}

#[test]
fn inclusion_fee_error_preserves_the_bid_and_muxed_source() {
    let e = TransactionBuilder::new(mux())
        .operation(classic_op())
        .fee(Inclusion(99))
        .build()
        .unwrap_err();
    assert!(e.is(BTX_015));
    assert_eq!(
        e.data().unwrap()["input"],
        json!({"source":mux().to_string(),"transactionFee":{"inclusion":"99"}})
    );
}

#[test]
fn maximum_fee_diagnostic_includes_the_total_limit() {
    let e = classic().fee(Max(0)).build().unwrap_err();
    assert!(e.is(BTX_016));
    assert_eq!(e.data().unwrap()["input"]["transactionFee"]["max"], "0");
}
