use super::*;
use stellar_colibri::{
    processes::SimulationStateChange,
    xdr::{
        Hash, LedgerEntry, LedgerEntryChange, LedgerEntryChanges, LedgerEntryData, LedgerKey,
        TransactionMeta, TtlEntry,
    },
};

fn ttl(entry: &LedgerEntry) -> Option<&TtlEntry> {
    match &entry.data {
        LedgerEntryData::Ttl(t) => Some(t),
        _ => None,
    }
}
#[derive(Default, Copy, Clone)]
struct Location {
    phase: Option<&'static str>,
    index: Option<usize>,
}
struct Changes<'a> {
    recorder: &'a ExecutionRecorder,
    baselines: BTreeMap<Hash, u32>,
    summary: LedgerChangesEvidence,
    items: Vec<Value>,
}
impl Changes<'_> {
    fn update_ttl(&mut self, before: Option<u32>, after: Option<u32>) {
        if let Some(end) = after {
            match before {
                None => self.summary.ttl_unknown += 1,
                Some(start) if end > start => self.summary.ttl_extended += 1,
                _ => {}
            }
        }
    }
    fn change(
        &mut self,
        kind: &str,
        location: Location,
        entry: &dyn Fn() -> Value,
        before: Option<u32>,
        after: Option<u32>,
    ) {
        match kind {
            "created" => self.summary.created += 1,
            "updated" => {
                self.summary.updated += 1;
                self.update_ttl(before, after);
            }
            "removed" => self.summary.removed += 1,
            _ => self.summary.restored += 1,
        }
        if self.recorder.options().detailed()
            && self.items.len() < self.recorder.options().limits.entries
        {
            let mut item = json!({"kind":kind,"entry":entry()});
            if let Some(phase) = location.phase {
                item["phase"] = phase.into();
            }
            if let Some(i) = location.index {
                item["operationIndex"] = i.into();
            }
            if let Some(n) = before {
                item["ttlBefore"] = n.into();
            }
            if let Some(n) = after {
                item["ttlAfter"] = n.into();
            }
            self.items.push(item);
        }
    }
    fn group(&mut self, changes: &LedgerEntryChanges, phase: &'static str, index: Option<usize>) {
        use LedgerEntryChange::*;
        let location = Location {
            phase: Some(phase),
            index,
        };
        for change in changes.iter() {
            let (kind, e) = match change {
                State(e) => {
                    if let Some(t) = ttl(e) {
                        self.baselines
                            .insert(t.key_hash.clone(), t.live_until_ledger_seq);
                    }
                    continue;
                }
                Removed(key) => {
                    let before = if let LedgerKey::Ttl(t) = key {
                        self.baselines.remove(&t.key_hash)
                    } else {
                        None
                    };
                    self.change("removed", location, &|| json!(key), before, None);
                    continue;
                }
                Created(e) => ("created", e),
                Updated(e) => ("updated", e),
                Restored(e) => ("restored", e),
            };
            let value = ttl(e);
            let before = value.and_then(|t| {
                self.baselines
                    .insert(t.key_hash.clone(), t.live_until_ledger_seq)
            });
            self.change(
                kind,
                location,
                &|| json!(e),
                before,
                value.map(|t| t.live_until_ledger_seq),
            );
        }
    }
    fn add_simulated(&mut self, item: &SimulationStateChange) {
        let location = Location::default();
        if let Some(entry) = &item.after {
            let kind = if item.before.is_some() {
                "updated"
            } else {
                "created"
            };
            self.change(
                kind,
                location,
                &|| json!(entry),
                item.before
                    .as_ref()
                    .and_then(ttl)
                    .map(|t| t.live_until_ledger_seq),
                ttl(entry).map(|t| t.live_until_ledger_seq),
            );
        } else if let Some(entry) = &item.before {
            self.change(
                "removed",
                location,
                &|| json!(entry),
                ttl(entry).map(|t| t.live_until_ledger_seq),
                None,
            );
        }
    }
    fn finish(mut self) -> LedgerChangesEvidence {
        if self.recorder.options().detailed() {
            self.summary.items = self.recorder.safe(&Value::Array(self.items));
        }
        self.summary
    }
}
impl ExecutionRecorder {
    fn changes(&self) -> Option<Changes<'_>> {
        self.options().profiling.resources.then(|| Changes {
            recorder: self,
            baselines: Default::default(),
            summary: Default::default(),
            items: vec![],
        })
    }
    /// Summarize predicted ledger entry and TTL changes from the simulator.
    pub fn simulation_changes(
        &self,
        records: &[SimulationStateChange],
    ) -> Option<LedgerChangesEvidence> {
        let mut result = self.changes()?;
        for item in records {
            result.add_simulated(item);
        }
        Some(result.finish())
    }
    /// The same TTL key may be updated across several phases of a transaction.
    /// Keep one baseline until a removal, in ledger order.
    pub fn confirmed_changes(&self, meta: &TransactionMeta) -> Option<LedgerChangesEvidence> {
        let mut result = self.changes()?;
        let (before, after) = match meta {
            TransactionMeta::V0(_) => (None, None),
            TransactionMeta::V1(v) => (Some(&v.tx_changes), None),
            TransactionMeta::V2(v) => (Some(&v.tx_changes_before), Some(&v.tx_changes_after)),
            TransactionMeta::V3(v) => (Some(&v.tx_changes_before), Some(&v.tx_changes_after)),
            TransactionMeta::V4(v) => (Some(&v.tx_changes_before), Some(&v.tx_changes_after)),
        };
        if let Some(b) = before {
            result.group(b, "before", None);
        }
        for (i, o) in classic_ops(meta).iter().enumerate() {
            result.group(&o.changes, "operation", Some(i));
        }
        if let TransactionMeta::V4(v) = meta {
            for (i, o) in v.operations.iter().enumerate() {
                result.group(&o.changes, "operation", Some(i));
            }
        }
        if let Some(a) = after {
            result.group(a, "after", None);
        }
        Some(result.finish())
    }
}
fn classic_ops(meta: &TransactionMeta) -> &[stellar_colibri::xdr::OperationMeta] {
    match meta {
        TransactionMeta::V0(v) => v,
        TransactionMeta::V1(v) => &v.operations,
        TransactionMeta::V2(v) => &v.operations,
        TransactionMeta::V3(v) => &v.operations,
        TransactionMeta::V4(_) => &[],
    }
}
