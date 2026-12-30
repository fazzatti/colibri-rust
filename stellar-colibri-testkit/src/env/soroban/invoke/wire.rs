//! The local ABI between the simulator and the enforcing Soroban host.
//! Keep ledger entries, auth, contract code and events as lossless XDR bytes.
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(crate) struct Ledger {
    pub protocol_version: u32,
    pub sequence_number: u32,
    pub timestamp: u64,
    pub network_id: [u8; 32],
    pub base_reserve: u32,
    pub min_temp_entry_ttl: u32,
    pub min_persistent_entry_ttl: u32,
    pub max_entry_ttl: u32,
}

// Both the recording and enforcing host use this lossless ledger context.
use soroban_env_host::LedgerInfo;

impl From<LedgerInfo> for Ledger {
    fn from(v: LedgerInfo) -> Self {
        Ledger {
            protocol_version: v.protocol_version,
            sequence_number: v.sequence_number,
            timestamp: v.timestamp,
            network_id: v.network_id,
            base_reserve: v.base_reserve,
            min_temp_entry_ttl: v.min_temp_entry_ttl,
            min_persistent_entry_ttl: v.min_persistent_entry_ttl,
            max_entry_ttl: v.max_entry_ttl,
        }
    }
}

impl From<Ledger> for LedgerInfo {
    fn from(v: Ledger) -> Self {
        LedgerInfo {
            protocol_version: v.protocol_version,
            sequence_number: v.sequence_number,
            timestamp: v.timestamp,
            network_id: v.network_id,
            base_reserve: v.base_reserve,
            min_temp_entry_ttl: v.min_temp_entry_ttl,
            min_persistent_entry_ttl: v.min_persistent_entry_ttl,
            max_entry_ttl: v.max_entry_ttl,
        }
    }
}

pub(crate) type Entry = (Option<Vec<u8>>, Option<(u32, u32)>);

#[derive(Serialize, Deserialize)]
pub(crate) struct Call {
    pub ledger: Ledger,
    pub instructions: u32,
    pub memory: u32,
    pub cpu_costs: Vec<u8>,
    pub memory_costs: Vec<u8>,
    pub function: Vec<u8>,
    pub resources: Vec<u8>,
    pub restored: Vec<u32>,
    pub source: Vec<u8>,
    pub auth: Vec<Vec<u8>>,
    pub entries: Vec<Entry>,
    pub seed: [u8; 32],
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Change {
    pub read_only: bool,
    pub encoded_key: Vec<u8>,
    pub encoded_new_value: Option<Vec<u8>>,
    pub live_until: Option<u32>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Rent {
    pub is_persistent: bool,
    pub is_code_entry: bool,
    pub old_size_bytes: u32,
    pub new_size_bytes: u32,
    pub old_live_until_ledger: u32,
    pub new_live_until_ledger: u32,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Applied {
    pub value: Vec<u8>,
    pub events: Vec<Vec<u8>>,
    pub changes: Vec<Change>,
    pub rent: Vec<Rent>,
}

#[derive(Serialize, Deserialize, Debug)]
pub(crate) enum Failure {
    Budget,
    Trapped,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Reply {
    pub cpu: u64,
    pub memory: u64,
    pub diagnostics: Vec<Vec<u8>>,
    pub result: Result<Applied, Failure>,
}
