use super::*;

fn claw(n: u8, amount: i64) -> Op {
    Op::Clawback(ClawbackOp {
        from: id(n).into(),
        asset: usd(),
        amount,
    })
}
fn kind(r: &Receipt) -> String {
    let ContractEventBody::V0(b) = &r.meta_v4().unwrap().operations[0].events[0].body;
    let ScVal::Symbol(s) = &b.topics[0] else {
        panic!()
    };
    s.to_string()
}
#[test]
fn credit_mint_transfer_burn_limits_and_deletion() {
    use ChangeTrustResult as C;
    use PaymentResult as P;
    let e = env();
    assert_eq!(
        failed(&e, 2, change(Asset::Native, 10)),
        R::ChangeTrust(C::Malformed)
    );
    assert_eq!(
        failed(&e, 1, change(usd(), 10)),
        R::ChangeTrust(C::SelfNotAllowed)
    );
    assert_eq!(
        failed(&e, 2, change(usd(), 0)),
        R::ChangeTrust(C::InvalidLimit)
    );
    let missing = Asset::CreditAlphanum4(AlphaNum4 {
        asset_code: AssetCode4(*b"NONE"),
        issuer: id(77),
    });
    assert_eq!(
        failed(&e, 2, change(missing, 10)),
        R::ChangeTrust(C::NoIssuer)
    );
    assert_eq!(failed(&e, 1, pay(2, usd(), 1)), R::Payment(P::NoTrust));
    assert_eq!(failed(&e, 2, pay(1, usd(), 1)), R::Payment(P::SrcNoTrust));
    ok(&e, 2, change(usd(), 20));
    ok(&e, 2, change(usd(), 30));
    ok(&e, 3, change(usd(), 10));
    assert_eq!(kind(&ok(&e, 1, pay(2, usd(), 30))), "mint");
    assert_eq!(failed(&e, 1, pay(2, usd(), 1)), R::Payment(P::LineFull));
    assert_eq!(
        failed(&e, 2, change(usd(), 29)),
        R::ChangeTrust(C::InvalidLimit)
    );
    assert_eq!(kind(&ok(&e, 2, pay(3, usd(), 10))), "transfer");
    assert_eq!(credit(&e, 2, usd()), 20);
    assert_eq!(failed(&e, 2, pay(3, usd(), 21)), R::Payment(P::Underfunded));
    assert_eq!(
        failed(&e, 2, claw(3, 1)),
        R::Clawback(ClawbackResult::Malformed)
    );
    assert_eq!(
        failed(&e, 1, claw(3, 1)),
        R::Clawback(ClawbackResult::NotClawbackEnabled)
    );
    assert_eq!(kind(&ok(&e, 2, pay(1, usd(), 20))), "burn");
    ok(&e, 2, change(usd(), 0));
    assert!(e.entry(&key_line(2, line(usd()))).is_none());
    assert_eq!(kind(&ok(&e, 1, pay(1, usd(), 3))), "transfer");
    assert_eq!(kind(&ok(&e, 1, xlm(1, 1))), "transfer");
    assert_eq!(failed(&e, 1, xlm(2, 0)), R::Payment(P::Malformed));
    assert_eq!(failed(&e, 1, xlm(2, i64::MAX)), R::Payment(P::Underfunded));
}

#[test]
fn authorization_flags_for_both_asset_codes_and_clawback() {
    use AllowTrustResult as A;
    use SetTrustLineFlagsResult as F;
    let e = env();
    assert_eq!(
        failed(&e, 1, allow(2, usd(), 1)),
        R::AllowTrust(A::TrustNotRequired)
    );
    ok(&e, 1, set_flags(1));
    ok(&e, 2, change(usd(), 300));
    assert_eq!(
        failed(&e, 1, pay(2, usd(), 1)),
        R::Payment(PaymentResult::NotAuthorized)
    );
    assert_eq!(
        failed(&e, 2, pay(1, usd(), 1)),
        R::Payment(PaymentResult::SrcNotAuthorized)
    );
    assert_eq!(kind(&ok(&e, 1, allow(2, usd(), 1))), "set_authorized");
    assert_eq!(
        failed(&e, 1, allow(2, usd(), 0)),
        R::AllowTrust(A::CantRevoke)
    );
    assert_eq!(
        failed(&e, 1, flags(2, 1, 0)),
        R::SetTrustLineFlags(F::CantRevoke)
    );
    ok(&e, 1, set_flags(10));
    ok(&e, 1, allow(2, usd(), 0));
    ok(&e, 1, allow(2, usd(), 2));
    assert_eq!(
        failed(&e, 1, flags(2, 0, 1)),
        R::SetTrustLineFlags(F::InvalidState)
    );
    for body in [flags(2, 1, 1), flags(2, 8, 0), flags(2, 0, 4)] {
        assert_eq!(failed(&e, 1, body), R::SetTrustLineFlags(F::Malformed));
    }
    assert_eq!(
        failed(&e, 2, flags(2, 0, 1)),
        R::SetTrustLineFlags(F::Malformed)
    );
    ok(&e, 1, flags(2, 2, 1));
    ok(&e, 3, change(usd(), 100));
    assert_eq!(trustline(&e, 3, line(usd())).flags, 4);
    ok(&e, 1, flags(3, 0, 1));
    ok(&e, 1, pay(3, usd(), 100));
    assert_eq!(
        failed(&e, 1, claw(1, 1)),
        R::Clawback(ClawbackResult::Malformed)
    );
    assert_eq!(
        failed(&e, 1, claw(3, 0)),
        R::Clawback(ClawbackResult::Malformed)
    );
    assert_eq!(
        failed(&e, 1, claw(3, 101)),
        R::Clawback(ClawbackResult::Underfunded)
    );
    assert_eq!(kind(&ok(&e, 1, claw(3, 30))), "clawback");
    assert_eq!(credit(&e, 3, usd()), 70);
    ok(&e, 3, change(eur(), 20));
    ok(&e, 1, allow(3, eur(), 1));
    ok(&e, 1, pay(3, eur(), 20));
    assert_eq!(credit(&e, 3, eur()), 20);
    ok(&e, 3, revoke(key_line(3, line(eur()))));
}
