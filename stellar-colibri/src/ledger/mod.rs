//! Read classic and Soroban ledger entries with canonical XDR keys,
//! observed ledger numbers and typed values.
use crate::{Client, NetworkConfig, Result, RpcClient, error::codes::*, wire, xdr::*};
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeMap;

mod entry;
mod executable;
pub mod keys;
pub use entry::*;
pub use executable::*;

/// Typed single and batched ledger reads over a shared RPC transport.
#[derive(Clone)]
pub struct LedgerEntries {
    rpc: RpcClient,
}
/// Results in caller order, including missing keys, plus the observed ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryResult {
    /// One optional result for each requested position.
    pub entries: Vec<Option<Entry>>,
    /// Server’s latest ledger, or zero for an empty local request.
    pub latest_ledger: u32,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawResponse {
    latest_ledger: u32,
    entries: Option<Vec<RawEntry>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEntry {
    key: String,
    xdr: String,
    last_modified_ledger_seq: Option<u32>,
    live_until_ledger_seq: Option<u32>,
}
impl RawEntry {
    fn decode(self, latest_ledger: u32) -> Result<Entry> {
        let key = wire::from_base64(self.key)?;
        let value = wire::from_base64(self.xdr)?;
        Entry::decode(
            key,
            value,
            Observation {
                observed_at_ledger: latest_ledger,
                last_modified_ledger_seq: self.last_modified_ledger_seq,
                live_until_ledger_seq: self.live_until_ledger_seq,
            },
        )
    }
}
impl Client {
    /// Reuse this client’s RPC connection for ledger lookups.
    pub fn ledger_entries(&self) -> LedgerEntries {
        LedgerEntries::from_rpc(self.rpc().clone())
    }
}
impl LedgerEntries {
    /// Create a ledger reader from a configuration with an RPC URL.
    pub fn new(network: &NetworkConfig) -> Result<Self> {
        if network.rpc_url().is_none() {
            return Err(LDE_001.failure());
        }
        RpcClient::new(network).map(Self::from_rpc)
    }
    /// Bind the reader to an existing transport or replay client.
    pub fn from_rpc(rpc: RpcClient) -> Self {
        Self { rpc }
    }
    /// Borrow the underlying RPC client.
    pub fn rpc(&self) -> &RpcClient {
        &self.rpc
    }
    /// Query in the given order. A missing key yields None in its original
    /// position. Repeated keys are transmitted once.
    pub async fn query_many(&self, keys: &[LedgerKey]) -> Result<QueryResult> {
        if keys.is_empty() {
            return Ok(QueryResult {
                entries: vec![],
                latest_ledger: 0,
            });
        }
        let encoded = encode_keys(keys)?;
        let raw: RawResponse = self
            .rpc
            .call("getLedgerEntries", json!({"keys":encoded}))
            .await?;
        order_entries(keys, raw)
    }
    /// Read heterogeneous keys, restoring both duplicates and absent positions.
    pub async fn get_many(&self, keys: &[LedgerKey]) -> Result<Vec<Option<Entry>>> {
        self.query_many(keys).await.map(|r| r.entries)
    }
    /// Read a typed key and distinguish a missing entry from an RPC failure.
    pub async fn get<K: TypedLedgerKey>(&self, key: K) -> Result<Option<Entry<K::Value>>> {
        self.get_many(&[key.into()]).await.and_then(|mut entries| {
            entries
                .pop()
                .flatten()
                .map(|e| e.try_map(K::extract))
                .transpose()
        })
    }
    /// Read a typed key or return `LDE_009` with the missing key.
    pub async fn require<K: TypedLedgerKey>(&self, key: K) -> Result<Entry<K::Value>> {
        let key = key.into();
        self.get(key.clone())
            .await
            .and_then(|maybe| {
                maybe.ok_or_else(|| {
                    LDE_009.data(json!({"key":wire::soft_xdr(||wire::base64(&key))}))
                })
            })
            .and_then(|entry| entry.try_map(K::extract))
    }
    /// Require the current account entry, including sequence and balance.
    pub async fn account(&self, id: &AccountId) -> Result<Entry<AccountEntry>> {
        self.require(keys::account(id)).await
    }
    /// Require a specific holding on a trustor account.
    pub async fn trustline(
        &self,
        id: &AccountId,
        asset: TrustLineAsset,
    ) -> Result<Entry<TrustLineEntry>> {
        self.require(keys::trustline(id, asset)).await
    }
    /// Require an offer owned by the specified seller.
    pub async fn offer(&self, id: &AccountId, offer_id: i64) -> Result<Entry<OfferEntry>> {
        self.require(keys::offer(id, offer_id)?).await
    }
    /// Require a named account data entry.
    pub async fn data(&self, id: &AccountId, name: impl AsRef<[u8]>) -> Result<Entry<DataEntry>> {
        self.require(keys::data(id, name)?).await
    }
    /// Require an outstanding claimable balance by ID.
    pub async fn claimable_balance(
        &self,
        id: &ClaimableBalanceId,
    ) -> Result<Entry<ClaimableBalanceEntry>> {
        self.require(keys::claimable_balance(id)).await
    }
    /// Require pool state by its pool ID.
    pub async fn liquidity_pool(&self, id: &PoolId) -> Result<Entry<LiquidityPoolEntry>> {
        self.require(keys::liquidity_pool(id)).await
    }
    /// Require a storage entry with matching contract, key and durability.
    pub async fn contract_data(
        &self,
        id: &ContractId,
        key: ScVal,
        durability: ContractDataDurability,
    ) -> Result<Entry<ContractDataEntry>> {
        self.require(keys::contract_data(id, key, durability)).await
    }
    /// Read and validate the persistent contract instance.
    pub async fn contract_instance(&self, id: &ContractId) -> Result<Entry<ContractDataEntry>> {
        let entry = self.require(keys::contract_instance(id)).await?;
        entry.instance()?;
        Ok(entry)
    }
    /// Require the Wasm ledger entry at a content hash.
    pub async fn contract_code(&self, hash: Hash) -> Result<Entry<ContractCodeEntry>> {
        self.require(keys::contract_code(hash)).await
    }
    /// Require a configuration setting by its protocol identifier.
    pub async fn config_setting(&self, id: ConfigSettingId) -> Result<Entry<ConfigSettingEntry>> {
        self.require(keys::config_setting(id)).await
    }
}

fn encode_keys(keys: &[LedgerKey]) -> Result<Vec<String>> {
    let mut seen = std::collections::BTreeSet::new();
    let mut result = Vec::with_capacity(keys.len());
    for key in keys {
        if matches!(key, LedgerKey::Ttl(_)) {
            return Err(LDE_012.data(json!({"kind":"ttl"})));
        }
        if seen.insert(key) {
            result.push(wire::base64(key)?);
        }
    }
    Ok(result)
}
fn order_entries(keys: &[LedgerKey], raw: RawResponse) -> Result<QueryResult> {
    let latest_ledger = raw.latest_ledger;
    let mut entries = BTreeMap::new();
    for data in raw.entries.unwrap_or_default() {
        let entry = data.decode(latest_ledger)?;
        if !keys.contains(&entry.key) || entries.insert(entry.key.clone(), entry).is_some() {
            return Err(LDE_010.error("Unexpected or repeated key in ledger response"));
        }
    }
    Ok(QueryResult {
        entries: keys.iter().map(|key| entries.get(key).cloned()).collect(),
        latest_ledger,
    })
}
