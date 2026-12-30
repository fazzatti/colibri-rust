use super::*;
use OperationResultTr as R;
use TransactionResultResult as Tr;
use ledger::{expirable, temporary, ttl_key};
use soroban_env_host::{LedgerInfo, budget::Budget, e2e_invoke as host, fees};
use soroban_simulation::{NetworkConfig, simulation as sim};
use tx::{Execution, OpResult, bad};

mod invoke;
mod preview;
mod ttl;

impl Book {
    pub fn settings(&self) -> NetworkConfig {
        NetworkConfig::load_from_snapshot(self).expect("validated network settings")
    }
    fn info(&self, network_id: [u8; 32], net: &NetworkConfig) -> LedgerInfo {
        let mut info = LedgerInfo {
            protocol_version: self.header.ledger_version,
            sequence_number: self.seq(),
            timestamp: self.now(),
            network_id,
            base_reserve: self.header.base_reserve,
            ..Default::default()
        };
        net.fill_config_fields_in_ledger_info(&mut info);
        info
    }
    fn fits(&self, entry: &LedgerEntry, size: u32) -> bool {
        use ConfigSettingEntry as C;
        use ConfigSettingId as I;
        match &entry.data {
            LedgerEntryData::ContractCode(c) => {
                matches!(self.setting(I::ContractMaxSizeBytes),Some(C::ContractMaxSizeBytes(n)) if c.code.len()<=*n as usize)
            }
            LedgerEntryData::ContractData(_) => {
                matches!(self.setting(I::ContractDataEntrySizeBytes),Some(C::ContractDataEntrySizeBytes(n)) if size<=*n)
            }
            _ => true,
        }
    }
    fn rent_size(&self, meter: &Budget, entry: &LedgerEntry, size: u32) -> Option<u32> {
        host::entry_size_for_rent(meter, entry, size)
            .ok()
            .filter(|_| self.fits(entry, size))
    }
    fn accepts(&self, r: &fees::TransactionResources, footprint: &LedgerFootprint) -> bool {
        ConfigSettingId::VARIANTS
            .into_iter()
            .filter_map(|id| self.setting(id))
            .all(|c| match c {
                ConfigSettingEntry::ContractLedgerCostExtV0(l) => {
                    footprint.read_write.len() + footprint.read_only.len()
                        <= l.tx_max_footprint_entries as usize
                }
                ConfigSettingEntry::ContractLedgerCostV0(l) => {
                    r.disk_read_bytes <= l.tx_max_disk_read_bytes
                        && r.write_bytes <= l.tx_max_write_bytes
                        && r.write_entries <= l.tx_max_write_ledger_entries
                        && r.disk_read_entries <= l.tx_max_disk_read_entries
                }
                ConfigSettingEntry::ContractEventsV0(v) => {
                    r.contract_events_size_bytes <= v.tx_max_contract_events_size_bytes
                }
                ConfigSettingEntry::ContractBandwidthV0(v) => {
                    r.transaction_size_bytes <= v.tx_max_size_bytes
                }
                ConfigSettingEntry::ContractDataKeySizeBytes(max) => keys(footprint).all(|k| {
                    !matches!(k, LedgerKey::ContractData(_)) || bytes(k).len() <= *max as usize
                }),
                _ => true,
            })
    }
}
fn restored(d: &SorobanTransactionData) -> &[u32] {
    match &d.ext {
        SorobanTransactionDataExt::V0 => &[],
        SorobanTransactionDataExt::V1(v) => &v.archived_soroban_entries,
    }
}
fn keys(f: &LedgerFootprint) -> impl Iterator<Item = &LedgerKey> {
    f.read_only.iter().chain(f.read_write.iter())
}
pub(crate) fn charges(
    d: &SorobanTransactionData,
    tx: &Transaction,
    size: u32,
    events: u32,
) -> fees::TransactionResources {
    let r = &d.resources;
    let f = &r.footprint;
    let restore = matches!(tx.operations[0].body, OperationBody::RestoreFootprint(_));
    let reads = if restore {
        f.read_write.len()
    } else {
        keys(f).filter(|k| !expirable(k)).count() + restored(d).len()
    };
    fees::TransactionResources {
        instructions: r.instructions,
        disk_read_entries: reads as u32,
        write_entries: f.read_write.len() as u32,
        disk_read_bytes: r.disk_read_bytes,
        write_bytes: r.write_bytes,
        contract_events_size_bytes: events,
        transaction_size_bytes: size,
    }
}
pub(crate) fn fixed_fee(b: &Book, d: &SorobanTransactionData, tx: &Transaction, size: u32) -> i64 {
    fees::compute_transaction_resource_fee(
        &charges(d, tx, size, 0),
        &b.settings().fee_configuration,
    )
    .0
}
fn valid_footprint(d: &SorobanTransactionData) -> bool {
    let f = &d.resources.footprint;
    let mut seen = std::collections::BTreeSet::new();
    let mut last = None;
    for i in restored(d) {
        let Some(k) = f.read_write.get(*i as usize) else {
            return false;
        };
        if !expirable(k) || temporary(k) || last >= Some(*i) {
            return false;
        }
        last = Some(*i);
    }
    keys(f).all(|k| {
        seen.insert(k)
            && matches!(
                k,
                LedgerKey::Account(_)
                    | LedgerKey::Trustline(_)
                    | LedgerKey::ContractCode(_)
                    | LedgerKey::ContractData(_)
            )
    })
}
// An InvokeHostFunction source must be an ordinary account. Other Soroban
// operations do not share the memo and muxed-source restriction.
fn valid_source(tx: &Transaction, op: &Operation) -> bool {
    if !matches!(op.body, OperationBody::InvokeHostFunction(_)) {
        return true;
    }
    tx.memo == Memo::None
        && !matches!(tx.source_account, MuxedAccount::MuxedEd25519(_))
        && !matches!(op.source_account, Some(MuxedAccount::MuxedEd25519(_)))
}

pub(crate) fn validate(b: &Book, tx: &Transaction, size: u32) -> Result<(), Tr> {
    let smart = tx.operations.iter().any(tx::smart);
    let TransactionExt::V1(d) = &tx.ext else {
        return if smart {
            Err(Tr::TxSorobanInvalid)
        } else {
            Ok(())
        };
    };
    if !smart
        || tx.operations.len() != 1
        || !valid_source(tx, &tx.operations[0])
        || !valid_footprint(d)
    {
        return Err(Tr::TxSorobanInvalid);
    }
    let net = b.settings();
    let r = charges(d, tx, size, 0);
    if i64::from(r.instructions) > net.tx_max_instructions || !b.accepts(&r, &d.resources.footprint)
    {
        return Err(Tr::TxSorobanInvalid);
    }
    if d.resource_fee < fees::compute_transaction_resource_fee(&r, &net.fee_configuration).0 {
        return Err(Tr::TxSorobanInvalid);
    }
    Ok(())
}

pub(crate) fn budget(net: &NetworkConfig, cpu: u32) -> Result<Budget, soroban_env_host::HostError> {
    Budget::try_from_configs(
        cpu.into(),
        net.tx_memory_limit.into(),
        net.cpu_cost_params.clone(),
        net.memory_cost_params.clone(),
    )
}
// The only fallible inputs to Budget construction are the cost tables.
// Both are checked on settings changes and snapshot import.
fn meter(net: &NetworkConfig, cpu: u32) -> Budget {
    budget(net, cpu).expect("validated network cost tables")
}
impl Execution {
    fn bill(
        &mut self,
        d: &SorobanTransactionData,
        net: &NetworkConfig,
        rent: &[fees::LedgerEntryRentChange],
        events: u32,
    ) -> bool {
        let r = charges(d, &self.tx, 0, events);
        let (_, event_fee) = fees::compute_transaction_resource_fee(&r, &net.fee_configuration);
        let rent = fees::compute_rent_fee(rent, &net.rent_fee_configuration, self.book.seq());
        self.costs.rent_fee_charged = rent;
        self.costs.total_refundable_resource_fee_charged = rent.saturating_add(event_fee);
        self.costs
            .total_non_refundable_resource_fee_charged
            .saturating_add(self.costs.total_refundable_resource_fee_charged)
            <= d.resource_fee
    }
}
pub(crate) fn execute(x: &mut Execution, id: &AccountId, op: &OperationBody) -> OpResult {
    let TransactionExt::V1(d) = x.tx.ext.clone() else {
        return Err(Box::new(OperationResult::OpNotSupported));
    };
    let net = x.book.settings();
    match op {
        OperationBody::InvokeHostFunction(o) => invoke::run(x, id, &d, &net, o)
            .map(R::InvokeHostFunction)
            .map_err(|e| bad(R::InvokeHostFunction(e))),
        OperationBody::ExtendFootprintTtl(o) => ttl::extend(x, &d, &net, o.extend_to),
        _ => ttl::restore(x, &d, &net),
    }
}
