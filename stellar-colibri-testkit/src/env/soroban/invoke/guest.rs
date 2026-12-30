//! Invoke the same entry point as Core in a compilation unit without recording_mode.
use super::wire::*;
use soroban_env_host::{
    Host, HostError, LedgerInfo, ModuleCache,
    budget::Budget,
    e2e_invoke::{self as host, TtlLedgerEntryMeta},
    xdr::*,
};

fn failure(e: HostError) -> Failure {
    if e.error.is_type(ScErrorType::Budget) {
        Failure::Budget
    } else {
        Failure::Trapped
    }
}

fn modules(entries: &[Entry], info: &LedgerInfo) -> Result<ModuleCache, HostError> {
    let host = Host::default();
    // A fresh module cache belongs to this invocation's protocol version.
    host.set_ledger_info(info.clone())
        .and_then(|()| ModuleCache::new(&host))
        .and_then(|cache| {
            for raw in entries.iter().filter_map(|(entry, _)| entry.as_ref()) {
                let e = LedgerEntry::from_xdr(raw, Limits::none()).expect("validated ledger input");
                if let LedgerEntryData::ContractCode(code) = e.data {
                    cache.parse_and_cache_module_simple(
                        &host,
                        info.protocol_version,
                        &code.code,
                    )?;
                }
            }
            Ok(cache)
        })
}

fn apply(out: host::InvokeHostFunctionResult) -> Result<Applied, HostError> {
    let value = out.encoded_invoke_result?;
    let rent = host::extract_rent_changes(&out.ledger_changes)
        .into_iter()
        .map(|r| Rent {
            is_persistent: r.is_persistent,
            is_code_entry: r.is_code_entry,
            old_size_bytes: r.old_size_bytes,
            new_size_bytes: r.new_size_bytes,
            old_live_until_ledger: r.old_live_until_ledger,
            new_live_until_ledger: r.new_live_until_ledger,
        })
        .collect();
    let changes = out
        .ledger_changes
        .into_iter()
        .map(|c| Change {
            read_only: c.read_only,
            encoded_key: c.encoded_key,
            encoded_new_value: c.encoded_new_value,
            live_until: c.ttl_change.map(|t| t.new_live_until_ledger),
        })
        .collect();
    Ok(Applied {
        value,
        events: out.encoded_contract_events,
        changes,
        rent,
    })
}

fn invoke(
    call: Call,
    meter: &Budget,
    diagnostics: &mut Vec<DiagnosticEvent>,
) -> Result<Applied, HostError> {
    let info = LedgerInfo::from(call.ledger);
    let cache = modules(&call.entries, &info)?;
    let entries = call.entries.into_iter().map(|(entry, meta)| {
        (
            entry,
            meta.map(
                |(live_until_ledger, entry_size_for_rent)| TtlLedgerEntryMeta {
                    live_until_ledger,
                    entry_size_for_rent,
                },
            ),
        )
    });
    let out = host::invoke_host_function(
        meter,
        true,
        call.function,
        call.resources,
        &call.restored,
        call.source,
        call.auth.into_iter(),
        info,
        entries,
        call.seed.to_vec(),
        diagnostics,
        None,
        Some(cache),
    )?;
    apply(out)
}

pub(crate) fn execute(encoded: &[u8]) -> Vec<u8> {
    let call: Call = postcard::from_bytes(encoded).expect("private host request");
    let costs = |table: &[u8]| {
        ContractCostParams::from_xdr(table, Limits::none()).expect("validated cost table")
    };
    let budget = Budget::try_from_configs(
        call.instructions.into(),
        call.memory.into(),
        costs(&call.cpu_costs),
        costs(&call.memory_costs),
    )
    .expect("validated network settings");
    let mut diagnostics = vec![];
    let result = invoke(call, &budget, &mut diagnostics).map_err(failure);
    let reply = Reply {
        cpu: budget.get_cpu_insns_consumed().expect("finished host"),
        memory: budget.get_mem_bytes_consumed().expect("finished host"),
        diagnostics: diagnostics
            .into_iter()
            .map(|d| d.to_xdr(Limits::none()).expect("host diagnostic"))
            .collect(),
        result,
    };
    postcard::to_allocvec(&reply).expect("private host response")
}
