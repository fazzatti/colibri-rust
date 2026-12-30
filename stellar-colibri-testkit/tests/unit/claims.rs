use super::*;
use ClaimClaimableBalanceResult as Claim;
use ClaimPredicate as P;
use CreateClaimableBalanceResult as New;

fn claimant(n: u8, predicate: P) -> Claimant {
    Claimant::ClaimantTypeV0(ClaimantV0 {
        destination: id(n),
        predicate,
    })
}
fn create_balance(asset: Asset, amount: i64, people: Vec<Claimant>) -> Op {
    Op::CreateClaimableBalance(CreateClaimableBalanceOp {
        asset,
        amount,
        claimants: people.try_into().unwrap(),
    })
}
fn gift(asset: Asset) -> Op {
    create_balance(asset, 10, vec![claimant(3, P::Unconditional)])
}
fn balance(r: &Receipt) -> ClaimableBalanceId {
    let R::CreateClaimableBalance(New::Success(id)) = first(r) else {
        panic!()
    };
    id
}
fn claim(b: &ClaimableBalanceId) -> Op {
    Op::ClaimClaimableBalance(ClaimClaimableBalanceOp {
        balance_id: b.clone(),
    })
}
fn claw(b: &ClaimableBalanceId) -> Op {
    Op::ClawbackClaimableBalance(ClawbackClaimableBalanceOp {
        balance_id: b.clone(),
    })
}
fn k(b: &ClaimableBalanceId) -> LedgerKey {
    LedgerKeyClaimableBalance {
        balance_id: b.clone(),
    }
    .into()
}
fn not(p: P) -> P {
    P::Not(Some(Box::new(p)))
}

#[test]
fn predicate_normalization_clock_and_transferable_sponsorship() {
    let e = env();
    let time = P::BeforeRelativeTime(60);
    let and = P::And(
        vec![P::Unconditional, not(time.clone())]
            .try_into()
            .unwrap(),
    );
    let or = P::Or(vec![P::BeforeAbsoluteTime(4), time].try_into().unwrap());
    let r = ok(
        &e,
        1,
        create_balance(
            Asset::Native,
            10_000,
            vec![claimant(2, and), claimant(3, or)],
        ),
    );
    let b = balance(&r);
    let LedgerEntryData::ClaimableBalance(row) = e.entry(&k(&b)).unwrap().data else {
        panic!()
    };
    assert_eq!(row.amount, 10_000);
    let other = e.fork();
    ok(&other, 3, claim(&b));
    assert_eq!(tx::v2(&account(&e, 1)).num_sponsoring, 2);
    assert_eq!(
        failed(&e, 1, revoke(k(&b))),
        R::RevokeSponsorship(RevokeSponsorshipResult::OnlyTransferable)
    );
    let r = multi(
        &e,
        &[4, 1],
        vec![
            op(begin(1)),
            from(1, revoke(k(&b))),
            from(1, Op::EndSponsoringFutureReserves),
        ],
    );
    assert!(r.is_success());
    assert_eq!(tx::v2(&account(&e, 4)).num_sponsoring, 2);
    assert_eq!(
        failed(&e, 2, claim(&b)),
        R::ClaimClaimableBalance(Claim::CannotClaim)
    );
    e.advance_time(60).unwrap();
    assert_eq!(
        failed(&e, 3, claim(&b)),
        R::ClaimClaimableBalance(Claim::CannotClaim)
    );
    let before = e.balance(&id(2)).unwrap();
    ok(&e, 2, claim(&b));
    assert_eq!(e.balance(&id(2)).unwrap(), before + 9900);
    assert_eq!(tx::v2(&account(&e, 4)).num_sponsoring, 0);
    assert!(e.entry(&k(&b)).is_none());
    assert_eq!(
        failed(&e, 2, claim(&b)),
        R::ClaimClaimableBalance(Claim::DoesNotExist)
    );
}

#[test]
fn malformed_predicates_limits_and_insufficient_funds() {
    let e = env();
    let mut deep = P::Unconditional;
    for _ in 0..5 {
        deep = not(deep)
    }
    for invalid in [
        deep,
        P::Not(None),
        P::BeforeRelativeTime(-1),
        P::BeforeAbsoluteTime(-1),
        P::Or(Default::default()),
        P::And(vec![P::Unconditional, P::Not(None)].try_into().unwrap()),
    ] {
        assert_eq!(
            failed(
                &e,
                1,
                create_balance(Asset::Native, 1, vec![claimant(2, invalid)])
            ),
            R::CreateClaimableBalance(New::Malformed)
        );
    }
    let a = claimant(2, P::Unconditional);
    for invalid in [
        create_balance(Asset::Native, 0, vec![a.clone()]),
        create_balance(Asset::Native, 1, vec![]),
        create_balance(Asset::Native, 1, vec![a.clone(), a]),
    ] {
        assert_eq!(
            failed(&e, 1, invalid),
            R::CreateClaimableBalance(New::Malformed)
        );
    }
    assert_eq!(
        failed(&e, 2, gift(usd())),
        R::CreateClaimableBalance(New::NoTrust)
    );
    ok(&e, 1, set_flags(1));
    ok(&e, 2, change(usd(), 200));
    assert_eq!(
        failed(&e, 2, gift(usd())),
        R::CreateClaimableBalance(New::NotAuthorized)
    );
    ok(&e, 1, allow(2, usd(), 1));
    assert_eq!(
        failed(&e, 2, gift(usd())),
        R::CreateClaimableBalance(New::Underfunded)
    );
}

#[test]
fn claim_credit_and_clawback_follow_authorization() {
    let e = env();
    ok(&e, 1, set_flags(3));
    let b = balance(&ok(&e, 1, gift(usd())));
    assert_eq!(
        failed(&e, 1, claw(&b)),
        R::ClawbackClaimableBalance(ClawbackClaimableBalanceResult::NotClawbackEnabled)
    );
    assert_eq!(
        failed(&e, 3, claim(&b)),
        R::ClaimClaimableBalance(Claim::NoTrust)
    );
    ok(&e, 3, change(usd(), 5));
    assert_eq!(
        failed(&e, 3, claim(&b)),
        R::ClaimClaimableBalance(Claim::NotAuthorized)
    );
    ok(&e, 1, allow(3, usd(), 1));
    assert_eq!(
        failed(&e, 3, claim(&b)),
        R::ClaimClaimableBalance(Claim::LineFull)
    );
    ok(&e, 3, change(usd(), 20));
    ok(&e, 3, claim(&b));
    assert_eq!(credit(&e, 3, usd()), 10);
    ok(&e, 1, set_flags(8));
    let b = balance(&ok(&e, 1, gift(usd())));
    assert_eq!(
        failed(&e, 2, claw(&b)),
        R::ClawbackClaimableBalance(ClawbackClaimableBalanceResult::NotIssuer)
    );
    ok(&e, 1, claw(&b));
    assert!(e.entry(&k(&b)).is_none());
    ok(&e, 2, change(usd(), 100));
    ok(&e, 1, allow(2, usd(), 1));
    ok(&e, 1, pay(2, usd(), 10));
    let b = balance(&ok(&e, 2, gift(usd())));
    ok(&e, 1, claw(&b));
    assert_eq!(credit(&e, 2, usd()), 0);
}

#[test]
fn missing_reserves_and_inconsistent_imported_claims() {
    let e = env();
    e.create_account(&id(5), 10_002_000).unwrap();
    assert_eq!(
        failed(&e, 5, gift(Asset::Native)),
        R::CreateClaimableBalance(New::LowReserve)
    );
    let b = ClaimableBalanceId::default();
    assert_eq!(
        failed(&e, 1, claw(&b)),
        R::ClawbackClaimableBalance(ClawbackClaimableBalanceResult::DoesNotExist)
    );
    e.put_entry(
        fixture(LedgerEntryData::ClaimableBalance(ClaimableBalanceEntry {
            balance_id: b.clone(),
            asset: usd(),
            amount: 1,
            claimants: vec![claimant(3, P::Not(None))].try_into().unwrap(),
            ext: ClaimableBalanceEntryExt::V1(ClaimableBalanceEntryExtensionV1::default()),
        })),
        None,
    )
    .unwrap();
    assert_eq!(
        failed(&e, 3, claim(&b)),
        R::ClaimClaimableBalance(Claim::CannotClaim)
    );
    assert_eq!(
        failed(&e, 1, claw(&b)),
        R::ClawbackClaimableBalance(ClawbackClaimableBalanceResult::NotClawbackEnabled)
    );
}

#[test]
fn frozen_claimant_trustline_uses_operation_failure() {
    let e = env();
    issue(&e, 2, usd(), 100);
    issue(&e, 3, usd(), 1);
    let key = balance(&ok(&e, 2, gift(usd())));
    e.configure(frozen::entries(&[key_line(3, line(usd()))]))
        .unwrap();
    assert_eq!(
        failed(&e, 3, claim(&key)),
        R::ClaimClaimableBalance(Claim::TrustlineFrozen)
    );
    assert!(e.entry(&k(&key)).is_some());
}
