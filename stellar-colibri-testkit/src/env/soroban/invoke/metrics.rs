//! Deterministic counters emitted by the protocol 30 host and ledger adapter.
use super::*;

#[derive(Default)]
struct Io {
    entries: u64,
    key: u64,
    data: u64,
    code: u64,
}

#[derive(Default)]
pub(super) struct Usage {
    read: Io,
    write: Io,
    max: Io,
    cpu: u64,
    mem: u64,
    events: u64,
    event_bytes: u64,
    max_event: u64,
}

impl Usage {
    fn count(max: &mut Io, counters: &mut Io, key: &LedgerKey, size: u64) -> u64 {
        let key_len = bytes(key).len() as u64;
        max.key = max.key.max(key_len);
        if matches!(key, LedgerKey::ContractCode(_)) {
            counters.code += size;
            max.code = max.code.max(size);
        } else {
            counters.data += size;
            max.data = max.data.max(size);
        }
        key_len
    }

    pub(super) fn read(&mut self, key: &LedgerKey, size: u64, disk: bool) {
        self.read.entries += 1;
        if disk {
            self.read.key += Self::count(&mut self.max, &mut self.read, key, size);
        }
    }

    pub(super) fn write(&mut self, key: &LedgerKey, size: u64) {
        self.write.entries += 1;
        // Core v30 updates the maximum key width on writes but leaves write_key_byte at zero.
        Self::count(&mut self.max, &mut self.write, key, size);
    }

    pub(super) fn compute(&mut self, cpu: u64, memory: u64) {
        self.cpu = cpu;
        self.mem = memory;
    }

    pub(super) fn events(&mut self, encoded: &[Vec<u8>], size: usize) {
        self.events = encoded.len() as u64;
        self.event_bytes = size as u64;
        self.max_event = encoded.iter().map(Vec::len).max().unwrap_or(0) as u64;
    }

    pub(super) fn append(self, out: &mut Vec<DiagnosticEvent>, success: bool) {
        // Wall-clock duration varies between machines and has no bearing on fees.
        let pairs = [
            ("read_entry", self.read.entries),
            ("write_entry", self.write.entries),
            ("ledger_read_byte", self.read.data + self.read.code),
            ("ledger_write_byte", self.write.data + self.write.code),
            ("read_key_byte", self.read.key),
            ("write_key_byte", self.write.key),
            ("read_data_byte", self.read.data),
            ("write_data_byte", self.write.data),
            ("read_code_byte", self.read.code),
            ("write_code_byte", self.write.code),
            ("emit_event", self.events),
            ("emit_event_byte", self.event_bytes),
            ("cpu_insn", self.cpu),
            ("mem_byte", self.mem),
            ("max_rw_key_byte", self.max.key),
            ("max_rw_data_byte", self.max.data),
            ("max_rw_code_byte", self.max.code),
            ("max_emit_event_byte", self.max_event),
        ];
        let symbol = |s: &str| ScVal::Symbol(ScSymbol(s.try_into().expect("metric name")));
        out.extend(pairs.into_iter().map(|(name, value)| DiagnosticEvent {
            in_successful_contract_call: success,
            event: ContractEvent {
                type_: ContractEventType::Diagnostic,
                body: ContractEventBody::V0(ContractEventV0 {
                    topics: list(vec![symbol("core_metrics"), symbol(name)]),
                    data: ScVal::U64(value),
                }),
                ..Default::default()
            },
        }));
    }
}
