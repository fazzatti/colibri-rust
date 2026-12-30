use super::*;

#[test]
fn account_merge_limits_and_revocation_errors() {
    let e = env();
    let merge = |n| Op::AccountMerge(id(n).into());
    assert_eq!(
        failed(&e, 1, merge(1)),
        R::AccountMerge(AccountMergeResult::Malformed)
    );
    assert_eq!(
        failed(&e, 1, merge(5)),
        R::AccountMerge(AccountMergeResult::NoAccount)
    );
    e.create_account(&id(5), i64::MAX).unwrap();
    assert_eq!(
        failed(&e, 1, merge(5)),
        R::AccountMerge(AccountMergeResult::DestFull)
    );
    replace_ext(
        &e,
        1,
        AccountEntryExtensionV2 {
            num_sponsoring: 1,
            ..Default::default()
        },
    );
    assert_eq!(
        failed(&e, 1, merge(2)),
        R::AccountMerge(AccountMergeResult::IsSponsor)
    );
    let mut a = account(&e, 3);
    a.seq_num = SequenceNumber(i64::MAX - 1);
    install(&e, a);
    assert_eq!(
        failed(&e, 3, merge(2)),
        R::AccountMerge(AccountMergeResult::SeqnumTooFar)
    );
    let revoke = |n| {
        Op::RevokeSponsorship(RevokeSponsorshipOp::Signer(RevokeSponsorshipOpSigner {
            account_id: id(n),
            signer_key: SignerKey::Ed25519(pk(1)),
        }))
    };
    assert_eq!(
        failed(&e, 1, revoke(77)),
        R::RevokeSponsorship(RevokeSponsorshipResult::DoesNotExist)
    );
    ok(&e, 2, signer(SignerKey::Ed25519(pk(1)), 1));
    assert_eq!(
        failed(&e, 1, revoke(2)),
        R::RevokeSponsorship(RevokeSponsorshipResult::NotSponsor)
    );
    ok(&e, 1, set_flags(1));
    assert_eq!(
        failed(&e, 1, allow(1, usd(), 1)),
        R::AllowTrust(AllowTrustResult::SelfNotAllowed)
    );
    assert_eq!(
        failed(&e, 1, allow(4, usd(), 4)),
        R::AllowTrust(AllowTrustResult::Malformed)
    );
    assert_eq!(
        failed(&e, 1, allow(4, usd(), 1)),
        R::AllowTrust(AllowTrustResult::NoTrustLine)
    );
    assert_eq!(
        failed(&e, 1, flags(4, 0, 1)),
        R::SetTrustLineFlags(SetTrustLineFlagsResult::NoTrustLine)
    );
    assert_eq!(
        failed(
            &e,
            1,
            Op::Clawback(ClawbackOp {
                asset: usd(),
                from: id(4).into(),
                amount: 1
            })
        ),
        R::Clawback(ClawbackResult::NoTrust)
    );
    assert_eq!(
        failed(&e, 4, change(usd(), -1)),
        R::ChangeTrust(ChangeTrustResult::Malformed)
    );
}

#[test]
fn reserve_and_subentry_bounds_roll_back() {
    let e = env();
    e.create_account(&id(6), 10_020_000).unwrap();
    assert_eq!(
        failed(&e, 6, data(Some(1))),
        R::ManageData(ManageDataResult::LowReserve)
    );
    assert_eq!(
        failed(&e, 6, change(usd(), 20)),
        R::ChangeTrust(ChangeTrustResult::LowReserve)
    );
    assert_eq!(
        failed(&e, 6, signer(SignerKey::Ed25519(pk(1)), 1)),
        R::SetOptions(SetOptionsResult::LowReserve)
    );
    let mut full = account(&e, 2);
    full.signers = (10..30)
        .map(|n| Signer {
            key: SignerKey::Ed25519(pk(n)),
            weight: 1,
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    full.num_sub_entries = 20;
    install(&e, full);
    assert_eq!(
        failed(&e, 2, signer(SignerKey::Ed25519(pk(30)), 1)),
        R::SetOptions(SetOptionsResult::TooManySigners)
    );
    for n in [1000, u32::MAX] {
        let mut a = account(&e, 3);
        a.num_sub_entries = n;
        install(&e, a);
        assert!(!multi(&e, &[1, 3], vec![from(3, data(Some(1)))]).is_success());
    }
    let ops = vec![
        op(begin(4)),
        from(4, data(Some(2))),
        from(4, Op::EndSponsoringFutureReserves),
    ];
    assert!(!multi(&e, &[6, 4], ops.clone()).is_success());
    assert_eq!(account(&e, 4).num_sub_entries, 0);
    ok(&e, 4, data(Some(2)));
    let r = multi(
        &e,
        &[6, 4],
        vec![
            op(begin(4)),
            from(4, revoke(data_key(4))),
            from(4, Op::EndSponsoringFutureReserves),
        ],
    );
    assert!(!r.is_success());
    ok(&e, 4, data(None));
    replace_ext(
        &e,
        4,
        AccountEntryExtensionV2 {
            num_sponsored: u32::MAX,
            ..Default::default()
        },
    );
    assert!(!multi(&e, &[1, 4], ops).is_success());
    replace_ext(
        &e,
        1,
        AccountEntryExtensionV2 {
            num_sponsoring: u32::MAX,
            ..Default::default()
        },
    );
    let r = multi(
        &e,
        &[2, 1, 4],
        vec![
            from(1, begin(4)),
            from(4, data(Some(2))),
            from(4, Op::EndSponsoringFutureReserves),
        ],
    );
    assert!(!r.is_success());
    let e = env();
    let r = multi(
        &e,
        &[1, 3],
        vec![
            op(begin(3)),
            op(Op::AccountMerge(id(2).into())),
            from(3, data(Some(3))),
            from(3, Op::EndSponsoringFutureReserves),
        ],
    );
    assert!(!r.is_success());
    assert!(e.balance(&id(1)).is_some());
}

#[test]
fn settings_and_fixture_validation_fail_without_partial_writes() {
    let e = env();
    let costs = ContractCostParams(
        vec![ContractCostParamEntry {
            const_term: -1,
            ..Default::default()
        }]
        .try_into()
        .unwrap(),
    );
    assert!(
        e.configure(ConfigSettingEntry::ContractCostParamsCpuInstructions(costs))
            .is_err()
    );
    for data in [
        LedgerEntryData::Account(AccountEntry {
            balance: -1,
            ..Default::default()
        }),
        LedgerEntryData::Trustline(TrustLineEntry {
            balance: 11,
            limit: 10,
            ..Default::default()
        }),
        LedgerEntryData::Offer(OfferEntry {
            price: Price { n: 1, d: 1 },
            amount: 0,
            ..Default::default()
        }),
        LedgerEntryData::Offer(OfferEntry::default()),
    ] {
        assert!(e.put_entry(fixture(data), None).is_err())
    }
    let invalid = fixture(LedgerEntryData::ContractCode(ContractCodeEntry::default()));
    assert!(e.put_entry(invalid, Some(1)).is_err());
    let mut books = execution(&e);
    let missing = Op::RestoreFootprint(Default::default());
    assert_eq!(
        *soroban::execute(&mut books, &id(1), &missing).unwrap_err(),
        OperationResult::OpNotSupported
    );
}
