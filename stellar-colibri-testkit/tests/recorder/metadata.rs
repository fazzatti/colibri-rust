use super::*;
use stellar_colibri::{
    processes::{RestorePreamble, SimulationStateChange, Submission, parse_simulation},
    xdr::*,
};
fn event(type_: ContractEventType) -> ContractEvent {
    ContractEvent {
        type_,
        contract_id: Some(ContractId(Hash([1; 32]))),
        ..Default::default()
    }
}
fn diag(type_: ContractEventType, ok: bool) -> DiagnosticEvent {
    DiagnosticEvent {
        in_successful_contract_call: ok,
        event: event(type_),
    }
}
fn ttl(n: u32) -> LedgerEntry {
    LedgerEntry {
        data: LedgerEntryData::Ttl(TtlEntry {
            key_hash: Hash([4; 32]),
            live_until_ledger_seq: n,
        }),
        ..Default::default()
    }
}
fn group(changes: Vec<LedgerEntryChange>) -> LedgerEntryChanges {
    LedgerEntryChanges(changes.try_into().unwrap())
}
fn rent() -> SorobanTransactionMetaExt {
    SorobanTransactionMetaExt::V1(SorobanTransactionMetaExtV1 {
        total_non_refundable_resource_fee_charged: 11,
        total_refundable_resource_fee_charged: 20,
        rent_fee_charged: 9_007_199_254_740_993,
        ..Default::default()
    })
}
fn success(meta: TransactionMeta) -> Submission {
    Submission::from_rpc(
        "id",
        support::transaction_response(
            &Default::default(),
            TransactionResultResult::TxSuccess(Default::default()),
            meta,
        ),
    )
    .unwrap()
}

#[test]
fn simulation_leaves_unavailable_evidence_absent() {
    let sim = parse_simulation(simulation()).unwrap();
    let p = TestRecorder::default().simulation(&sim, "a");
    assert_eq!(
        p,
        ResourceProfile {
            stage: "a".into(),
            ..Default::default()
        }
    );
}

#[test]
fn simulation_with_empty_events_and_changes_exposes_zero() {
    let mut v = simulation();
    v["events"] = json!([]);
    v["stateChanges"] = json!([]);
    let p = detailed().simulation(&parse_simulation(v).unwrap(), "test");
    assert_eq!(p.events.unwrap().count, 0);
    assert_eq!(p.ledger_changes.unwrap().updated, 0);
}

#[test]
fn native_arrays_preserve_measurements_without_raw_json() {
    let mut sim = parse_simulation(simulation()).unwrap();
    sim.events.push(diag(ContractEventType::Contract, true));
    sim.state_changes.push(SimulationStateChange {
        kind: "created".into(),
        key: Default::default(),
        before: None,
        after: Some(ttl(4)),
    });
    let p = detailed().simulation(&sim, "test");
    assert_eq!(p.events.unwrap().contract_count, 1);
    assert_eq!(p.ledger_changes.unwrap().created, 1);
}

#[test]
fn restoration_keeps_a_separate_budget() {
    let mut sim = parse_simulation(simulation()).unwrap();
    sim.restore_preamble = Some(RestorePreamble {
        min_resource_fee: 201,
        transaction_data: Default::default(),
    });
    let p = detailed().simulation(&sim, "stage");
    assert_eq!(p.min_resource_fee.as_deref(), Some("150"));
    assert_eq!(p.instructions, Some(1300));
    let restoration = p.restoration.unwrap();
    assert_eq!(restoration["resources"]["instructions"], 0);
    assert_eq!(restoration["minResourceFee"], "201");
}

#[test]
fn no_restore_cost_without_opt_in() {
    let mut sim = parse_simulation(simulation()).unwrap();
    sim.restore_preamble = Some(RestorePreamble {
        min_resource_fee: 201,
        transaction_data: Default::default(),
    });
    assert!(
        TestRecorder::default()
            .simulation(&sim, "stage")
            .restoration
            .is_none()
    );
}

#[test]
fn v3_ignores_successful_event_mirrors() {
    use ContractEventType::*;
    let meta = TransactionMeta::V3(TransactionMetaV3 {
        soroban_meta: Some(SorobanTransactionMeta {
            events: vec![event(Contract), event(System)].try_into().unwrap(),
            diagnostic_events: vec![
                diag(Contract, true),
                diag(Contract, false),
                diag(Diagnostic, true),
            ]
            .try_into()
            .unwrap(),
            ..Default::default()
        }),
        ..Default::default()
    });
    let data = detailed().confirmed_events(&meta).unwrap();
    assert_eq!(
        (
            data.contract_count,
            data.system_count,
            data.diagnostic_count
        ),
        (1, 1, 2)
    );
    assert_eq!(data.count, 2);
    assert_eq!(data.omitted, 0);
    assert_eq!(data.items.unwrap()[2]["source"], "diagnostic");
}

#[test]
fn v4_separates_operation_and_transaction_events() {
    use ContractEventType::*;
    let meta = TransactionMeta::V4(TransactionMetaV4 {
        operations: vec![OperationMetaV2 {
            events: vec![event(Contract)].try_into().unwrap(),
            ..Default::default()
        }]
        .try_into()
        .unwrap(),
        events: vec![TransactionEvent {
            event: event(System),
            stage: TransactionEventStage::AfterTx,
        }]
        .try_into()
        .unwrap(),
        diagnostic_events: vec![diag(Diagnostic, true)].try_into().unwrap(),
        ..Default::default()
    });
    let data = detailed().confirmed_events(&meta).unwrap();
    assert_eq!((data.count, data.diagnostic_count), (2, 1));
    let items = data.items.unwrap();
    assert_eq!(items[0]["operationIndex"], 0);
    assert_eq!(items[1]["stage"], "afterTx");
    assert_eq!(items[2]["type"], "diagnostic");
}

#[test]
fn simulation_failed_subcalls_are_diagnostic() {
    let data = detailed()
        .simulation_events(&[
            diag(ContractEventType::Contract, false),
            diag(ContractEventType::Diagnostic, true),
        ])
        .unwrap();
    assert_eq!(data.diagnostic_count, 2);
    assert_eq!(data.count, 0);
}

#[test]
fn no_v3_soroban_meta_yields_no_events() {
    assert!(
        detailed()
            .confirmed_events(&TransactionMeta::V3(Default::default()))
            .is_none()
    );
}

#[test]
fn classic_meta_omits_events() {
    assert!(
        detailed()
            .confirmed_events(&TransactionMeta::V2(Default::default()))
            .is_none()
    );
}

#[test]
fn disabling_events_omits_simulated_and_confirmed() {
    let r = TestRecorder::new(RecorderOptions {
        events: Detail::None,
        ..configured()
    })
    .unwrap();
    assert_eq!(r.simulation_events(&[]), None);
    assert_eq!(r.confirmed_events(&support::meta(None)), None);
}

#[test]
fn summary_counts_do_not_keep_items() {
    let evidence = TestRecorder::default()
        .simulation_events(&[diag(ContractEventType::System, true)])
        .unwrap();
    assert_eq!(evidence.system_count, 1);
    assert_eq!(evidence.omitted, 1);
    assert!(evidence.items.is_none());
}

#[test]
fn limit_only_applies_to_payloads() {
    let mut options = configured();
    options.limits.entries = 1;
    let r = TestRecorder::new(options).unwrap();
    let evidence = r
        .simulation_events(&[
            DiagnosticEvent::default(),
            diag(ContractEventType::Contract, true),
        ])
        .unwrap();
    assert_eq!(evidence.omitted, 1);
    assert_eq!(evidence.contract_count, 1);
    assert_eq!(evidence.items.unwrap().as_array().unwrap().len(), 1);
}

#[test]
fn sanitizer_applies_before_evidence_is_retained() {
    let options = RecorderOptions {
        sanitize: Some(Arc::new(|_| Ok(json!("removed")))),
        ..configured()
    };
    let e = TestRecorder::new(options)
        .unwrap()
        .simulation_events(&[diag(ContractEventType::Contract, true)])
        .unwrap();
    assert_eq!(e.items, Some(json!("removed")));
    assert_eq!(e.count, 1);
}

#[test]
fn v4_counts_before_operation_and_after_changes_in_order() {
    use LedgerEntryChange::*;
    let m = TransactionMeta::V4(TransactionMetaV4 {
        tx_changes_before: group(vec![State(ttl(3)), Created(Default::default())]),
        operations: vec![OperationMetaV2 {
            changes: group(vec![
                Updated(ttl(7)),
                Restored(Default::default()),
                Removed(LedgerKey::default()),
            ]),
            ..Default::default()
        }]
        .try_into()
        .unwrap(),
        tx_changes_after: group(vec![
            Updated(ttl(7)),
            Removed(ttl(7).data.to_key()),
            Updated(ttl(9)),
        ]),
        ..Default::default()
    });
    let s = detailed().confirmed_changes(&m).unwrap();
    assert_eq!((s.created, s.updated, s.restored, s.removed), (1, 3, 1, 2));
    assert_eq!((s.ttl_extended, s.ttl_unknown), (1, 1));
    let items = s.items.unwrap();
    assert_eq!(items[0]["phase"], "before");
    assert_eq!(items[1]["ttlBefore"], 3);
    assert_eq!(items[1]["operationIndex"], 0);
    assert_eq!(items[4]["phase"], "after");
}

#[test]
fn v0_collects_classic_mutations() {
    let m = TransactionMeta::V0(
        vec![OperationMeta {
            changes: group(vec![LedgerEntryChange::Updated(Default::default())]),
        }]
        .try_into()
        .unwrap(),
    );
    let s = detailed().confirmed_changes(&m).unwrap();
    assert_eq!(s.updated, 1);
    assert_eq!(s.ttl_unknown, 0);
}

#[test]
fn v1_treats_transaction_changes_as_before() {
    let m = TransactionMeta::V1(TransactionMetaV1 {
        tx_changes: group(vec![LedgerEntryChange::Created(ttl(1))]),
        ..Default::default()
    });
    assert_eq!(
        detailed().confirmed_changes(&m).unwrap().items.unwrap()[0]["phase"],
        "before"
    );
}

#[test]
fn v2_limit_keeps_later_counts() {
    let m = TransactionMeta::V2(TransactionMetaV2 {
        tx_changes_after: group(vec![
            LedgerEntryChange::State(Default::default()),
            LedgerEntryChange::Created(ttl(1)),
            LedgerEntryChange::Updated(ttl(2)),
        ]),
        ..Default::default()
    });
    let mut options = configured();
    options.limits.entries = 1;
    let s = TestRecorder::new(options)
        .unwrap()
        .confirmed_changes(&m)
        .unwrap();
    assert_eq!(s.items.unwrap().as_array().unwrap().len(), 1);
    assert_eq!(s.ttl_extended, 1);
}

#[test]
fn v3_summary_omits_entries() {
    let m = TransactionMeta::V3(TransactionMetaV3 {
        tx_changes_after: group(vec![LedgerEntryChange::Created(ttl(1))]),
        ..Default::default()
    });
    let s = TestRecorder::new(RecorderOptions {
        capture: CaptureLevel::Results,
        ..configured()
    })
    .unwrap()
    .confirmed_changes(&m)
    .unwrap();
    assert!(s.items.is_none());
    assert_eq!(s.created, 1);
}

#[test]
fn simulation_classifies_before_and_after() {
    let item = SimulationStateChange {
        kind: "".into(),
        key: Default::default(),
        before: None,
        after: None,
    };
    let s = detailed()
        .simulation_changes(&[
            SimulationStateChange {
                before: Some(ttl(8)),
                after: Some(ttl(9)),
                ..item.clone()
            },
            SimulationStateChange {
                before: Some(ttl(3)),
                ..item.clone()
            },
            SimulationStateChange {
                after: Some(ttl(5)),
                ..item.clone()
            },
            item,
        ])
        .unwrap();
    assert_eq!(
        (s.updated, s.removed, s.created, s.ttl_extended),
        (1, 1, 1, 1)
    );
    let v = s.items.unwrap();
    assert_eq!(v[0]["ttlBefore"], 8);
    assert_eq!(v[1]["kind"], "removed");
    assert_eq!(v[2]["kind"], "created");
}

#[test]
fn disabled_change_evidence_is_absent() {
    let r = TestRecorder::default();
    assert_eq!(r.simulation_changes(&[]), None);
    assert_eq!(r.confirmed_changes(&support::meta(None)), None);
}

#[test]
fn keeps_exact_confirmed_rent() {
    let m = TransactionMeta::V4(TransactionMetaV4 {
        soroban_meta: Some(SorobanTransactionMetaV2 {
            ext: rent(),
            ..Default::default()
        }),
        ..Default::default()
    });
    let mut e = ExecutionEvidence::default();
    detailed().confirmed(&success(m), &mut e);
    assert_eq!(e.fee_charged.as_deref(), Some("125"));
    assert_eq!(
        e.resource_fees.unwrap()["rentFeeCharged"],
        "9007199254740993"
    );
    assert_eq!(e.chain, ChainStatus::ConfirmedSuccess);
}

#[test]
fn v3_rent_is_independent_of_v4() {
    let m = TransactionMeta::V3(TransactionMetaV3 {
        soroban_meta: Some(SorobanTransactionMeta {
            ext: rent(),
            ..Default::default()
        }),
        ..Default::default()
    });
    let mut e = ExecutionEvidence::default();
    detailed().confirmed(&success(m), &mut e);
    assert_eq!(
        e.resource_fees.unwrap()["totalRefundableResourceFeeCharged"],
        "20"
    );
}

#[test]
fn no_fee_estimates_for_classic_meta() {
    let mut e = ExecutionEvidence::default();
    detailed().confirmed(&success(TransactionMeta::V2(Default::default())), &mut e);
    assert_eq!(e.resource_fees, None);
}

#[test]
fn no_rent_without_extension() {
    let mut e = ExecutionEvidence::default();
    detailed().confirmed(&success(support::meta(None)), &mut e);
    assert_eq!(e.resource_fees, None);
}

#[test]
fn no_rent_without_v4_metadata() {
    let mut e = ExecutionEvidence::default();
    detailed().confirmed(&success(TransactionMeta::V4(Default::default())), &mut e);
    assert_eq!(e.resource_fees, None);
}

#[test]
fn no_rent_without_v3_metadata() {
    let mut e = ExecutionEvidence::default();
    detailed().confirmed(&success(TransactionMeta::V3(Default::default())), &mut e);
    assert_eq!(e.resource_fees, None);
}

#[test]
fn failed_tx_still_retains_events_with_fees_disabled() {
    let err=STX_010.data(json!({"resultXDR":encoded(&TransactionResult::default()),"resultMetaXDR":encoded(&support::meta(None))}));
    let mut e = ExecutionEvidence::default();
    TestRecorder::default().failed(&err, &mut e);
    assert_eq!(e.chain, ChainStatus::ConfirmedFailed);
    assert!(e.fee_charged.is_none());
    assert_eq!(e.events.unwrap().count, 0);
}

#[test]
fn unknown_failure_is_independent_from_chain_status() {
    let mut e = ExecutionEvidence {
        chain: ChainStatus::Unknown,
        ..Default::default()
    };
    detailed().failed(&plugin_failure(), &mut e);
    assert_eq!(e.chain, ChainStatus::Unknown);
}

#[test]
fn failure_without_evidence_omits_charges() {
    let mut e = ExecutionEvidence::default();
    detailed().failed(&STX_010.failure(), &mut e);
    assert_eq!(e.chain, ChainStatus::ConfirmedFailed);
    assert_eq!(e.fee_charged, None);
    assert_eq!(e.events, None);
}
