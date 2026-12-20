use super::*;
use TransactionFee::*;
fn assembly(fee: i64) -> Assembly {
    Assembly {
        data: Some(data(fee)),
        ..Default::default()
    }
}

#[test]
fn assembles_without_data() {
    let e = Assembly::default().assemble(&base()).unwrap();
    assert_eq!(resource_fee(&e), 0);
    assert_eq!(e, base());
}

#[test]
fn preserves_incoming_inclusion() {
    let e = assembly(30000).assemble(&with_fee(&base(), 205)).unwrap();
    assert_eq!(inclusion_fee(&e), 205);
    assert_eq!(total_fee(&e), 30205);
}

#[test]
fn overrides_without_mutation() {
    let settings = assembly(30000).with_resource_fee("35000").unwrap();
    let e = assemble_transaction(&base(), &settings).unwrap();
    assert_eq!(total_fee(&e), 35100);
    assert_eq!(settings.data.unwrap(), data(30000));
}

#[test]
fn resource_override_without_data() {
    let e = Assembly::default()
        .with_resource_fee("200")
        .unwrap()
        .assemble(&base())
        .unwrap();
    assert_eq!(total_fee(&e), 300);
}

#[test]
fn max_accounts_for_override() {
    let e = Assembly {
        transaction_fee: Some(Max(50000)),
        resource_fee: Some(35000),
        ..assembly(30000)
    }
    .assemble(&base())
    .unwrap();
    assert_eq!(inclusion_fee(&e), 15000);
}

#[test]
fn replaces_assembled_resources() {
    let e = assembly(30000).assemble(&fixture("assembled")).unwrap();
    assert_eq!(total_fee(&e), 45610);
    assert_eq!(inclusion_fee(&e), 15610);
}

#[test]
fn explicit_base() {
    let e = Assembly {
        transaction_fee: Some(Base(101)),
        ..assembly(30000)
    }
    .assemble(&base())
    .unwrap();
    assert_eq!(total_fee(&e), 30101);
}

#[test]
fn exact_inclusion() {
    let e = Assembly {
        transaction_fee: Some(Inclusion(199)),
        ..assembly(30000)
    }
    .assemble(&base())
    .unwrap();
    assert_eq!(total_fee(&e), 30199);
}

#[test]
fn cap_remaining_is_inclusion() {
    let e = Assembly {
        transaction_fee: Some(Max(40001)),
        ..assembly(30000)
    }
    .assemble(&base())
    .unwrap();
    assert_eq!(inclusion_fee(&e), 10001);
}

#[test]
fn missing_fee_mode() {
    assert!(
        TransactionFee::from_json(&json!({}), FeeStage::Assemble)
            .unwrap_err()
            .is(ASM_007)
    );
}

#[test]
fn assembly_amount_errors() {
    assert!(
        TransactionFee::from_json(&json!({"base":123}), FeeStage::Assemble)
            .unwrap_err()
            .is(ASM_008)
    );
    assert!(
        TransactionFee::from_json(&json!({"inclusion":"NaN"}), FeeStage::Assemble)
            .unwrap_err()
            .is(ASM_009)
    );
    assert!(
        TransactionFee::from_json(&json!({"max":null}), FeeStage::Assemble)
            .unwrap_err()
            .is(ASM_010)
    );
}

#[test]
fn invalid_base() {
    assert!(
        Assembly {
            transaction_fee: Some(Base(0)),
            ..Default::default()
        }
        .assemble(&base())
        .unwrap_err()
        .is(ASM_011)
    );
}

#[test]
fn insufficient_inclusion() {
    assert!(
        Assembly {
            transaction_fee: Some(Inclusion(99)),
            ..Default::default()
        }
        .assemble(&base())
        .unwrap_err()
        .is(ASM_012)
    );
}

#[test]
fn low_cap() {
    let e = Assembly {
        transaction_fee: Some(Max(35099)),
        ..assembly(35000)
    }
    .assemble(&base())
    .unwrap_err();
    assert!(e.is(ASM_013));
}

#[test]
fn malformed_resource_override() {
    assert!(
        Assembly::default()
            .with_resource_fee("-1")
            .unwrap_err()
            .is(ASM_016)
    );
}

#[test]
fn resource_below_simulation() {
    let e = assembly(30000)
        .with_resource_fee("20000")
        .unwrap()
        .assemble(&base())
        .unwrap_err();
    assert!(e.is(ASM_017));
}

#[test]
fn resource_above_limit() {
    let e = assembly(30000)
        .with_resource_fee("4294967296")
        .unwrap()
        .assemble(&base())
        .unwrap_err();
    assert!(e.is(ASM_014));
}

#[test]
fn final_fee_above_limit() {
    let e = assembly(u32::MAX.into()).assemble(&base()).unwrap_err();
    assert!(e.is(ASM_014));
}

#[test]
fn negative_current_inclusion() {
    let invalid = with_fee(&fixture("assembled"), 1);
    assert!(assembly(100).assemble(&invalid).unwrap_err().is(ASM_015));
}

#[test]
fn unique_assembly_codes() {
    let n = ALL
        .iter()
        .filter(|c| c.code.starts_with("ASM_"))
        .map(|v| v.code)
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    assert_eq!(n, 18);
}

#[test]
fn preserves_operation_muxed_source() {
    let e = assembly(100).assemble(&base()).unwrap();
    assert_eq!(operations(&e)[0].source_account, Some(mux()));
    assert_eq!(
        wire::encode(&operations(&e)[0]).unwrap(),
        wire::encode(&invoke_op()).unwrap()
    );
}

#[test]
fn minimal_invoke() {
    let e = assemble_transaction(&base(), &Default::default()).unwrap();
    assert_eq!(tx(&e).memo, Memo::Id(100));
    assert_eq!(tx(&e).fee, 100);
}

#[test]
fn resource_data_from_xdr() {
    let settings = Assembly::default()
        .with_xdr(&wire::base64(&data(8000)).unwrap())
        .unwrap();
    let e = settings.assemble(&base()).unwrap();
    assert_eq!(total_fee(&e), 8100);
}

#[test]
fn sequence_above_js_precision() {
    let e = assembly(2000).assemble(&base()).unwrap();
    assert_eq!(tx(&e).seq_num.0, 9007199254740996);
}

#[test]
fn preserves_extra_signers() {
    let extra = SignerKey::HashX(Uint256([7; 32]));
    let src = call()
        .preconditions(TransactionPreconditions {
            extra_signers: vec![extra.clone()],
            ..Default::default()
        })
        .build()
        .unwrap();
    assert_eq!(
        v2(&assembly(7).assemble(&src).unwrap())
            .extra_signers
            .as_slice(),
        &[extra]
    );
}

#[test]
fn authorized_operation() {
    let auth = SorobanAuthorizationEntry::default();
    let e = assembly(700)
        .with_auth(vec![auth.clone()])
        .unwrap()
        .assemble(&base())
        .unwrap();
    assert_eq!(e.auths().next(), Some(&auth));
    assert_eq!(resource_fee(&e), 700);
}

#[test]
fn classic_cannot_be_assembled() {
    assert!(
        assembly(0)
            .assemble(&fixture("classic"))
            .unwrap_err()
            .is(ASM_002)
    );
}

#[test]
fn malformed_data() {
    assert!(Assembly::default().with_xdr("bad").unwrap_err().is(ASM_006));
}

#[test]
fn oversized_authorization() {
    let mut entry = SorobanAuthorizationEntry::default();
    for _ in 0..50 {
        entry.root_invocation = SorobanAuthorizedInvocation {
            sub_invocations: vec![entry.root_invocation].try_into().unwrap(),
            ..Default::default()
        };
    }
    let err = assembly(0)
        .with_auth(vec![entry])
        .unwrap()
        .assemble(&base())
        .unwrap_err();
    assert!(err.is(ASM_004));
}

#[test]
fn oversized_footprint() {
    let mut settings = assembly(0);
    let mut key = ScVal::Void;
    for _ in 0..50 {
        key = values::vector(vec![key]).unwrap();
    }
    settings
        .data
        .as_mut()
        .unwrap()
        .resources
        .footprint
        .read_only = vec![LedgerKey::ContractData(LedgerKeyContractData {
        key,
        ..Default::default()
    })]
    .try_into()
    .unwrap();
    assert!(settings.assemble(&base()).unwrap_err().is(ASM_005));
}

#[test]
fn wire_encoding_after_repricing() {
    let config = TransactionResources {
        write_bytes: Pad(Percent(0.5)),
        resource_fee: Pad(Amount(5000)),
        ..Default::default()
    };
    let e = Assembly {
        resources: Some(config),
        transaction_fee: Some(Max(50000)),
        ..assembly(29390)
    }
    .assemble(&base())
    .unwrap();
    assert_eq!(wire::base64(&e).unwrap(), read("assembled"));
    let repriced = with_fee(&e, 50101);
    assert_eq!(with_fee(&repriced, 50000), e);
}

#[test]
fn repriced_muxed_classic_source() {
    let e = with_fee(&fixture("conditioned"), 500);
    assert_eq!(source(&e), mux());
    assert_eq!(total_fee(&e), 500);
}

#[test]
fn resource_policy_applies_once() {
    let resources = TransactionResources {
        write_bytes: Pad(Amount(10)),
        resource_fee: Pad(Amount(100)),
        ..Default::default()
    };
    let settings = Assembly {
        resources: Some(resources),
        ..assembly(29390)
    };
    let e = settings.assemble(&base()).unwrap();
    assert_eq!(total_fee(&e), 29590);
    assert_eq!(inclusion_fee(&e), 100);
    assert_eq!(settings.data.as_ref().unwrap().resource_fee, 29390);
    let capped = Assembly {
        transaction_fee: Some(Max(29589)),
        ..settings
    };
    assert!(capped.assemble(&base()).unwrap_err().is(ASM_013));
}

#[test]
fn restoration_is_not_invoke() {
    let e = TransactionBuilder::new(id())
        .sequence(1)
        .operation(Operation {
            source_account: None,
            body: OperationBody::RestoreFootprint(Default::default()),
        })
        .build()
        .unwrap();
    assert!(is_smart_contract(&e, false));
    assert!(assembly(0).assemble(&e).unwrap_err().is(ASM_003));
}

#[test]
fn legacy_inner_promoted() {
    let e = TransactionEnvelope::TxV0(TransactionV0Envelope {
        tx: TransactionV0 {
            fee: 100,
            operations: vec![invoke_op()].try_into().unwrap(),
            ..Default::default()
        },
        ..Default::default()
    });
    let assembled = assembly(80).assemble(&e).unwrap();
    assert_eq!(tx(&assembled).fee, 180);
}

#[test]
fn conflicts_rejected() {
    let settings = Assembly {
        resources: Some(Default::default()),
        resource_fee: Some(100),
        ..assembly(0)
    };
    assert!(settings.assemble(&base()).unwrap_err().is(RES_001));
}

#[test]
fn invalid_simulated_fee() {
    assert!(assembly(-1).assemble(&base()).unwrap_err().is(ASM_016));
}

#[test]
fn preserves_absent_operation_source() {
    let mut operation = invoke_op();
    operation.source_account = None;
    let env = TransactionBuilder::new(id())
        .sequence(9771475800162305)
        .operation(operation.clone())
        .build_at(0)
        .unwrap();
    let assembled = assembly(100).assemble(&env).unwrap();
    assert_eq!(
        wire::encode(&operations(&assembled)[0]).unwrap(),
        wire::encode(&operation).unwrap()
    );
    assert!(operations(&assembled)[0].source_account.is_none());
}

#[test]
fn preserves_operation_account_source() {
    let mut operation = invoke_op();
    operation.source_account = Some(second().into());
    let env = TransactionBuilder::new(id())
        .sequence(9771475800162305)
        .operation(operation.clone())
        .build_at(0)
        .unwrap();
    let assembled = assembly(100).assemble(&env).unwrap();
    assert_eq!(
        wire::encode(&operations(&assembled)[0]).unwrap(),
        wire::encode(&operation).unwrap()
    );
    assert_eq!(
        operations(&assembled)[0].source_account,
        Some(second().into())
    );
}
