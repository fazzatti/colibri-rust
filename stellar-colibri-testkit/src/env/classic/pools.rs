use super::*;
use ChangeTrustResult as C;
use LiquidityPoolDepositResult as D;
use LiquidityPoolEntryConstantProduct as Pool;
use LiquidityPoolWithdrawResult as W;

impl Book {
    pub(super) fn pool(&self, id: &PoolId) -> Option<Pool> {
        let key = LedgerKeyLiquidityPool {
            liquidity_pool_id: id.clone(),
        };
        match self.entries.get(&key.into()).map(|e| &e.data) {
            Some(LedgerEntryData::LiquidityPool(a)) => Some({
                let LiquidityPoolEntryBody::LiquidityPoolConstantProduct(v) = &a.body;
                v.clone()
            }),
            _ => None,
        }
    }
    pub(super) fn save_pool(&mut self, id: &PoolId, p: Pool) {
        let body = LiquidityPoolEntryBody::LiquidityPoolConstantProduct(p);
        self.put(LedgerEntryData::LiquidityPool(LiquidityPoolEntry {
            liquidity_pool_id: id.clone(),
            body,
        }));
    }
    fn pool_use(&mut self, id: &AccountId, asset: &Asset, delta: i32) -> Result<(), C> {
        if asset == &Asset::Native || issuer(asset) == Some(id) {
            return Ok(());
        }
        let mut line = self
            .line(id, &line_asset(asset))
            .ok_or(C::TrustLineMissing)?;
        ensure(line.flags & 3 != 0, C::NotAuthMaintainLiabilities)?;
        let usage = TrustLineEntryExtensionV2 {
            liquidity_pool_use_count: trust::used(&line).saturating_add(delta),
            ..Default::default()
        };
        line.ext = TrustLineEntryExt::V1(TrustLineEntryV1 {
            liabilities: trust::debts(&line),
            ext: TrustLineEntryV1Ext::V2(usage),
        });
        self.save_line(line);
        Ok(())
    }
}
pub(super) fn track(
    book: &mut Book,
    id: &AccountId,
    o: &ChangeTrustOp,
    delta: i32,
) -> Result<(), C> {
    let ChangeTrustAsset::PoolShare(p) = &o.line else {
        return Ok(());
    };
    let LiquidityPoolParameters::LiquidityPoolConstantProduct(params) = p;
    ensure(
        params.asset_a < params.asset_b && params.fee == 30,
        C::Malformed,
    )?;
    book.pool_use(id, &params.asset_a, delta)?;
    book.pool_use(id, &params.asset_b, delta)?;
    let key = PoolId(hash(p));
    let mut pool = book.pool(&key).unwrap_or_else(|| Pool {
        params: params.clone(),
        ..Default::default()
    });
    pool.pool_shares_trust_line_count += i64::from(delta);
    if pool.pool_shares_trust_line_count == 0 {
        book.remove(
            &LedgerKeyLiquidityPool {
                liquidity_pool_id: key,
            }
            .into(),
        );
    } else {
        book.save_pool(&key, pool);
    }
    Ok(())
}
pub(super) fn ratio(a: i64, b: i64, d: i64, ceil: bool) -> i64 {
    let v = i128::from(a) * i128::from(b);
    let divisor = i128::from(d).max(1);
    ((v + if ceil { divisor - 1 } else { 0 }) / divisor).min(i128::from(i64::MAX)) as i64
}
fn amounts(p: &Pool, o: &LiquidityPoolDepositOp) -> (i64, i64, i64) {
    let (a, b) = (o.max_amount_a, o.max_amount_b);
    let total = p.total_pool_shares;
    if total == 0 {
        return (a, b, (i128::from(a) * i128::from(b)).isqrt() as i64);
    }
    let shares = ratio(a, total, p.reserve_a, false).min(ratio(b, total, p.reserve_b, false));
    (
        ratio(shares, p.reserve_a, total, true),
        ratio(shares, p.reserve_b, total, true),
        shares,
    )
}
fn price(a: i64, b: i64, min: &Price, max: &Price) -> Result<(), D> {
    ensure(
        [min.n, min.d, max.n, max.d].iter().all(|n| *n > 0),
        D::Malformed,
    )?;
    let (a, b) = (i128::from(a), i128::from(b));
    ensure(
        a * i128::from(min.d) >= b * i128::from(min.n)
            && a * i128::from(max.d) <= b * i128::from(max.n),
        D::BadPrice,
    )
}
fn pay(b: &mut Book, id: &AccountId, asset: &Asset, n: i64) -> Result<(), D> {
    b.adjust(id, asset, -n).map_err(|e| {
        if e == PaymentResult::NotAuthorized {
            D::NotAuthorized
        } else {
            D::Underfunded
        }
    })
}
pub(super) fn deposit(x: &mut Execution, id: &AccountId, o: &LiquidityPoolDepositOp) -> Code<D> {
    let k = &o.liquidity_pool_id;
    ensure(o.max_amount_a > 0 && o.max_amount_b > 0, D::Malformed)?;
    let mut line = x
        .book
        .line(id, &TrustLineAsset::PoolShare(k.clone()))
        .ok_or(D::NoTrust)?;
    let mut p = x.book.pool(k).ok_or(D::NoTrust)?;
    ensure(
        !x.book
            .frozen_assets(id, &p.params.asset_a, &p.params.asset_b),
        D::TrustlineFrozen,
    )?;
    let (a, b, shares) = amounts(&p, o);
    ensure(shares > 0, D::Underfunded)?;
    price(a, b, &o.min_price, &o.max_price)?;
    ensure(shares <= line.limit - line.balance, D::LineFull)?;
    pay(&mut x.book, id, &p.params.asset_a, a)?;
    pay(&mut x.book, id, &p.params.asset_b, b)?;
    p.reserve_a = p.reserve_a.checked_add(a).ok_or(D::PoolFull)?;
    p.reserve_b = p.reserve_b.checked_add(b).ok_or(D::PoolFull)?;
    p.total_pool_shares = p.total_pool_shares.checked_add(shares).ok_or(D::PoolFull)?;
    for (asset, amount) in [(&p.params.asset_a, a), (&p.params.asset_b, b)] {
        x.movement(
            asset,
            ScAddress::Account(id.clone()),
            ScAddress::LiquidityPool(k.clone()),
            amount,
            None,
        );
    }
    line.balance += shares;
    x.book.save_line(line);
    x.book.save_pool(k, p);
    Ok(D::Success)
}
pub(super) fn withdraw(x: &mut Execution, id: &AccountId, o: &LiquidityPoolWithdrawOp) -> Code<W> {
    let k = &o.liquidity_pool_id;
    ensure(
        o.amount > 0 && o.min_amount_a >= 0 && o.min_amount_b >= 0,
        W::Malformed,
    )?;
    let mut line = x
        .book
        .line(id, &TrustLineAsset::PoolShare(k.clone()))
        .ok_or(W::NoTrust)?;
    let mut p = x.book.pool(k).ok_or(W::NoTrust)?;
    ensure(
        !x.book
            .frozen_assets(id, &p.params.asset_a, &p.params.asset_b),
        W::TrustlineFrozen,
    )?;
    ensure(line.balance >= o.amount, W::Underfunded)?;
    let a = ratio(p.reserve_a, o.amount, p.total_pool_shares, false);
    let b = ratio(p.reserve_b, o.amount, p.total_pool_shares, false);
    ensure(a >= o.min_amount_a && b >= o.min_amount_b, W::UnderMinimum)?;
    x.book
        .adjust(id, &p.params.asset_a, a)
        .map_err(|_| W::LineFull)?;
    x.book
        .adjust(id, &p.params.asset_b, b)
        .map_err(|_| W::LineFull)?;
    for (asset, amount) in [(&p.params.asset_a, a), (&p.params.asset_b, b)] {
        x.transfer(
            asset,
            ScAddress::LiquidityPool(k.clone()),
            &id.clone().into(),
            amount,
        );
    }
    p.reserve_a -= a;
    p.reserve_b -= b;
    p.total_pool_shares -= o.amount;
    line.balance -= o.amount;
    x.book.save_line(line);
    x.book.save_pool(k, p);
    Ok(W::Success)
}
