use super::*;

pub(super) fn bump(
    e: &StellarEnv,
    t: &TransactionEnvelope,
    n: u8,
    fee: i64,
) -> TransactionEnvelope {
    let b = TransactionEnvelope::TxFeeBump(FeeBumpTransactionEnvelope {
        tx: FeeBumpTransaction {
            fee_source: id(n).into(),
            fee,
            inner_tx: FeeBumpTransactionInnerTx::Tx(tx::inner(t)),
            ..Default::default()
        },
        ..Default::default()
    });
    sign(e, b, &[n])
}

#[test]
fn manual_queue_fork_dedup_and_fee_bump_replacement() {
    let e = with(EnvConfig {
        mode: CloseMode::Manual,
        capacity: 1,
        history: 2,
        ..Default::default()
    });
    let t = signed(&e, 1, xlm(2, 9));
    let ack = e.submit(t.clone()).unwrap();
    let hash = ack.hash();
    assert_eq!(ack.json()["status"], "PENDING");
    assert_eq!(e.submit(t.clone()).unwrap().json()["status"], "DUPLICATE");
    assert!(e.receipt(&hash).is_none());
    assert_eq!(e.pending(), vec![t.clone()]);
    for candidate in [
        signed(&e, 1, xlm(2, 12)),
        signed(&e, 2, xlm(1, 9)),
        bump(&e, &t, 4, 900),
    ] {
        assert_eq!(
            e.submit(candidate).unwrap().json()["status"],
            "TRY_AGAIN_LATER"
        );
    }
    let twin = Snapshot::from_json(&e.snapshot().to_json())
        .unwrap()
        .restore();
    let sibling = e.fork();
    let r = twin.close_ledger().unwrap();
    assert_eq!(r, sibling.close_ledger().unwrap());
    assert!(r[0].is_success());
    assert_eq!(sibling.receipt(&hash).unwrap(), r[0]);
    assert!(matches!(
        sibling.execute(t.clone()),
        Err(EnvError::Rejected(_))
    ));
    sibling.advance_ledgers(2).unwrap();
    assert!(sibling.receipt(&hash).is_none());
    assert_eq!(e.header().ledger_seq, 1);
    let higher = bump(&e, &t, 4, 2500);
    let replace = e.submit(higher.clone()).unwrap();
    assert!(matches!(replace, Admission::Pending(_)));
    assert_eq!(e.pending(), vec![higher]);
    let r = e.close_ledger().unwrap().remove(0);
    assert_eq!(r.hash, replace.hash());
    assert!(matches!(r.result.result, Tr::TxFeeBumpInnerSuccess(_)));
    assert_eq!(r.result.fee_charged, 200);
    assert_eq!(e.balance(&id(4)).unwrap(), e.config().funding - 200);
    assert_eq!(e.balance(&id(1)).unwrap(), e.config().funding - 9);
    assert!(e.receipt(&hash).is_none());
    e.set_mode(CloseMode::Auto);
    let failing = bump(&e, &signed(&e, 1, xlm(99, 1)), 2, 300);
    let ack = e.submit(failing).unwrap();
    let failure = e.receipt(&ack.hash()).unwrap();
    assert!(matches!(failure.result.result, Tr::TxFeeBumpInnerFailed(_)));
}

#[test]
fn admission_vs_included_failure_and_atomic_operations() {
    let e = env();
    let initial = seq(&e, 1);
    let a = build(&e, 1, vec![op(xlm(2, 1))]);
    rejected(&e, unsigned(a.clone()), Tr::TxBadAuth);
    rejected(&e, unsigned(build(&e, 1, vec![])), Tr::TxMissingOperation);
    rejected(
        &e,
        unsigned(Transaction {
            fee: 1,
            ..a.clone()
        }),
        Tr::TxInsufficientFee,
    );
    rejected(
        &e,
        unsigned(Transaction {
            source_account: id(99).into(),
            ..a.clone()
        }),
        Tr::TxNoAccount,
    );
    rejected(
        &e,
        unsigned(Transaction {
            seq_num: SequenceNumber(5),
            ..a.clone()
        }),
        Tr::TxBadSeq,
    );
    let v0 = TransactionEnvelope::TxV0(TransactionV0Envelope {
        tx: TransactionV0 {
            operations: a.operations.clone(),
            ..Default::default()
        },
        ..Default::default()
    });
    rejected(&e, v0, Tr::TxNotSupported);
    e.create_account(&id(6), 10_000_000).unwrap();
    rejected(&e, signed(&e, 6, xlm(2, 1)), Tr::TxInsufficientBalance);
    let t = signed(&e, 1, xlm(2, 1));
    rejected(&e, sign(&e, t.clone(), &[2]), Tr::TxBadAuthExtra);
    rejected(&e, bump(&e, &t, 99, 500), Tr::TxNoAccount);
    assert_eq!(seq(&e, 1), initial);
    let r = multi(&e, &[1], vec![op(xlm(2, 5)), op(xlm(99, 8))]);
    assert!(!r.is_success());
    assert_eq!(r.json().unwrap()["status"], "FAILED");
    assert_eq!(r.result.fee_charged, 200);
    assert_eq!(seq(&e, 1), initial + 1);
    assert_eq!(e.balance(&id(2)).unwrap(), e.config().funding);
    assert_eq!(e.balance(&id(1)).unwrap(), e.config().funding - 200);
    assert!(r.meta_v4().unwrap().operations.is_empty());
    assert!(!r.fee_changes.0.is_empty());
    assert!(!r.meta_v4().unwrap().tx_changes_before.0.is_empty());
    let mut old = r;
    old.meta = TransactionMeta::V0(Default::default());
    assert!(old.json().is_err());
    let r = multi(&e, &[1, 99], vec![from(99, xlm(2, 1))]);
    assert!(matches!(r.result.result,Tr::TxFailed(ref v) if v[0]==OperationResult::OpNoAccount));
}

#[test]
fn times_sequence_age_and_conflicting_queue_changes() {
    let e = env();
    let now = e.config().timestamp;
    let base = build(&e, 1, vec![op(xlm(2, 2))]);
    let time = |min, max| {
        Preconditions::Time(TimeBounds {
            min_time: TimePoint(min),
            max_time: TimePoint(max),
        })
    };
    let cond = |c| {
        unsigned(Transaction {
            cond: c,
            ..base.clone()
        })
    };
    rejected(&e, cond(time(now + 20, 0)), Tr::TxTooEarly);
    rejected(&e, cond(time(0, now - 1)), Tr::TxTooLate);
    let age = |gap, secs| {
        Preconditions::V2(PreconditionsV2 {
            min_seq_ledger_gap: gap,
            min_seq_age: Duration(secs),
            ..Default::default()
        })
    };
    rejected(&e, cond(age(2, 0)), Tr::TxBadMinSeqAgeOrGap);
    let bounds = |max| {
        Preconditions::V2(PreconditionsV2 {
            ledger_bounds: Some(LedgerBounds {
                min_ledger: 1,
                max_ledger: max,
            }),
            ..Default::default()
        })
    };
    rejected(&e, cond(bounds(1)), Tr::TxTooLate);
    let r = e.execute(sign(&e, cond(time(now, now)), &[1])).unwrap();
    assert_eq!(r.result.result, Tr::TxTooLate);
    let t = build(&e, 1, vec![op(xlm(2, 2))]);
    rejected(
        &e,
        unsigned(Transaction {
            cond: age(0, 10),
            ..t.clone()
        }),
        Tr::TxBadMinSeqAgeOrGap,
    );
    let min = |n| {
        Preconditions::V2(PreconditionsV2 {
            min_seq_num: Some(SequenceNumber(n)),
            ..Default::default()
        })
    };
    rejected(
        &e,
        unsigned(Transaction {
            cond: min(0),
            seq_num: SequenceNumber(1),
            ..t.clone()
        }),
        Tr::TxBadSeq,
    );
    rejected(
        &e,
        unsigned(Transaction {
            cond: min(i64::MAX),
            ..t.clone()
        }),
        Tr::TxBadSeq,
    );
    let jump = Transaction {
        cond: min(0),
        seq_num: SequenceNumber(t.seq_num.0 + 5),
        ..t
    };
    assert!(
        e.execute(sign(&e, unsigned(jump), &[1]))
            .unwrap()
            .is_success()
    );
    e.set_mode(CloseMode::Manual);
    let old = signed(&e, 2, xlm(1, 2));
    let first = sign(
        &e,
        unsigned(build(
            &e,
            1,
            vec![from(
                2,
                Op::BumpSequence(BumpSequenceOp {
                    bump_to: SequenceNumber(seq(&e, 2) + 10),
                }),
            )],
        )),
        &[1, 2],
    );
    e.submit(first).unwrap();
    e.submit(old).unwrap();
    let rows = e.close_ledger().unwrap();
    assert!(rows[0].is_success());
    assert_eq!(rows[1].result.result, Tr::TxBadSeq);
}

#[test]
fn outer_auth_bounds_and_pending_source_merged() {
    let e = env();
    let t = signed(&e, 1, xlm(2, 15));
    let fee = bump(&e, &t, 3, 500);
    let TransactionEnvelope::TxFeeBump(mut v) = fee.clone() else {
        panic!()
    };
    v.signatures = Default::default();
    rejected(&e, TransactionEnvelope::TxFeeBump(v), Tr::TxBadAuth);
    rejected(&e, sign(&e, fee, &[1]), Tr::TxBadAuthExtra);
    let cond = Preconditions::V2(PreconditionsV2 {
        ledger_bounds: Some(LedgerBounds {
            min_ledger: 1,
            max_ledger: 10,
        }),
        time_bounds: Some(TimeBounds {
            min_time: TimePoint(1),
            max_time: TimePoint(0),
        }),
        ..Default::default()
    });
    let t = unsigned(Transaction {
        cond,
        ..build(&e, 1, vec![op(xlm(2, 2))])
    });
    assert!(e.execute(sign(&e, t, &[1])).unwrap().is_success());
    e.set_mode(CloseMode::Manual);
    let merger = sign(
        &e,
        unsigned(build(&e, 1, vec![from(2, Op::AccountMerge(id(3).into()))])),
        &[1, 2],
    );
    e.submit(merger).unwrap();
    e.submit(signed(&e, 2, xlm(4, 1))).unwrap();
    let r = e.close_ledger().unwrap();
    assert!(r[0].is_success());
    assert_eq!(r[1].result.result, Tr::TxNoAccount);
    let e = with(EnvConfig {
        sequence: i32::MAX as u32,
        ..Default::default()
    });
    let tx = signed(&e, 1, xlm(2, 1));
    assert!(e.submit(tx.clone()).is_err());
    assert!(e.execute(tx).is_err());
    assert!(e.pending().is_empty());
}

#[test]
fn rpc_preserves_inner_hash_for_both_fee_bump_results() {
    let e = env();
    for to in [2, 92] {
        let inner = signed(&e, 1, xlm(to, 1));
        let expected = inner.hash(digest(&e.config().passphrase)).unwrap();
        let r = e.execute(bump(&e, &inner, 3, 500)).unwrap();
        assert_eq!(r.json().unwrap()["innerTxHash"], hex::encode(expected));
        let page = e.rpc("getEvents", json!({"startLedger":r.ledger})).unwrap();
        assert_eq!(page["events"][0]["innerTxHash"], hex::encode(expected));
    }
}

#[test]
fn payer_touches_precede_the_inner_fee_bump_changes() {
    let e = env();
    let mut tx = bump(&e, &signed(&e, 1, xlm(3, 1)), 2, 500);
    let r = e.fork().execute(tx.clone()).unwrap();
    let changes = &r.meta_v4().unwrap().tx_changes_before.0;
    let [
        LedgerEntryChange::State(old),
        LedgerEntryChange::Updated(new),
        _,
        _,
    ] = changes.as_slice()
    else {
        panic!()
    };
    assert_eq!(old, new);
    assert_eq!(old.to_key(), ledger::account_key(&id(2)));
    let hash = tx.hash(e.state().network_id()).unwrap();
    let TransactionEnvelope::TxFeeBump(ref mut b) = tx else {
        panic!()
    };
    b.signatures = Default::default();
    ok(&e, 2, signer(SignerKey::PreAuthTx(Uint256(hash)), 1));
    let r = e.execute(tx).unwrap();
    assert!(r.is_success());
    assert!(account(&e, 2).signers.is_empty());
    assert_eq!(r.meta_v4().unwrap().tx_changes_before.0.len(), 4);

    e.set_mode(CloseMode::Manual);
    e.submit(signed(&e, 4, Op::AccountMerge(id(2).into())))
        .unwrap();
    e.submit(bump(&e, &signed(&e, 1, xlm(3, 1)), 4, 500))
        .unwrap();
    let outcomes = e.close_ledger().unwrap();
    assert_eq!(outcomes.len(), 2);
    assert!(outcomes[0].is_success());
    assert!(!outcomes[1].is_success());
}
