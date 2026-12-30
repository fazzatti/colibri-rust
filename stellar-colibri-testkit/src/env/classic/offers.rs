use super::*;
use ManageOfferSuccessResultOffer as Effect;
use ManageSellOfferResult as M;
use pools::ratio;

// A success can carry an entire offer. Keep the cold error path pointer-sized.
type OfferResult<T> = Result<T, Box<M>>;

pub(super) fn manage(x: &mut Execution, id: &AccountId, op: &Op) -> OpResult {
    let (mut o, buy, passive) = match op {
        Op::ManageSellOffer(v) => (v.clone(), None, false),
        Op::CreatePassiveSellOffer(v) => (
            ManageSellOfferOp {
                selling: v.selling.clone(),
                buying: v.buying.clone(),
                amount: v.amount,
                price: v.price.clone(),
                offer_id: 0,
            },
            None,
            true,
        ),
        Op::ManageBuyOffer(v) => (
            ManageSellOfferOp {
                selling: v.selling.clone(),
                buying: v.buying.clone(),
                amount: v.buy_amount,
                price: Price {
                    n: v.price.d,
                    d: v.price.n,
                },
                offer_id: v.offer_id,
            },
            Some(v.buy_amount),
            false,
        ),
        _ => return Err(Box::new(OperationResult::OpNotSupported)),
    };
    let r = manage_offer(x, id, &mut o, buy, passive).map_err(|e| *e);
    if buy.is_some() {
        // ManageBuyOffer and ManageSellOffer share the same XDR result codes and payloads.
        let convert = |v: M| {
            ManageBuyOfferResult::from_xdr(bytes(&v), Limits::none()).expect("matching offer union")
        };
        complete(r.map(convert).map_err(convert), R::ManageBuyOffer)
    } else if passive {
        complete(r, R::CreatePassiveSellOffer)
    } else {
        complete(r, R::ManageSellOffer)
    }
}
fn valid(o: &ManageSellOfferOp) -> OfferResult<()> {
    ensure(
        o.amount >= 0 && o.offer_id >= 0 && o.selling != o.buying,
        M::Malformed,
    )?;
    ensure(o.price.n > 0 && o.price.d > 0, M::Malformed)?;
    ensure(o.offer_id > 0 || o.amount > 0, M::NotFound).map_err(Box::new)
}
fn cost(o: &OfferEntry) -> i64 {
    ratio(o.amount, o.price.n.into(), o.price.d.into(), true)
}
fn update_liability(b: &mut Book, a: &AccountId, asset: &Asset, buying: i64, selling: i64) {
    if issuer(asset) == Some(a) {
        return;
    }
    if asset == &Asset::Native {
        let Some(mut owner) = b.account(a) else {
            return;
        };
        let mut v = match owner.ext {
            AccountEntryExt::V1(v) => v,
            _ => Default::default(),
        };
        v.liabilities.buying = v.liabilities.buying.saturating_add(buying).max(0);
        v.liabilities.selling = v.liabilities.selling.saturating_add(selling).max(0);
        owner.ext = AccountEntryExt::V1(v);
        b.save(owner);
    } else {
        let Some(mut line) = b.line(a, &line_asset(asset)) else {
            return;
        };
        let mut v = match line.ext {
            TrustLineEntryExt::V1(v) => v,
            _ => Default::default(),
        };
        v.liabilities.buying = v.liabilities.buying.saturating_add(buying).max(0);
        v.liabilities.selling = v.liabilities.selling.saturating_add(selling).max(0);
        line.ext = TrustLineEntryExt::V1(v);
        b.save_line(line);
    }
}
fn lock(b: &mut Book, o: &OfferEntry, sign: i64) {
    update_liability(b, &o.seller_id, &o.selling, 0, sign * o.amount);
    update_liability(b, &o.seller_id, &o.buying, sign * cost(o), 0);
}
fn check_line(b: &Book, id: &AccountId, o: &OfferEntry) -> OfferResult<()> {
    let (available, _) = b.limits(id, &o.selling).map_err(|e| {
        if e == PaymentResult::NotAuthorized {
            M::SellNotAuthorized
        } else {
            M::SellNoTrust
        }
    })?;
    let (_, space) = b.limits(id, &o.buying).map_err(|e| {
        if e == PaymentResult::NotAuthorized {
            M::BuyNotAuthorized
        } else {
            M::BuyNoTrust
        }
    })?;
    ensure(o.amount <= available, M::Underfunded)?;
    ensure(cost(o) <= space, M::LineFull).map_err(Box::new)
}
fn prepare(
    b: &mut Book,
    id: &AccountId,
    o: &ManageSellOfferOp,
    passive: bool,
) -> OfferResult<OfferEntry> {
    let mut entry = OfferEntry {
        seller_id: id.clone(),
        selling: o.selling.clone(),
        buying: o.buying.clone(),
        amount: o.amount,
        price: o.price.clone(),
        offer_id: o.offer_id,
        flags: passive.into(),
        ..Default::default()
    };
    if o.offer_id > 0 {
        let Some(LedgerEntryData::Offer(old)) = b
            .entries
            .get(&entry.to_key().into())
            .map(|e| e.data.clone())
        else {
            return Err(Box::new(M::NotFound));
        };
        entry.flags = old.flags;
        lock(b, &old, -1);
    }
    Ok(entry)
}
fn finish(x: &mut Execution, mut o: OfferEntry) -> OfferResult<Effect> {
    if o.amount == 0 {
        if o.offer_id > 0 {
            x.book.drop_entry(&o.seller_id, &o.to_key().into(), 1, 1);
        }
        return Ok(Effect::Deleted);
    }
    let create = o.offer_id == 0;
    if create {
        x.book.header.id_pool = x.book.header.id_pool.saturating_add(1);
        o.offer_id = x.book.header.id_pool as i64;
    }
    x.book.put(LedgerEntryData::Offer(o.clone()));
    if create {
        x.add_reserve(&o.seller_id, &o.to_key().into(), 1, 1)
            .ok_or(M::LowReserve)?;
    }
    check_line(&x.book, &o.seller_id, &o)?;
    lock(&mut x.book, &o, 1);
    Ok(if create {
        Effect::Created(o)
    } else {
        Effect::Updated(o)
    })
}
fn manage_offer(
    x: &mut Execution,
    id: &AccountId,
    o: &mut ManageSellOfferOp,
    buy: Option<i64>,
    passive: bool,
) -> OfferResult<M> {
    valid(o)?;
    if let Some(n) = buy {
        o.amount = ratio(n, o.price.d.into(), o.price.n.into(), true);
    }
    let mut entry = prepare(&mut x.book, id, o, passive)?;
    let mut trade = Trade {
        limit: o.amount,
        want: buy.unwrap_or(i64::MAX),
        ..Default::default()
    };
    if o.amount > 0 {
        check_line(&x.book, id, &entry)?;
        trade.cross(&mut x.book, id, &o.selling, &o.buying, Some(&entry))?;
        if trade.sent > 0 {
            settle(
                &mut x.book,
                id,
                &o.selling,
                trade.sent,
                &o.buying,
                trade.got,
            )?;
        }
        entry.amount = buy
            .map(|n| ratio(n - trade.got, o.price.d.into(), o.price.n.into(), true))
            .unwrap_or(o.amount - trade.sent);
    }
    x.trades(id, &trade.claims);
    let offer = finish(x, entry)?;
    Ok(M::Success(ManageOfferSuccessResult {
        offers_claimed: list(trade.claims),
        offer,
    }))
}
#[derive(Default)]
pub(super) struct Trade {
    pub limit: i64,
    pub want: i64,
    pub sent: i64,
    pub got: i64,
    pub claims: Vec<ClaimAtom>,
}
fn settle(
    b: &mut Book,
    id: &AccountId,
    selling: &Asset,
    sold: i64,
    buying: &Asset,
    received: i64,
) -> OfferResult<()> {
    b.adjust(id, selling, -sold).map_err(|_| M::Underfunded)?;
    b.adjust(id, buying, received)
        .map_err(|_| Box::new(M::LineFull))
}
fn crosses(taker: &OfferEntry, maker: &OfferEntry) -> bool {
    let left = i64::from(maker.price.n) * i64::from(taker.price.n);
    let right = i64::from(maker.price.d) * i64::from(taker.price.d);
    left < right || (left == right && taker.flags & 1 == 0)
}
impl Trade {
    pub fn cross(
        &mut self,
        b: &mut Book,
        actor: &AccountId,
        input: &Asset,
        output: &Asset,
        taker: Option<&OfferEntry>,
    ) -> OfferResult<()> {
        let mut rows: Vec<_> = b
            .entries
            .values()
            .filter_map(|e| match &e.data {
                LedgerEntryData::Offer(o) if &o.buying == input && &o.selling == output => {
                    Some(o.clone())
                }
                _ => None,
            })
            .collect();
        rows.sort_by(|a, b| {
            (i64::from(a.price.n) * i64::from(b.price.d))
                .cmp(&(i64::from(b.price.n) * i64::from(a.price.d)))
                .then(a.offer_id.cmp(&b.offer_id))
        });
        for row in rows {
            if self.sent == self.limit || self.got == self.want {
                break;
            }
            if taker.is_some_and(|t| t.offer_id == row.offer_id) {
                continue;
            }
            if taker.is_some_and(|t| !crosses(t, &row)) {
                break;
            }
            ensure(actor != &row.seller_id, M::CrossSelf)?;
            if b.frozen_maker(&row) {
                lock(b, &row, -1);
                b.drop_entry(&row.seller_id, &row.to_key().into(), 1, 1);
                continue;
            }
            self.take(b, row)?;
        }
        Ok(())
    }
    fn take(&mut self, b: &mut Book, mut o: OfferEntry) -> OfferResult<()> {
        let (n, d) = (i64::from(o.price.n), i64::from(o.price.d));
        let amount = ratio(self.limit - self.sent, d, n, false)
            .min(o.amount)
            .min(self.want - self.got);
        if amount == 0 {
            return Ok(());
        }
        let paid = ratio(amount, n, d, true);
        lock(b, &o, -1);
        settle(b, &o.seller_id, &o.selling, amount, &o.buying, paid)?;
        o.amount -= amount;
        if o.amount == 0 {
            b.drop_entry(&o.seller_id, &o.to_key().into(), 1, 1);
        } else {
            lock(b, &o, 1);
            b.put(LedgerEntryData::Offer(o.clone()));
        }
        self.sent += paid;
        self.got += amount;
        self.claims.push(ClaimAtom::OrderBook(ClaimOfferAtom {
            seller_id: o.seller_id,
            offer_id: o.offer_id,
            asset_sold: o.selling,
            amount_sold: amount,
            asset_bought: o.buying,
            amount_bought: paid,
        }));
        Ok(())
    }
}
