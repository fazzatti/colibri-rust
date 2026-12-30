use super::*;

#[test]
fn create_data_update_delete_merge_and_bump() {
    let e = env();
    let r = ok(&e, 1, create(5, 100_000_000));
    assert_eq!(seq(&e, 5), i64::from(r.ledger) << 32);
    let events = &r.meta_v4().unwrap().events;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].stage, TransactionEventStage::BeforeAllTxs);
    let ContractEventBody::V0(f) = &events[0].event.body;
    assert_eq!(f.data, ScVal::I128(Int128Parts { hi: 0, lo: 100 }));
    assert_eq!(r.meta_v4().unwrap().operations[0].events.len(), 1);
    assert_eq!(
        failed(&e, 1, create(5, 100)),
        R::CreateAccount(CreateAccountResult::AlreadyExist)
    );
    assert_eq!(
        failed(&e, 1, create(6, 100)),
        R::CreateAccount(CreateAccountResult::LowReserve)
    );
    assert_eq!(
        failed(&e, 1, create(1, 10_000_000)),
        R::CreateAccount(CreateAccountResult::Malformed)
    );
    assert_eq!(
        failed(&e, 1, create(6, -1)),
        R::CreateAccount(CreateAccountResult::Malformed)
    );
    assert_eq!(
        failed(&e, 1, create(6, i64::MAX)),
        R::CreateAccount(CreateAccountResult::Underfunded)
    );
    assert!(e.balance(&id(6)).is_none());
    let r = multi(&e, &[5], vec![op(data(Some(1))), op(data(Some(2)))]);
    let m = r.meta_v4().unwrap();
    assert_eq!(m.operations.len(), 2);
    assert!(
        m.operations[0]
            .changes
            .0
            .iter()
            .any(|c| matches!(c,LedgerEntryChange::Created(v) if v.to_key()==data_key(5)))
    );
    assert!(
        m.operations[1]
            .changes
            .0
            .iter()
            .any(|c| matches!(c,LedgerEntryChange::Updated(v) if v.to_key()==data_key(5)))
    );
    assert_eq!(account(&e, 5).num_sub_entries, 1);
    let merge = Op::AccountMerge(id(2).into());
    assert_eq!(
        failed(&e, 5, merge.clone()),
        R::AccountMerge(AccountMergeResult::HasSubEntries)
    );
    let deleted = ok(&e, 5, data(None));
    assert!(
        deleted.meta_v4().unwrap().operations[0]
            .changes
            .0
            .iter()
            .any(|c| matches!(c,LedgerEntryChange::Removed(v) if v==&data_key(5)))
    );
    assert_eq!(
        failed(&e, 5, data(None)),
        R::ManageData(ManageDataResult::NameNotFound)
    );
    for name in ["", "a\n"] {
        let body = Op::ManageData(ManageDataOp {
            data_name: String64(name.try_into().unwrap()),
            ..Default::default()
        });
        assert_eq!(
            failed(&e, 5, body),
            R::ManageData(ManageDataResult::InvalidName)
        );
    }
    let before = e.balance(&id(5)).unwrap();
    assert_eq!(
        first(&ok(&e, 5, merge)),
        R::AccountMerge(AccountMergeResult::Success(before - 100))
    );
    assert_eq!(e.balance(&id(5)), None);
    assert_eq!(
        e.balance(&id(2)).unwrap(),
        e.config().funding + before - 100
    );
    let bump = |n| {
        Op::BumpSequence(BumpSequenceOp {
            bump_to: SequenceNumber(n),
        })
    };
    ok(&e, 1, bump(0));
    assert_eq!(
        failed(&e, 1, bump(-1)),
        R::BumpSequence(BumpSequenceResult::BadSeq)
    );
    let target = seq(&e, 1) + 100;
    ok(&e, 1, bump(target));
    assert_eq!(seq(&e, 1), target);
    let r = run(&e, 1, Op::Inflation);
    assert!(matches!(r.result.result,Tr::TxFailed(ref v) if v[0]==OperationResult::OpNotSupported));
    assert_eq!(
        *classic::apply(
            &mut execution(&e),
            &id(1),
            &Op::RestoreFootprint(Default::default())
        )
        .unwrap_err(),
        OperationResult::OpNotSupported
    );
}

#[test]
fn options_flags_and_authorization_thresholds() {
    let e = env();
    for (options, reason) in [
        (
            SetOptionsOp {
                set_flags: Some(16),
                ..Default::default()
            },
            SetOptionsResult::UnknownFlag,
        ),
        (
            SetOptionsOp {
                set_flags: Some(1),
                clear_flags: Some(1),
                ..Default::default()
            },
            SetOptionsResult::BadFlags,
        ),
        (
            SetOptionsOp {
                set_flags: Some(8),
                ..Default::default()
            },
            SetOptionsResult::AuthRevocableRequired,
        ),
        (
            SetOptionsOp {
                med_threshold: Some(256),
                ..Default::default()
            },
            SetOptionsResult::ThresholdOutOfRange,
        ),
        (
            SetOptionsOp {
                home_domain: Some(String32("\t".try_into().unwrap())),
                ..Default::default()
            },
            SetOptionsResult::InvalidHomeDomain,
        ),
        (
            SetOptionsOp {
                inflation_dest: Some(id(55)),
                ..Default::default()
            },
            SetOptionsResult::InvalidInflation,
        ),
    ] {
        assert_eq!(
            failed(&e, 1, Op::SetOptions(options)),
            R::SetOptions(reason)
        )
    }
    let other = SignerKey::Ed25519(pk(2));
    for invalid in [
        signer(SignerKey::Ed25519(pk(1)), 1),
        signer(other.clone(), 256),
    ] {
        assert_eq!(
            failed(&e, 1, invalid),
            R::SetOptions(SetOptionsResult::BadSigner)
        );
    }
    ok(&e, 1, signer(other.clone(), 0));
    ok(&e, 1, signer(other.clone(), 5));
    ok(&e, 1, signer(other.clone(), 1));
    let domain = String32("colibri.example".try_into().unwrap());
    ok(
        &e,
        1,
        Op::SetOptions(SetOptionsOp {
            home_domain: Some(domain.clone()),
            inflation_dest: Some(id(2)),
            master_weight: Some(1),
            med_threshold: Some(2),
            low_threshold: Some(1),
            high_threshold: Some(1),
            ..Default::default()
        }),
    );
    let a = account(&e, 1);
    assert_eq!(a.signers[0].weight, 1);
    assert_eq!(a.home_domain, domain);
    assert_eq!(a.inflation_dest, Some(id(2)));
    assert_eq!(a.thresholds.0, [1, 1, 2, 1]);
    let t = signed(&e, 1, xlm(3, 12));
    rejected(&e, t.clone(), Tr::TxBadAuth);
    assert!(e.execute(sign(&e, t, &[2])).unwrap().is_success());
    ok(&e, 1, signer(other, 0));
    assert!(account(&e, 1).signers.is_empty());
    ok(&e, 2, set_flags(4));
    assert_eq!(
        failed(&e, 2, set_flags(1)),
        R::SetOptions(SetOptionsResult::CantChange)
    );
    ok(&e, 2, Op::SetOptions(SetOptionsOp::default()));
    assert_eq!(
        failed(&e, 2, Op::AccountMerge(id(3).into())),
        R::AccountMerge(AccountMergeResult::ImmutableSet)
    );
}

#[test]
fn sponsored_account_and_data_reserve_transfers() {
    let e = env();
    let end = Op::EndSponsoringFutureReserves;
    let r = multi(
        &e,
        &[1, 5],
        vec![
            op(begin(5)),
            op(create(5, 0)),
            from(5, data(Some(5))),
            from(5, end.clone()),
        ],
    );
    assert!(r.is_success(), "{:?}", r.result);
    assert_eq!(tx::v2(&account(&e, 1)).num_sponsoring, 3);
    assert_eq!(tx::v2(&account(&e, 5)).num_sponsored, 3);
    assert_eq!(
        failed(&e, 1, revoke(data_key(5))),
        R::RevokeSponsorship(RevokeSponsorshipResult::LowReserve)
    );
    assert_eq!(
        failed(&e, 3, revoke(data_key(5))),
        R::RevokeSponsorship(RevokeSponsorshipResult::NotSponsor)
    );
    let r = multi(
        &e,
        &[3, 1],
        vec![
            op(begin(1)),
            from(1, revoke(data_key(5))),
            from(1, end.clone()),
        ],
    );
    assert!(r.is_success());
    assert_eq!(tx::v2(&account(&e, 1)).num_sponsoring, 2);
    assert_eq!(tx::v2(&account(&e, 3)).num_sponsoring, 1);
    ok(&e, 2, xlm(5, 50_000_000));
    ok(&e, 3, revoke(data_key(5)));
    ok(&e, 1, revoke(ledger::account_key(&id(5))));
    assert_eq!(tx::v2(&account(&e, 5)).num_sponsored, 0);
    assert_eq!(tx::v2(&account(&e, 1)).num_sponsoring, 0);
    assert_eq!(
        failed(&e, 1, begin(1)),
        R::BeginSponsoringFutureReserves(BeginSponsoringFutureReservesResult::Malformed)
    );
    assert_eq!(run(&e, 1, begin(2)).result.result, Tr::TxBadSponsorship);
    for ops in [
        vec![op(begin(2)), from(2, begin(3))],
        vec![op(begin(2)), from(3, begin(1))],
        vec![op(begin(2)), op(begin(2))],
    ] {
        let source = match &ops[1].source_account {
            Some(a) if a.clone().account_id() == id(2) => vec![1, 2],
            Some(_) => vec![1, 3],
            _ => vec![1],
        };
        assert!(!multi(&e, &source, ops).is_success());
    }
    assert!(!run(&e, 1, end).is_success());
    let k = LedgerKeyConfigSetting {
        config_setting_id: ConfigSettingId::ContractComputeV0,
    };
    assert_eq!(
        failed(&e, 1, revoke(k.into())),
        R::RevokeSponsorship(RevokeSponsorshipResult::Malformed)
    );
    assert_eq!(
        failed(&e, 1, revoke(data_key(3))),
        R::RevokeSponsorship(RevokeSponsorshipResult::DoesNotExist)
    );
}

#[test]
fn sponsored_signer_removal_recovers_all_reserves() {
    let e = env();
    let k = SignerKey::Ed25519(pk(3));
    let change = |weight| signer(k.clone(), weight);
    let revoke = Op::RevokeSponsorship(RevokeSponsorshipOp::Signer(RevokeSponsorshipOpSigner {
        account_id: id(2),
        signer_key: k.clone(),
    }));
    let mut ops = vec![
        op(begin(2)),
        from(2, change(1)),
        from(2, data(Some(4))),
        from(2, Op::EndSponsoringFutureReserves),
    ];
    assert!(multi(&e, &[1, 2], ops.clone()).is_success());
    assert_eq!(tx::v2(&account(&e, 1)).num_sponsoring, 2);
    ok(&e, 1, revoke.clone());
    ok(&e, 2, data(None));
    ok(&e, 2, change(0));
    assert_eq!(tx::v2(&account(&e, 1)).num_sponsoring, 0);
    assert_eq!(
        failed(&e, 1, revoke),
        R::RevokeSponsorship(RevokeSponsorshipResult::DoesNotExist)
    );
    ops.remove(2);
    assert!(multi(&e, &[1, 2], ops.clone()).is_success());
    ok(&e, 2, change(0));
    assert_eq!(tx::v2(&account(&e, 2)).num_sponsored, 0);
    assert!(multi(&e, &[1, 2], ops).is_success());
    ok(&e, 2, Op::AccountMerge(id(4).into()));
    assert_eq!(tx::v2(&account(&e, 1)).num_sponsoring, 0);
}

#[test]
fn movement_data_distinguishes_muxed_accounts_and_memos() {
    let e = env();
    for memo in [
        Memo::Id(77),
        Memo::Text("invoice".try_into().unwrap()),
        Memo::Hash(Hash([2; 32])),
        Memo::Return(Hash([3; 32])),
    ] {
        let t = Transaction {
            memo,
            ..build(&e, 1, vec![op(xlm(2, 1))])
        };
        let r = e.execute(sign(&e, unsigned(t), &[1])).unwrap();
        let ContractEventBody::V0(b) = &r.meta_v4().unwrap().operations[0].events[0].body;
        assert!(matches!(&b.data,ScVal::Map(Some(m)) if m.len()==2));
    }
    let dest = MuxedAccount::MuxedEd25519(MuxedAccountMed25519 {
        id: 55,
        ed25519: pk(2),
    });
    let r = ok(
        &e,
        1,
        Op::Payment(PaymentOp {
            destination: dest,
            amount: 1,
            asset: Asset::Native,
        }),
    );
    let ContractEventBody::V0(b) = &r.meta_v4().unwrap().operations[0].events[0].body;
    let ScVal::Map(Some(m)) = &b.data else {
        panic!()
    };
    assert_eq!(m[1].val, ScVal::U64(55));
    let mut legacy = execution(&e);
    legacy.trades(
        &id(1),
        &[ClaimAtom::V0(ClaimOfferAtomV0 {
            seller_ed25519: pk(2),
            amount_sold: 5,
            amount_bought: 7,
            ..Default::default()
        })],
    );
    assert_eq!(legacy.events.len(), 2);
}
