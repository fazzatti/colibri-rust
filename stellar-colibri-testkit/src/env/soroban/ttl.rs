use super::*;
use ExtendFootprintTtlResult as E;
use RestoreFootprintResult as T;

fn change(
    b: &Book,
    k: &LedgerKey,
    until: u32,
    calc: &Budget,
    restore: bool,
) -> Result<Option<(fees::LedgerEntryRentChange, u32)>, E> {
    let (Some(old), Some(entry)) = (b.ttl(k), b.entries.get(k)) else {
        return Ok(None);
    };
    if until <= old || restore != b.archived(k) {
        return Ok(None);
    }
    let size = bytes(entry).len() as u32;
    let rent_size = b
        .rent_size(calc, entry, size)
        .ok_or(E::ResourceLimitExceeded)?;
    Ok(Some((
        fees::LedgerEntryRentChange {
            is_persistent: !temporary(k),
            is_code_entry: matches!(k, LedgerKey::ContractCode(_)),
            old_size_bytes: if restore { 0 } else { rent_size },
            new_size_bytes: rent_size,
            old_live_until_ledger: if restore { 0 } else { old },
            new_live_until_ledger: until,
        },
        size,
    )))
}
fn renew(
    x: &mut Execution,
    d: &SorobanTransactionData,
    net: &NetworkConfig,
    delta: u32,
    restore: bool,
) -> Result<(), E> {
    if delta >= net.max_entry_ttl {
        return Err(E::Malformed);
    }
    // Both the current ledger and max TTL are capped at i32::MAX.
    let until = x.book.seq() + delta;
    let calc = meter(net, net.tx_max_instructions as u32);
    let mut changes = vec![];
    let mut total = 0u64;
    for k in keys(&d.resources.footprint) {
        if !expirable(k) || (restore && temporary(k)) {
            return Err(E::Malformed);
        }
        if let Some((rent, size)) = change(&x.book, k, until, &calc, restore)? {
            changes.push(rent);
            total += u64::from(size);
            x.book.set_ttl(k, until);
        }
    }
    if restore && total > u64::from(d.resources.disk_read_bytes.min(d.resources.write_bytes)) {
        return Err(E::ResourceLimitExceeded);
    }
    if !x.bill(d, net, &changes, 0) {
        return Err(E::InsufficientRefundableFee);
    }
    Ok(())
}
pub(super) fn extend(
    x: &mut Execution,
    d: &SorobanTransactionData,
    net: &NetworkConfig,
    delta: u32,
) -> OpResult {
    if !d.resources.footprint.read_write.is_empty() {
        return Err(bad(R::ExtendFootprintTtl(E::Malformed)));
    }
    renew(x, d, net, delta, false).map_err(|e| bad(R::ExtendFootprintTtl(e)))?;
    Ok(R::ExtendFootprintTtl(E::Success))
}
pub(super) fn restore(
    x: &mut Execution,
    d: &SorobanTransactionData,
    net: &NetworkConfig,
) -> OpResult {
    if !d.resources.footprint.read_only.is_empty() {
        return Err(bad(R::RestoreFootprint(T::Malformed)));
    }
    renew(x, d, net, net.min_persistent_entry_ttl - 1, true).map_err(|e| {
        let code = T::from_xdr(bytes(&e), Limits::none()).expect("matching TTL result codes");
        bad(R::RestoreFootprint(code))
    })?;
    Ok(R::RestoreFootprint(T::Success))
}
