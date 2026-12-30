//! Replay only built-in Stellar Asset Contract calls. This probe does not fetch
//! executable contract code, submit transactions or require a funded account.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

fn asset_call(signed: &TransactionEnvelope) -> Option<(&LedgerFootprint, String)> {
    let tx = match signed {
        TransactionEnvelope::Tx(tx) => tx,
        TransactionEnvelope::TxFeeBump(b) => {
            let FeeBumpTransactionInnerTx::Tx(inner) = &b.tx.inner_tx;
            inner
        }
        _ => return None,
    };
    let TransactionExt::V1(data) = &tx.tx.ext else {
        return None;
    };
    let f = &data.resources.footprint;
    if tx.tx.operations.len() != 1
        || f.read_only.len() + f.read_write.len() > 32
        || f.read_only
            .iter()
            .chain(&f.read_write)
            .any(|k| matches!(k, LedgerKey::ContractCode(_)))
    {
        return None;
    }
    let OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
        host_function: HostFunction::InvokeContract(call),
        ..
    }) = &tx.tx.operations[0].body
    else {
        return None;
    };
    Some((f, call.function_name.0.to_utf8_string_lossy()))
}

#[derive(Default)]
struct Inputs {
    before: BTreeMap<LedgerKey, LedgerEntry>,
    created: BTreeSet<LedgerKey>,
    until: BTreeMap<LedgerKey, u32>,
}

impl Inputs {
    fn original(record: &TransactionResultMetaV1, meta: &TransactionMetaV4) -> Option<Self> {
        let mut inputs = Self::default();
        for change in record
            .fee_processing
            .0
            .iter()
            .chain(&meta.tx_changes_before.0)
            .chain(meta.operations.iter().flat_map(|o| o.changes.0.iter()))
        {
            match change {
                LedgerEntryChange::Created(e) => {
                    inputs.created.insert(e.to_key());
                }
                LedgerEntryChange::State(e) => {
                    // Replaying TTL extensions would require an older expiration index.
                    if matches!(e.data, LedgerEntryData::Ttl(_)) {
                        return None;
                    }
                    inputs.before.entry(e.to_key()).or_insert_with(|| e.clone());
                }
                LedgerEntryChange::Restored(_) => return None,
                _ => {}
            }
        }
        Some(inputs)
    }

    async fn fill(&mut self, client: &Client, f: &LedgerFootprint, seq: u32) -> Result<bool> {
        let keys = f
            .read_only
            .iter()
            .chain(&f.read_write)
            .filter(|k| !self.created.contains(k))
            .cloned()
            .collect::<Vec<_>>();
        if !keys.is_empty() {
            let current = entries(client, &keys).await?;
            for row in current["entries"].as_array().into_iter().flatten() {
                let key: LedgerKey = decode(&row["key"])?;
                let modified = serde_json::from_value(row["lastModifiedLedgerSeq"].clone())?;
                // Only a read untouched since this close can stand in for its before-image.
                if modified >= seq && !self.before.contains_key(&key) {
                    return Ok(false);
                }
                if let Some(ttl) = row.get("liveUntilLedgerSeq") {
                    self.until
                        .insert(key.clone(), serde_json::from_value(ttl.clone())?);
                }
                self.before.entry(key).or_insert(LedgerEntry {
                    data: decode(&row["xdr"])?,
                    ext: decode(&row["extXdr"])?,
                    last_modified_ledger_seq: modified,
                });
            }
        }
        // A previous transaction on this ledger must not have modified our starting state.
        Ok(self.before.iter().all(|(k, e)| {
            e.last_modified_ledger_seq < seq
                && (!matches!(k, LedgerKey::ContractData(_)) || self.until.contains_key(k))
        }))
    }
}

async fn replay(
    client: &Client,
    preset: NetworkPreset,
    settings: &Settings,
    ledger: &LedgerCloseMetaV2,
    signed: &TransactionEnvelope,
    record: &TransactionResultMetaV1,
) -> Result<bool> {
    let Some((footprint, method)) = asset_call(signed) else {
        return Ok(false);
    };
    let TransactionMeta::V4(ref meta) = record.tx_apply_processing else {
        return Ok(false);
    };
    if !matches!(
        record.result.result.result,
        TransactionResultResult::TxSuccess(_) | TransactionResultResult::TxFeeBumpInnerSuccess(_)
    ) || meta.diagnostic_events.is_empty()
    {
        return Ok(false);
    }
    let h = &ledger.ledger_header.header;
    let Some(mut inputs) = Inputs::original(record, meta) else {
        return Ok(false);
    };
    if inputs
        .before
        .values()
        .any(|e| e.last_modified_ledger_seq >= h.ledger_seq)
        || !inputs.fill(client, footprint, h.ledger_seq).await?
    {
        return Ok(false);
    }
    let local = StellarEnv::with_config(EnvConfig {
        preset: Some(preset),
        passphrase: client.network().passphrase().into(),
        sequence: h.ledger_seq - 1,
        timestamp: h.scp_value.close_time.0 - 1,
        close_seconds: 1,
        ..Default::default()
    })?;
    local.load_settings(&settings.data)?;
    for (key, entry) in inputs.before {
        local.put_entry(entry, inputs.until.get(&key).copied())?;
    }
    let receipt = local.execute(signed.clone())?;
    assert_eq!(receipt.hash, record.result.transaction_hash.0);
    assert_eq!(
        receipt.result, record.result.result,
        "{method} charged result"
    );
    assert_eq!(
        receipt.fee_changes, record.fee_processing,
        "{method} initial fee"
    );
    assert_eq!(
        receipt.refund_changes, record.post_tx_apply_fee_processing,
        "{method} refund"
    );
    let TransactionMeta::V4(ref actual) = receipt.meta else {
        panic!("wrong local metadata version")
    };
    assert_eq!(
        actual.soroban_meta, meta.soroban_meta,
        "{method} return value and fee split"
    );
    assert_eq!(actual.events, meta.events, "{method} transaction events");
    assert_eq!(
        actual.operations[0].events, meta.operations[0].events,
        "{method} host events"
    );
    // Core's change groups are unordered. Compare every XDR change, including TTLs.
    let changes = |m: &TransactionMetaV4| {
        let mut all = m.operations[0].changes.0.to_vec();
        all.sort();
        all
    };
    assert_eq!(changes(actual), changes(meta), "{method} changes");
    let mut recorded = receipt.clone();
    recorded.meta = record.tx_apply_processing.clone();
    let mut counters = recorded.host_metrics();
    counters.remove("invoke_time_nsecs");
    assert_eq!(counters.len(), 18, "{method} recorded metrics");
    assert_eq!(
        receipt.host_metrics(),
        counters,
        "{method} execution counters"
    );
    println!(
        "  Confirmed asset contract {method} at {} matched result XDR, fee breakdown, changes, events and all {} deterministic counters. CPU {} instructions. Memory {} bytes. Charged {} stroops.",
        h.ledger_seq,
        counters.len(),
        counters["cpu_insn"],
        counters["mem_byte"],
        receipt.result.fee_charged
    );
    Ok(true)
}

pub(super) async fn check(
    client: &Client,
    preset: NetworkPreset,
    settings: &Settings,
    ledger: &LedgerCloseMetaV2,
) -> Result<bool> {
    if !settings.contains(ledger.ledger_header.header.ledger_seq - 1) {
        return Ok(false);
    }
    let GeneralizedTransactionSet::V1(tx_set) = &ledger.tx_set;
    let TransactionPhase::V1(phase) = &tx_set.phases[1] else {
        return Ok(false);
    };
    // An isolated replay has no competing bids.
    if phase.base_fee.unwrap_or(100) != i64::from(ledger.ledger_header.header.base_fee) {
        return Ok(false);
    }
    for tx in phase
        .execution_stages
        .iter()
        .flat_map(|s| s.0.iter())
        .flat_map(|c| c.0.iter())
    {
        if asset_call(tx).is_none() {
            continue;
        }
        let id = tx.hash(client.network().network_id())?;
        let r = ledger
            .tx_processing
            .iter()
            .find(|r| r.result.transaction_hash.0 == id)
            .ok_or("missing Soroban transaction result")?;
        if replay(client, preset, settings, ledger, tx, r).await? {
            return Ok(true);
        }
    }
    Ok(false)
}
