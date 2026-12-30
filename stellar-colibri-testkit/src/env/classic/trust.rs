use super::*;
use ChangeTrustResult as C;
use PaymentResult as P;

pub(super) fn issuer(asset: &Asset) -> Option<&AccountId> {
    match asset {
        Asset::Native => None,
        Asset::CreditAlphanum4(v) => Some(&v.issuer),
        Asset::CreditAlphanum12(v) => Some(&v.issuer),
    }
}
pub(super) fn line_asset(asset: &Asset) -> TrustLineAsset {
    match asset {
        Asset::Native => TrustLineAsset::Native,
        Asset::CreditAlphanum4(v) => TrustLineAsset::CreditAlphanum4(v.clone()),
        Asset::CreditAlphanum12(v) => TrustLineAsset::CreditAlphanum12(v.clone()),
    }
}
pub(super) fn trust_key(id: &AccountId, asset: &TrustLineAsset) -> LedgerKey {
    LedgerKeyTrustLine {
        account_id: id.clone(),
        asset: asset.clone(),
    }
    .into()
}
pub(crate) fn debts(t: &TrustLineEntry) -> Liabilities {
    match &t.ext {
        TrustLineEntryExt::V0 => Default::default(),
        TrustLineEntryExt::V1(e) => e.liabilities.clone(),
    }
}
pub(super) fn used(t: &TrustLineEntry) -> i32 {
    match &t.ext {
        TrustLineEntryExt::V1(TrustLineEntryV1 {
            ext: TrustLineEntryV1Ext::V2(e),
            ..
        }) => e.liquidity_pool_use_count,
        _ => 0,
    }
}
impl Book {
    pub(super) fn line(&self, id: &AccountId, asset: &TrustLineAsset) -> Option<TrustLineEntry> {
        match self.entries.get(&trust_key(id, asset)).map(|e| &e.data) {
            Some(LedgerEntryData::Trustline(a)) => Some(a.clone()),
            _ => None,
        }
    }
    pub(super) fn save_line(&mut self, t: TrustLineEntry) {
        self.put(LedgerEntryData::Trustline(t));
    }
    pub(super) fn limits(&self, id: &AccountId, asset: &Asset) -> Result<(i64, i64), P> {
        if issuer(asset) == Some(id) {
            return Ok((i64::MAX, i64::MAX));
        }
        if asset == &Asset::Native {
            let a = self.account(id).ok_or(P::NoDestination)?;
            Ok((
                spendable(&a, self).max(0),
                i64::MAX
                    .saturating_sub(a.balance)
                    .saturating_sub(liabilities(&a).buying),
            ))
        } else {
            let t = self.line(id, &line_asset(asset)).ok_or(P::NoTrust)?;
            ensure(t.flags & 1 != 0, P::NotAuthorized)?;
            Ok((
                t.balance.saturating_sub(debts(&t).selling),
                t.limit
                    .saturating_sub(t.balance)
                    .saturating_sub(debts(&t).buying),
            ))
        }
    }
    pub(super) fn adjust(&mut self, id: &AccountId, asset: &Asset, amount: i64) -> Result<(), P> {
        if issuer(asset) == Some(id) {
            return Ok(());
        }
        let (available, space) = self.limits(id, asset)?;
        ensure(amount >= -available, P::Underfunded)?;
        ensure(amount <= space, P::LineFull)?;
        if asset == &Asset::Native {
            let mut a = self.owner(id);
            a.balance += amount;
            self.save(a)
        } else {
            let mut line = self
                .line(id, &line_asset(asset))
                .expect("validated credit line");
            line.balance += amount;
            self.save_line(line)
        }
        Ok(())
    }
}
pub(super) fn pay(x: &mut Execution, id: &AccountId, o: &PaymentOp) -> Code<P> {
    ensure(o.amount > 0, P::Malformed)?;
    let dest = o.destination.clone().account_id();
    ensure(x.book.account(&dest).is_some(), P::NoDestination)?;
    if &dest != id || o.asset != Asset::Native {
        x.book
            .adjust(id, &o.asset, -o.amount)
            .map_err(|e| match e {
                P::NoTrust => P::SrcNoTrust,
                P::NotAuthorized => P::SrcNotAuthorized,
                _ => e,
            })?;
        x.book.adjust(&dest, &o.asset, o.amount)?;
    }
    x.transfer(
        &o.asset,
        ScAddress::Account(id.clone()),
        &o.destination,
        o.amount,
    );
    Ok(P::Success)
}
fn line(o: &ChangeTrustOp) -> Result<(TrustLineAsset, Option<&AccountId>), C> {
    match &o.line {
        ChangeTrustAsset::Native => Err(C::Malformed),
        ChangeTrustAsset::CreditAlphanum4(a) => {
            Ok((TrustLineAsset::CreditAlphanum4(a.clone()), Some(&a.issuer)))
        }
        ChangeTrustAsset::CreditAlphanum12(a) => {
            Ok((TrustLineAsset::CreditAlphanum12(a.clone()), Some(&a.issuer)))
        }
        ChangeTrustAsset::PoolShare(p) => Ok((TrustLineAsset::PoolShare(PoolId(hash(p))), None)),
    }
}
fn start_flags(b: &Book, issuer: Option<&AccountId>) -> Result<u32, C> {
    let Some(id) = issuer else { return Ok(0) };
    let a = b.account(id).ok_or(C::NoIssuer)?;
    Ok(u32::from(a.flags & 1 == 0) | ((a.flags & 8) >> 1))
}
pub(super) fn change(x: &mut Execution, id: &AccountId, o: &ChangeTrustOp) -> Code<C> {
    let (asset, iss) = line(o)?;
    ensure(iss != Some(id), C::SelfNotAllowed)?;
    ensure(o.limit >= 0, C::Malformed)?;
    let k = trust_key(id, &asset);
    let n = subentries(&asset);
    if let Some(mut t) = x.book.line(id, &asset) {
        ensure(
            o.limit >= t.balance.saturating_add(debts(&t).buying),
            C::InvalidLimit,
        )?;
        if o.limit == 0 {
            ensure(used(&t) == 0, C::CannotDelete)?;
            pools::track(&mut x.book, id, o, -1)?;
            x.book.drop_entry(id, &k, n, n);
        } else {
            t.limit = o.limit;
            x.book.save_line(t);
        }
    } else {
        ensure(o.limit != 0, C::InvalidLimit)?;
        pools::track(&mut x.book, id, o, 1)?;
        let t = TrustLineEntry {
            account_id: id.clone(),
            flags: start_flags(&x.book, iss)?,
            asset,
            limit: o.limit,
            ..Default::default()
        };
        x.book.save_line(t);
        x.add_reserve(id, &k, n, n).ok_or(C::LowReserve)?;
    }
    Ok(C::Success)
}
pub(super) fn allowed_asset(id: &AccountId, code: &AssetCode) -> Asset {
    match code {
        AssetCode::CreditAlphanum4(c) => Asset::CreditAlphanum4(AlphaNum4 {
            asset_code: c.clone(),
            issuer: id.clone(),
        }),
        AssetCode::CreditAlphanum12(c) => Asset::CreditAlphanum12(AlphaNum12 {
            asset_code: c.clone(),
            issuer: id.clone(),
        }),
    }
}
pub(super) fn allow(x: &mut Execution, id: &AccountId, o: &AllowTrustOp) -> Code<AllowTrustResult> {
    use AllowTrustResult::*;
    let src = x.book.owner(id);
    ensure(id != &o.trustor, SelfNotAllowed)?;
    ensure(src.flags & 1 != 0, TrustNotRequired)?;
    ensure(o.authorize <= 2, Malformed)?;
    let credit = allowed_asset(id, &o.asset);
    let mut t = x
        .book
        .line(&o.trustor, &line_asset(&credit))
        .ok_or(NoTrustLine)?;
    ensure(o.authorize == 1 || src.flags & 2 != 0, CantRevoke)?;
    let flags = (t.flags & !3) | o.authorize;
    x.authorized(&credit, &o.trustor, t.flags, flags);
    t.flags = flags;
    x.book.save_line(t);
    Ok(Success)
}
pub(super) fn flags(
    x: &mut Execution,
    id: &AccountId,
    o: &SetTrustLineFlagsOp,
) -> Code<SetTrustLineFlagsResult> {
    use SetTrustLineFlagsResult::*;
    ensure(
        issuer(&o.asset) == Some(id) && o.clear_flags & o.set_flags == 0,
        Malformed,
    )?;
    ensure(o.set_flags <= 2 && o.clear_flags <= 7, Malformed)?;
    let mut t = x
        .book
        .line(&o.trustor, &line_asset(&o.asset))
        .ok_or(NoTrustLine)?;
    let flags = (t.flags & !o.clear_flags) | o.set_flags;
    ensure(flags & 3 != 3, InvalidState)?;
    ensure(
        flags & 3 == 1 || x.book.owner(id).flags & 2 != 0,
        CantRevoke,
    )?;
    x.authorized(&o.asset, &o.trustor, t.flags, flags);
    t.flags = flags;
    x.book.save_line(t);
    Ok(Success)
}
pub(super) fn claw(x: &mut Execution, id: &AccountId, o: &ClawbackOp) -> Code<ClawbackResult> {
    use ClawbackResult::*;
    let from = o.from.clone().account_id();
    ensure(
        o.amount > 0 && issuer(&o.asset) == Some(id) && &from != id,
        Malformed,
    )?;
    let mut t = x.book.line(&from, &line_asset(&o.asset)).ok_or(NoTrust)?;
    ensure(t.flags & 4 != 0, NotClawbackEnabled)?;
    ensure(
        t.balance.saturating_sub(debts(&t).selling) >= o.amount,
        Underfunded,
    )?;
    x.claw_event(&o.asset, ScAddress::Account(from), o.amount);
    t.balance -= o.amount;
    x.book.save_line(t);
    Ok(Success)
}
