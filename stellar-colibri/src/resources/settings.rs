use super::*;
use crate::ledger::QueryResult;

/// Per-transaction Soroban limits reported by the network.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceLimits {
    /// Maximum CPU instructions.
    pub instructions: u64,
    /// Maximum bytes read from disk.
    pub disk_read_bytes: u32,
    /// Maximum bytes written to the ledger.
    pub write_bytes: u32,
    /// Memory allowance in bytes.
    pub memory_bytes: u32,
    /// Maximum number of entries in the transaction footprint.
    pub footprint_entries: u32,
}
/// Rates in stroops for the resources supported by the padding calculator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeeRates {
    /// Fee per 10,000 CPU instructions.
    pub per_instruction_increment: u64,
    /// Fee per 1,024 bytes read from disk.
    pub per_disk_read_kb: u64,
    /// Fee per 1,024 bytes written.
    pub per_write_kb: u64,
}
/// Network limits and rates with the identity and ledger at which they were observed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkResourceSettings {
    /// Network for which the settings are valid.
    pub network_passphrase: String,
    /// Protocol version active at observation.
    pub protocol_version: u32,
    /// Latest ledger returned with the configuration entries.
    pub latest_ledger: u32,
    /// Applicable per-transaction limits.
    pub limits: ResourceLimits,
    /// Rates used when pricing additional resources.
    pub fees: FeeRates,
}
fn non_negative(value: i64) -> Result<u64> {
    value
        .try_into()
        .map_err(|_| RES_006.error("Negative network limit or fee rate"))
}
fn settings(
    data: QueryResult,
    network: crate::rpc::NetworkInfo,
) -> Result<NetworkResourceSettings> {
    use ConfigSettingEntry::*;
    if network.protocol_version < 23 {
        return Err(RES_006.error("Resource settings require protocol 23 or later"));
    }
    let mut settings = data.entries.into_iter().map(|v| v.map(|e| e.value));
    let Some(Some(LedgerEntryData::ConfigSetting(ContractComputeV0(c)))) = settings.next() else {
        return Err(RES_006.error("Missing compute settings"));
    };
    let Some(Some(LedgerEntryData::ConfigSetting(ContractLedgerCostV0(l)))) = settings.next()
    else {
        return Err(RES_006.error("Missing ledger settings"));
    };
    let Some(Some(LedgerEntryData::ConfigSetting(ContractLedgerCostExtV0(e)))) = settings.next()
    else {
        return Err(RES_006.error("Missing extended ledger settings"));
    };
    Ok(NetworkResourceSettings {
        network_passphrase: network.passphrase,
        latest_ledger: data.latest_ledger,
        protocol_version: network.protocol_version,
        limits: ResourceLimits {
            instructions: non_negative(c.tx_max_instructions)?,
            disk_read_bytes: l.tx_max_disk_read_bytes,
            write_bytes: l.tx_max_write_bytes,
            memory_bytes: c.tx_memory_limit,
            footprint_entries: e.tx_max_footprint_entries,
        },
        fees: FeeRates {
            per_instruction_increment: non_negative(c.fee_rate_per_instructions_increment)?,
            per_disk_read_kb: non_negative(l.fee_disk_read1_kb)?,
            per_write_kb: non_negative(e.fee_write1_kb)?,
        },
    })
}
/// Read protocol identity and three settings in parallel, without submitting a transaction.
pub async fn get_network_resource_settings(rpc: &RpcClient) -> Result<NetworkResourceSettings> {
    use ConfigSettingId::*;
    let ids = [
        ContractComputeV0,
        ContractLedgerCostV0,
        ContractLedgerCostExtV0,
    ];
    let keys = ids.map(|id| keys::config_setting(id).into());
    let db = LedgerEntries::from_rpc(rpc.clone());
    let (network, data) = tokio::join!(biased;rpc.network(),db.query_many(&keys));
    settings(
        data.map_err(|e| RES_006.caused_by(e))?,
        network.map_err(|e| RES_006.caused_by(e))?,
    )
}
