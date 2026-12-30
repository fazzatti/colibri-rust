use super::*;
use ClaimPredicate as P;

fn valid(p: &mut P, now: i64, depth: u32) -> bool {
    if depth > 4 {
        return false;
    }
    match p {
        P::And(v) | P::Or(v) => {
            let mut parts = v.to_vec();
            if parts.len() != 2 || !parts.iter_mut().all(|p| valid(p, now, depth + 1)) {
                return false;
            }
            *v = parts.try_into().expect("two predicates");
            true
        }
        P::Not(x) => x.as_mut().is_some_and(|q| valid(q, now, depth + 1)),
        P::BeforeRelativeTime(t) if *t >= 0 => {
            *p = P::BeforeAbsoluteTime(now.saturating_add(*t));
            true
        }
        P::BeforeAbsoluteTime(t) => *t >= 0,
        P::Unconditional => true,
        _ => false,
    }
}
fn satisfied(p: &P, now: i64) -> bool {
    match p {
        P::Unconditional => true,
        P::And(v) => v.iter().all(|p| satisfied(p, now)),
        P::Or(v) => v.iter().any(|p| satisfied(p, now)),
        P::Not(Some(inner)) => !satisfied(inner, now),
        P::BeforeAbsoluteTime(t) => now < *t,
        _ => false,
    }
}
fn clawable(b: &Book, id: &AccountId, asset: &Asset) -> bool {
    if issuer(asset) == Some(id) {
        b.owner(id).flags & 8 != 0
    } else {
        b.line(id, &line_asset(asset))
            .is_some_and(|t| t.flags & 4 != 0)
    }
}
fn claimants(
    o: &CreateClaimableBalanceOp,
    now: i64,
) -> Result<VecM<Claimant, 10>, CreateClaimableBalanceResult> {
    let mut rows = o.claimants.to_vec();
    let mut seen = std::collections::BTreeSet::new();
    ensure(
        !rows.is_empty() && o.amount > 0,
        CreateClaimableBalanceResult::Malformed,
    )?;
    for Claimant::ClaimantTypeV0(c) in &mut rows {
        ensure(
            seen.insert(c.destination.clone()) && valid(&mut c.predicate, now, 0),
            CreateClaimableBalanceResult::Malformed,
        )?;
    }
    Ok(rows.try_into().expect("original claimant count"))
}
pub(super) fn create(
    x: &mut Execution,
    id: &AccountId,
    o: &CreateClaimableBalanceOp,
) -> Code<CreateClaimableBalanceResult> {
    use CreateClaimableBalanceResult::*;
    let claimants = claimants(o, x.book.now() as i64)?;
    x.book
        .adjust(id, &o.asset, -o.amount)
        .map_err(|p| match p {
            PaymentResult::NoTrust => NoTrust,
            PaymentResult::NotAuthorized => NotAuthorized,
            _ => Underfunded,
        })?;
    let balance_id = ClaimableBalanceId::ClaimableBalanceIdTypeV0(hash(&HashIdPreimage::OpId(
        HashIdPreimageOperationId {
            source_account: x.tx.source_account.clone().account_id(),
            seq_num: x.tx.seq_num.clone(),
            op_num: x.index,
        },
    )));
    let mut row = ClaimableBalanceEntry {
        balance_id: balance_id.clone(),
        asset: o.asset.clone(),
        amount: o.amount,
        claimants,
        ..Default::default()
    };
    if clawable(&x.book, id, &o.asset) {
        row.ext = ClaimableBalanceEntryExt::V1(ClaimableBalanceEntryExtensionV1 {
            flags: 1,
            ..Default::default()
        });
    }
    x.movement(
        &o.asset,
        ScAddress::Account(id.clone()),
        ScAddress::ClaimableBalance(balance_id.clone()),
        o.amount,
        None,
    );
    let payer = x.sponsors.get(id).unwrap_or(id);
    x.book
        .pay_reserve(payer, row.claimants.len() as u32)
        .ok_or(LowReserve)?;
    let key = row.to_key().into();
    x.book.put(LedgerEntryData::ClaimableBalance(row));
    x.book.mark(&key, Some(payer.clone()));
    Ok(Success(balance_id))
}
impl Book {
    fn claimable(&self, id: &ClaimableBalanceId) -> Option<ClaimableBalanceEntry> {
        match self
            .entries
            .get(
                &LedgerKeyClaimableBalance {
                    balance_id: id.clone(),
                }
                .into(),
            )
            .map(|e| &e.data)
        {
            Some(LedgerEntryData::ClaimableBalance(a)) => Some(a.clone()),
            _ => None,
        }
    }
}
pub(super) fn claim(
    x: &mut Execution,
    id: &AccountId,
    balance: &ClaimableBalanceId,
) -> Code<ClaimClaimableBalanceResult> {
    use ClaimClaimableBalanceResult::*;
    let c = x.book.claimable(balance).ok_or(DoesNotExist)?;
    ensure(!x.book.frozen_balance(id, &c.asset), TrustlineFrozen)?;
    ensure(
        c.claimants.iter().any(|Claimant::ClaimantTypeV0(v)| {
            &v.destination == id && satisfied(&v.predicate, x.book.now() as i64)
        }),
        CannotClaim,
    )?;
    x.transfer(
        &c.asset,
        ScAddress::ClaimableBalance(balance.clone()),
        &id.clone().into(),
        c.amount,
    );
    x.book.adjust(id, &c.asset, c.amount).map_err(|e| match e {
        PaymentResult::NoTrust => NoTrust,
        PaymentResult::NotAuthorized => NotAuthorized,
        _ => LineFull,
    })?;
    x.book
        .drop_entry(id, &c.to_key().into(), 0, c.claimants.len() as u32);
    Ok(Success)
}
pub(super) fn claw(
    x: &mut Execution,
    id: &AccountId,
    balance: &ClaimableBalanceId,
) -> Code<ClawbackClaimableBalanceResult> {
    use ClawbackClaimableBalanceResult::*;
    let c = x.book.claimable(balance).ok_or(DoesNotExist)?;
    ensure(issuer(&c.asset) == Some(id), NotIssuer)?;
    ensure(
        matches!(c.ext,ClaimableBalanceEntryExt::V1(ref v) if v.flags&1!=0),
        NotClawbackEnabled,
    )?;
    x.claw_event(
        &c.asset,
        ScAddress::ClaimableBalance(balance.clone()),
        c.amount,
    );
    x.book
        .drop_entry(id, &c.to_key().into(), 0, c.claimants.len() as u32);
    Ok(Success)
}
