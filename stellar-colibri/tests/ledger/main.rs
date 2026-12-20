#[path = "../support/mod.rs"]
mod support;
use serde_json::{Value, json};
use stellar_colibri::{
    ErrorCode, LedgerEntries, NetworkConfig,
    error::codes::*,
    ledger::*,
    strkey::{Sha256Hash, account_id},
    values::{self, Parsed},
    wire,
    xdr::*,
};
use support::{Rpc, account, batch, code, contract_data, instance, raw};
fn id() -> AccountId {
    account_id([1; 32])
}
fn contract() -> ContractId {
    ContractId(Hash([2; 32]))
}
fn pool() -> PoolId {
    PoolId(Hash([3; 32]))
}
fn balance() -> ClaimableBalanceId {
    ClaimableBalanceId::ClaimableBalanceIdTypeV0(Hash([4; 32]))
}
fn usd() -> TrustLineAsset {
    TrustLineAsset::CreditAlphanum4(AlphaNum4 {
        asset_code: AssetCode4([85, 83, 68, 0]),
        issuer: account_id([8; 32]),
    })
}
fn oracle(name: &str) -> String {
    let v: Value = serde_json::from_str(include_str!("keys.json")).unwrap();
    v[name].as_str().unwrap().into()
}
fn read(replies: impl IntoIterator<Item = Value>) -> LedgerEntries {
    LedgerEntries::from_rpc(Rpc::new(replies).rpc())
}
fn encoded(key: impl Into<LedgerKey>) -> String {
    wire::base64(&key.into()).unwrap()
}
fn deep_key() -> LedgerKey {
    let mut key = ScVal::Void;
    for _ in 0..50 {
        key = values::vector(vec![key]).unwrap();
    }
    keys::contract_data(&contract(), key, ContractDataDurability::Temporary).into()
}
mod builders;
mod entries;
mod executables;
