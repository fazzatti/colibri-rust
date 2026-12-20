//! Typed builders and fallible adapters for user-supplied IDs.
use crate::{Result, error::codes::*, hash, strkey::Sha256Hash, wire, xdr::*};

/// Decode a public account identifier for ledger lookup.
pub fn parse_account(id: &str) -> Result<AccountId> {
    id.parse().map_err(|e| LDE_002.caused_by(e))
}
/// Decode a contract identifier for storage or instance lookup.
pub fn parse_contract(id: &str) -> Result<ContractId> {
    id.parse().map_err(|e| LDE_003.caused_by(e))
}
/// Decode a claimable balance identifier.
pub fn parse_balance(id: &str) -> Result<ClaimableBalanceId> {
    id.parse().map_err(|e| LDE_004.caused_by(e))
}
/// Decode a liquidity pool identifier.
pub fn parse_pool(id: &str) -> Result<PoolId> {
    id.parse().map_err(|e| LDE_005.caused_by(e))
}
/// Parse exactly 32 bytes of hexadecimal hash data.
pub fn parse_hash(text: &str) -> Result<Hash> {
    let mut bytes = [0; 32];
    hex::decode_to_slice(text, &mut bytes)
        .map(|_| Hash(bytes))
        .map_err(|e| LDE_006.caused_by(e))
}
/// Validate a binary 32-byte hash without rehashing it.
pub fn hash_bytes(bytes: &[u8]) -> Result<Hash> {
    bytes.try_into().map(Hash).map_err(|_| LDE_006.failure())
}
/// Resolve an XDR setting name with or without its `configSetting` prefix.
pub fn parse_setting(text: &str) -> Result<ConfigSettingId> {
    let name = text.strip_prefix("configSetting").unwrap_or(text);
    ConfigSettingId::VARIANTS_STR
        .iter()
        .position(|item| *item == name)
        .map(|i| ConfigSettingId::VARIANTS[i])
        .ok_or_else(|| LDE_007.failure())
}
/// Parse a nonnegative decimal offer ID fitting a signed 64-bit integer.
pub fn parse_offer_id(text: &str) -> Result<i64> {
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(LDE_014.failure());
    }
    text.parse().map_err(|e| LDE_014.caused_by(e))
}
/// Key for a native account entry.
pub fn account(id: &AccountId) -> LedgerKeyAccount {
    LedgerKeyAccount {
        account_id: id.clone(),
    }
}
/// Key for an account’s issued asset or pool-share holding.
pub fn trustline(id: &AccountId, asset: TrustLineAsset) -> LedgerKeyTrustLine {
    LedgerKeyTrustLine {
        account_id: id.clone(),
        asset,
    }
}
/// Build an offer key from its seller and validated offer ID.
pub fn offer(id: &AccountId, offer_id: i64) -> Result<LedgerKeyOffer> {
    if offer_id < 0 {
        return Err(LDE_014.failure());
    }
    Ok(LedgerKeyOffer {
        seller_id: id.clone(),
        offer_id,
    })
}
/// Build an account data key and enforce the XDR name length.
pub fn data(id: &AccountId, name: impl AsRef<[u8]>) -> Result<LedgerKeyData> {
    name.as_ref()
        .try_into()
        .map(|data_name| LedgerKeyData {
            account_id: id.clone(),
            data_name: String64(data_name),
        })
        .map_err(Into::into)
}
/// Key for an outstanding claimable balance.
pub fn claimable_balance(id: &ClaimableBalanceId) -> LedgerKeyClaimableBalance {
    LedgerKeyClaimableBalance {
        balance_id: id.clone(),
    }
}
/// Key for a liquidity pool’s shared state.
pub fn liquidity_pool(id: &PoolId) -> LedgerKeyLiquidityPool {
    LedgerKeyLiquidityPool {
        liquidity_pool_id: id.clone(),
    }
}
/// Key for a contract storage item with explicit durability.
pub fn contract_data(
    id: &ContractId,
    key: ScVal,
    durability: ContractDataDurability,
) -> LedgerKeyContractData {
    LedgerKeyContractData {
        contract: ScAddress::Contract(id.clone()),
        key,
        durability,
    }
}
/// Persistent storage key of the contract instance itself.
pub fn contract_instance(id: &ContractId) -> LedgerKeyContractData {
    contract_data(
        id,
        ScVal::LedgerKeyContractInstance,
        ContractDataDurability::Persistent,
    )
}
/// Key for the code entry identified by its Wasm hash.
pub fn contract_code(hash: Hash) -> LedgerKeyContractCode {
    LedgerKeyContractCode { hash }
}
/// Key for one network configuration setting.
pub fn config_setting(config_setting_id: ConfigSettingId) -> LedgerKeyConfigSetting {
    LedgerKeyConfigSetting { config_setting_id }
}
/// Hash the full XDR ledger key including its discriminant.
pub fn hash_ledger_key(key: &LedgerKey) -> Result<Hash> {
    wire::encode(key).map(|raw| Hash(hash(raw)))
}
/// Build a TTL key for local metadata decoding. Public RPC rejects direct TTL queries.
pub fn ttl(key: &LedgerKey) -> Result<LedgerKeyTtl> {
    hash_ledger_key(key).map(|key_hash| LedgerKeyTtl { key_hash })
}
/// Use an already hashed 32-byte ledger key to build a TTL key.
pub fn ttl_from_hash(raw: &[u8]) -> Result<LedgerKeyTtl> {
    raw.try_into()
        .map(|v| LedgerKeyTtl { key_hash: Hash(v) })
        .map_err(|_| LDE_008.failure())
}
/// Build a TTL key from an X-encoded ledger key digest.
pub fn ttl_from_strkey(value: &str) -> Result<LedgerKeyTtl> {
    value
        .parse::<Sha256Hash>()
        .map(|v| LedgerKeyTtl {
            key_hash: Hash(v.0),
        })
        .map_err(|_| LDE_008.failure())
}
/// CAP-85 tags are opaque bytes and need not be UTF-8.
pub fn external_reference(owner: &str, tag: &[u8]) -> Result<ContractExecutableExternalRef> {
    let executable_owner = owner
        .parse::<ScAddress>()
        .map_err(|e| LDE_015.caused_by(e))?;
    tag.try_into()
        .map(|bytes| ContractExecutableExternalRef {
            executable_owner,
            tag: ScString(bytes),
        })
        .map_err(Into::into)
}
