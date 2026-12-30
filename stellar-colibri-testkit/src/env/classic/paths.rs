use super::*;
use PathPaymentStrictReceiveResult as Rcv;
use PathPaymentStrictSendResult as S;
use ethnum::I256;
use offers::Trade;

fn pool_price(input: i64, output: i64, n: i64, exact_send: bool) -> Option<i64> {
    if input.min(output).min(n) <= 0 {
        return None;
    }
    let (x, y, z) = (I256::from(input), I256::from(output), I256::from(n));
    let quote = if exact_send {
        y * z * 9970 / (x * 10000 + z * 9970)
    } else {
        if n >= output {
            return None;
        }
        let d = (y - z) * 9970;
        (x * z * 10000 + d - 1) / d
    };
    i64::try_from(quote).ok().filter(|v| *v > 0)
}
fn pool_swap(
    b: &mut Book,
    input: &Asset,
    output: &Asset,
    n: i64,
    exact_send: bool,
) -> Option<(i64, ClaimAtom)> {
    let forward = input < output;
    let (a, c) = if forward {
        (input, output)
    } else {
        (output, input)
    };
    let params = LiquidityPoolConstantProductParameters {
        asset_a: a.clone(),
        asset_b: c.clone(),
        fee: 30,
    };
    let id = PoolId(hash(
        &LiquidityPoolParameters::LiquidityPoolConstantProduct(params),
    ));
    let mut p = b.pool(&id)?;
    let (src, dst) = if forward {
        (&mut p.reserve_a, &mut p.reserve_b)
    } else {
        (&mut p.reserve_b, &mut p.reserve_a)
    };
    let quote = pool_price(*src, *dst, n, exact_send)?;
    let (paid, received) = if exact_send { (n, quote) } else { (quote, n) };
    *src = src.checked_add(paid)?;
    *dst -= received;
    b.save_pool(&id, p);
    Some((
        quote,
        ClaimAtom::LiquidityPool(ClaimLiquidityAtom {
            liquidity_pool_id: id,
            asset_sold: output.clone(),
            amount_sold: received,
            asset_bought: input.clone(),
            amount_bought: paid,
        }),
    ))
}
fn swap(
    b: &mut Book,
    id: &AccountId,
    input: &Asset,
    output: &Asset,
    n: i64,
    send: bool,
) -> Result<(i64, Vec<ClaimAtom>), S> {
    if input == output {
        return Ok((n, vec![]));
    }
    let mut pool = b.clone();
    let alt = pool_swap(&mut pool, input, output, n, send);
    let (limit, want) = if send { (n, i64::MAX) } else { (i64::MAX, n) };
    let mut trade = Trade {
        limit,
        want,
        ..Default::default()
    };
    let matched = trade.cross(b, id, input, output, None);
    let (total, quote) = if send {
        (trade.sent, trade.got)
    } else {
        (trade.got, trade.sent)
    };
    if let Some((q, c)) = alt
        && (total < n || (send && q >= quote) || (!send && q <= quote))
    {
        *b = pool;
        return Ok((q, vec![c]));
    }
    matched.map_err(|_| S::OfferCrossSelf)?;
    ensure(total == n, S::TooFewOffers)?;
    Ok((quote, trade.claims))
}
fn debit(b: &mut Book, id: &AccountId, asset: &Asset, n: i64) -> Result<(), S> {
    b.adjust(id, asset, -n).map_err(|v| match v {
        PaymentResult::NoTrust => S::SrcNoTrust,
        PaymentResult::NotAuthorized => S::SrcNotAuthorized,
        _ => S::Underfunded,
    })
}
fn credit(
    b: &mut Book,
    to: &MuxedAccount,
    asset: &Asset,
    n: i64,
) -> Result<SimplePaymentResult, S> {
    let destination = to.clone().account_id();
    ensure(b.account(&destination).is_some(), S::NoDestination)?;
    b.adjust(&destination, asset, n).map_err(|v| match v {
        PaymentResult::NoTrust => S::NoTrust,
        PaymentResult::NotAuthorized => S::NotAuthorized,
        _ => S::LineFull,
    })?;
    Ok(SimplePaymentResult {
        destination,
        asset: asset.clone(),
        amount: n,
    })
}
pub(super) fn send(x: &mut Execution, id: &AccountId, o: &PathPaymentStrictSendOp) -> Code<S> {
    ensure(o.send_amount > 0 && o.dest_min > 0, S::Malformed)?;
    let mut n = o.send_amount;
    let mut from = &o.send_asset;
    let mut claims = vec![];
    debit(&mut x.book, id, from, n)?;
    for to in o.path.iter().chain([&o.dest_asset]) {
        let (received, rows) = swap(&mut x.book, id, from, to, n, true)?;
        n = received;
        claims.extend(rows);
        from = to;
    }
    ensure(n >= o.dest_min, S::UnderDestmin)?;
    let last = credit(&mut x.book, &o.destination, &o.dest_asset, n)?;
    x.trades(id, &claims);
    x.transfer(
        &o.dest_asset,
        ScAddress::Account(id.clone()),
        &o.destination,
        n,
    );
    Ok(S::Success(PathPaymentStrictSendResultSuccess {
        offers: list(claims),
        last,
    }))
}
fn convert(s: S) -> Rcv {
    // Shared path-payment result codes, except for the final bound.
    Rcv::from_xdr(bytes(&s), Limits::none()).expect("equivalent path failure")
}
pub(super) fn receive(
    x: &mut Execution,
    id: &AccountId,
    o: &PathPaymentStrictReceiveOp,
) -> Code<Rcv> {
    ensure(o.dest_amount > 0 && o.send_max > 0, Rcv::Malformed)?;
    let mut n = o.dest_amount;
    let mut to = &o.dest_asset;
    let mut hops = vec![];
    for from in o.path.iter().rev().chain([&o.send_asset]) {
        let (sent, rows) = swap(&mut x.book, id, from, to, n, false).map_err(convert)?;
        n = sent;
        hops.push(rows);
        to = from;
    }
    ensure(n <= o.send_max, Rcv::OverSendmax)?;
    debit(&mut x.book, id, &o.send_asset, n).map_err(convert)?;
    let last =
        credit(&mut x.book, &o.destination, &o.dest_asset, o.dest_amount).map_err(convert)?;
    let claims: Vec<_> = hops.into_iter().rev().flatten().collect();
    x.trades(id, &claims);
    x.transfer(
        &o.dest_asset,
        ScAddress::Account(id.clone()),
        &o.destination,
        o.dest_amount,
    );
    Ok(Rcv::Success(PathPaymentStrictReceiveResultSuccess {
        offers: list(claims),
        last,
    }))
}
