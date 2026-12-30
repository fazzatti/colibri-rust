use super::*;
use InvokeHostFunctionResult as Code;
use std::collections::BTreeSet;
use wire::{Applied as Output, Entry as Input};

#[cfg(test)]
mod buffer;
#[cfg(test)]
mod guest;
mod metrics;
mod vm;
mod wire;
use metrics::Usage;

fn encode(b: &Book, key: &LedgerKey, budget: &Budget) -> Result<Input, Code> {
    let Some(e) = b.entries.get(key) else {
        return Ok((None, None));
    };
    let data = bytes(e);
    let meta = if let Some(end) = b.ttl(key) {
        let size = b
            .rent_size(budget, e, data.len() as u32)
            .ok_or(Code::ResourceLimitExceeded)?;
        Some((end, size))
    } else {
        None
    };
    Ok((Some(data), meta))
}
fn inputs(
    b: &Book,
    d: &SorobanTransactionData,
    net: &NetworkConfig,
    usage: &mut Usage,
) -> Result<(Vec<Input>, Vec<u32>), Code> {
    let f = &d.resources.footprint;
    let allowed: BTreeSet<_> = restored(d).iter().copied().collect();
    let calc = meter(net, net.tx_max_instructions as u32);
    let mut data = vec![];
    let mut restored = vec![];
    let mut total = 0u64;
    for (i, k) in keys(f).enumerate() {
        let (buf, mut ttl) = encode(b, k, &calc)?;
        let archived = b.archived(k);
        if archived {
            let index = i
                .checked_sub(f.read_only.len())
                .ok_or(Code::EntryArchived)? as u32;
            if !allowed.contains(&index) {
                return Err(Code::EntryArchived);
            }
            let m = ttl.as_mut().expect("archived entry has TTL");
            m.0 = b.seq().saturating_add(net.min_persistent_entry_ttl - 1);
            restored.push(index);
        }
        let disk = archived || !expirable(k);
        let size = buf.as_ref().map_or(0, Vec::len) as u64;
        usage.read(k, size, disk);
        if disk {
            total += size;
        }
        data.push((buf, ttl));
    }
    if total > u64::from(d.resources.disk_read_bytes) {
        return Err(Code::ResourceLimitExceeded);
    }
    Ok((data, restored))
}
fn apply(b: &mut Book, change: &wire::Change, usage: &mut Usage) -> Result<u64, Code> {
    let key = LedgerKey::from_xdr(&change.encoded_key, Limits::none()).expect("host key");
    let mut size = 0;
    if !change.read_only {
        match &change.encoded_new_value {
            Some(v) => {
                let mut e = LedgerEntry::from_xdr(v, Limits::none()).expect("host entry");
                size = v.len() as u64;
                usage.write(&key, size);
                if !b.fits(&e, v.len() as u32) {
                    return Err(Code::ResourceLimitExceeded);
                }
                e.last_modified_ledger_seq = b.seq();
                Arc::make_mut(&mut b.entries).insert(key.clone(), e);
            }
            None => {
                b.remove(&key);
                b.remove(&ttl_key(&key));
                return Ok(0);
            }
        }
    }
    if let Some(t) = change.live_until
        && b.ttl(&key) != Some(t)
    {
        b.set_ttl(&key, t);
    }
    Ok(size)
}
fn outcome(
    x: &mut Execution,
    d: &SorobanTransactionData,
    net: &NetworkConfig,
    out: Output,
    usage: &mut Usage,
) -> Result<Code, Code> {
    let raw = out.value;
    let size = raw.len() + out.events.iter().map(Vec::len).sum::<usize>();
    usage.events(&out.events, size);
    if !x
        .book
        .accepts(&charges(d, &x.tx, 0, size as u32), &d.resources.footprint)
    {
        return Err(Code::ResourceLimitExceeded);
    }
    let rent = out
        .rent
        .into_iter()
        .map(|r| fees::LedgerEntryRentChange {
            is_persistent: r.is_persistent,
            is_code_entry: r.is_code_entry,
            old_size_bytes: r.old_size_bytes,
            new_size_bytes: r.new_size_bytes,
            old_live_until_ledger: r.old_live_until_ledger,
            new_live_until_ledger: r.new_live_until_ledger,
        })
        .collect::<Vec<_>>();
    if !x.bill(d, net, &rent, size as u32) {
        return Err(Code::InsufficientRefundableFee);
    }
    let written: u64 = out
        .changes
        .iter()
        .map(|c| apply(&mut x.book, c, usage))
        .sum::<Result<_, _>>()?;
    if written > u64::from(d.resources.write_bytes) {
        return Err(Code::ResourceLimitExceeded);
    }
    x.events = out
        .events
        .iter()
        .map(|v| ContractEvent::from_xdr(v, Limits::none()).expect("host event"))
        .collect();
    let ret = ScVal::from_xdr(raw, Limits::none()).expect("host result");
    x.value = Some(ret.clone());
    Ok(Code::Success(hash(&InvokeHostFunctionSuccessPreImage {
        return_value: ret,
        events: list(x.events.clone()),
    })))
}
pub(super) fn run(
    x: &mut Execution,
    id: &AccountId,
    d: &SorobanTransactionData,
    net: &NetworkConfig,
    o: &InvokeHostFunctionOp,
) -> Result<Code, Code> {
    let mut usage = Usage::default();
    let result = invoke(x, id, d, net, o, &mut usage);
    usage.append(&mut x.diagnostics, result.is_ok());
    result
}

fn invoke(
    x: &mut Execution,
    id: &AccountId,
    d: &SorobanTransactionData,
    net: &NetworkConfig,
    o: &InvokeHostFunctionOp,
    usage: &mut Usage,
) -> Result<Code, Code> {
    let (entries, restored) = inputs(&x.book, d, net, usage)?;
    let info = x.book.info(x.network, net);
    let reply = vm::execute(&wire::Call {
        ledger: info.into(),
        instructions: d.resources.instructions,
        memory: net.tx_memory_limit,
        cpu_costs: bytes(&net.cpu_cost_params),
        memory_costs: bytes(&net.memory_cost_params),
        function: bytes(&o.host_function),
        resources: bytes(&d.resources),
        restored,
        source: bytes(id),
        auth: o.auth.iter().map(bytes).collect(),
        entries,
        seed: x.seed,
    });
    usage.compute(reply.cpu, reply.memory);
    x.diagnostics = reply
        .diagnostics
        .iter()
        .map(|raw| DiagnosticEvent::from_xdr(raw, Limits::none()).expect("host diagnostic"))
        .collect();
    let out = reply.result.map_err(|reason| match reason {
        wire::Failure::Budget => Code::ResourceLimitExceeded,
        wire::Failure::Trapped => Code::Trapped,
    })?;
    outcome(x, d, net, out, usage)
}
