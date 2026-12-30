//! Replay only built-in Stellar Asset Contract calls. This probe does not fetch
//! executable contract code, submit transactions or require a funded account.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use stellar_colibri_testkit::env::{Admission, CloseMode, Receipt};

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

fn fee_payer(record: &TransactionResultMetaV1) -> Option<&AccountId> {
    record
        .fee_processing
        .0
        .iter()
        .find_map(|change| match change {
            LedgerEntryChange::State(LedgerEntry {
                data: LedgerEntryData::Account(account),
                ..
            }) => Some(&account.account_id),
            _ => None,
        })
}

struct Call<'a> {
    signed: &'a TransactionEnvelope,
    footprint: &'a LedgerFootprint,
    method: String,
    record: &'a TransactionResultMetaV1,
    meta: &'a TransactionMetaV4,
}

impl<'a> Call<'a> {
    fn new(signed: &'a TransactionEnvelope, record: &'a TransactionResultMetaV1) -> Option<Self> {
        let (footprint, method) = asset_call(signed)?;
        let TransactionMeta::V4(meta) = &record.tx_apply_processing else {
            return None;
        };
        if !matches!(
            record.result.result.result,
            TransactionResultResult::TxSuccess(_)
                | TransactionResultResult::TxFeeBumpInnerSuccess(_)
        ) || meta.diagnostic_events.is_empty()
        {
            return None;
        }
        Some(Self {
            signed,
            footprint,
            method,
            record,
            meta,
        })
    }
}

#[derive(Default)]
struct Inputs {
    before: BTreeMap<LedgerKey, LedgerEntry>,
    created: BTreeSet<LedgerKey>,
    ttls: BTreeMap<LedgerKey, LedgerEntry>,
    until: BTreeMap<LedgerKey, u32>,
}

impl Inputs {
    fn original(calls: &[Call<'_>]) -> Option<Self> {
        let mut inputs = Self::default();
        // Core charges every transaction first, applies them in order and then refunds.
        let charges = calls.iter().flat_map(|call| &call.record.fee_processing.0);
        let operations = calls.iter().flat_map(|call| {
            call.meta
                .tx_changes_before
                .0
                .iter()
                .chain(call.meta.operations.iter().flat_map(|op| &op.changes.0))
        });
        for change in charges.chain(operations) {
            match change {
                LedgerEntryChange::Created(e) => {
                    inputs.created.insert(e.to_key());
                }
                LedgerEntryChange::State(e) if !inputs.created.contains(&e.to_key()) => {
                    let rows = if matches!(e.data, LedgerEntryData::Ttl(_)) {
                        &mut inputs.ttls
                    } else {
                        &mut inputs.before
                    };
                    rows.entry(e.to_key()).or_insert_with(|| e.clone());
                }
                LedgerEntryChange::Restored(_) => return None,
                _ => {}
            }
        }
        Some(inputs)
    }

    async fn fill(&mut self, client: &Client, calls: &[Call<'_>], seq: u32) -> Result<bool> {
        let keys = calls
            .iter()
            .flat_map(|call| {
                call.footprint
                    .read_only
                    .iter()
                    .chain(&call.footprint.read_write)
            })
            .filter(|k| !self.created.contains(k))
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        for batch in keys.chunks(200) {
            let current = entries(client, batch).await?;
            for row in current["entries"]
                .as_array()
                .ok_or("missing ledger entries")?
            {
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
        Ok(true)
    }

    fn seed(mut self, local: &StellarEnv) -> Result<bool> {
        for (key, entry) in self.before {
            if matches!(key, LedgerKey::ContractData(_)) {
                let ttl_key = LedgerKey::Ttl(stellar_colibri::ledger::keys::ttl(&key)?);
                if let Some(ttl) = self.ttls.remove(&ttl_key) {
                    local.put_entry_with_ttl(entry, ttl)?;
                    continue;
                }
                if !self.until.contains_key(&key) {
                    return Ok(false);
                }
            }
            local.put_entry(entry, self.until.get(&key).copied())?;
        }
        // A TTL without its contract entry cannot be reconstructed.
        Ok(self.ttls.is_empty())
    }
}

async fn replay(
    client: &Client,
    preset: NetworkPreset,
    settings: &Settings,
    ledger: &LedgerCloseMetaV2,
    calls: &[Call<'_>],
) -> Result<bool> {
    let h = &ledger.ledger_header.header;
    let Some(mut inputs) = Inputs::original(calls) else {
        return Ok(false);
    };
    // A previous transaction outside the group would be needed to recreate these inputs.
    if inputs
        .before
        .values()
        .chain(inputs.ttls.values())
        .any(|e| e.last_modified_ledger_seq >= h.ledger_seq)
        || !inputs.fill(client, calls, h.ledger_seq).await?
    {
        return Ok(false);
    }
    let local = StellarEnv::with_config(EnvConfig {
        preset: Some(preset),
        mode: CloseMode::Manual,
        passphrase: client.network().passphrase().into(),
        sequence: h.ledger_seq - 1,
        timestamp: h.scp_value.close_time.0 - 1,
        close_seconds: 1,
        ..Default::default()
    })?;
    local.load_settings(&settings.data)?;
    if !inputs.seed(&local)? {
        return Ok(false);
    }
    for call in calls {
        assert_eq!(
            local.submit(call.signed.clone())?,
            Admission::Pending(call.record.result.transaction_hash.0),
            "confirmed transaction rejected"
        );
    }
    let receipts = local.close_ledger()?;
    assert_eq!(receipts.len(), calls.len(), "incomplete fee payer group");
    for (call, receipt) in calls.iter().zip(receipts) {
        compare_receipt(call, receipt, h.ledger_seq);
    }
    Ok(true)
}

fn compare_receipt(call: &Call<'_>, receipt: Receipt, seq: u32) {
    let (method, record, meta) = (&call.method, call.record, call.meta);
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
    assert_eq!(
        actual.tx_changes_before, meta.tx_changes_before,
        "{method} source changes"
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
        seq,
        counters.len(),
        counters["cpu_insn"],
        counters["mem_byte"],
        receipt.result.fee_charged
    );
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
    let mut envelopes = BTreeMap::new();
    for tx in phase
        .execution_stages
        .iter()
        .flat_map(|s| s.0.iter())
        .flat_map(|c| c.0.iter())
    {
        if asset_call(tx).is_some() {
            envelopes.insert(tx.hash(client.network().network_id())?, tx);
        }
    }
    // Include *every* transaction that charged the same payer, even across phases.
    // A group containing a classic or unsupported call cannot be replayed in isolation.
    let mut groups: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for record in &ledger.tx_processing {
        if let Some(payer) = fee_payer(record) {
            groups.entry(payer).or_default().push(record);
        }
    }
    for record in &ledger.tx_processing {
        let Some(group) = fee_payer(record).and_then(|p| groups.remove(p)) else {
            continue;
        };
        let calls = group
            .into_iter()
            .map(|r| {
                let envelope = envelopes.get(&r.result.transaction_hash.0)?;
                Call::new(envelope, r)
            })
            .collect::<Option<Vec<_>>>();
        if let Some(calls) = calls
            && replay(client, preset, settings, ledger, &calls).await?
        {
            return Ok(true);
        }
    }
    Ok(false)
}
