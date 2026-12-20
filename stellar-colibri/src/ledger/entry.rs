use super::*;
use crate::values::{self, Parsed};
use std::ops::Deref;

/// A read records both when it happened and when the value last changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Observation {
    /// Latest ledger reported by the RPC serving this read.
    pub observed_at_ledger: u32,
    /// Ledger of the most recent modification, if supplied.
    pub last_modified_ledger_seq: Option<u32>,
    /// Last live ledger reported for an expiring entry.
    pub live_until_ledger_seq: Option<u32>,
}

/// Ledger value paired with its complete key and read provenance. Dereferences to `T`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<T = LedgerEntryData> {
    /// Protocol key checked against the decoded entry.
    pub key: LedgerKey,
    /// Typed ledger data.
    pub value: T,
    /// Ledger context retained for freshness and TTL decisions.
    pub observation: Observation,
}
impl<T> Deref for Entry<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}
impl<T> Entry<T> {
    /// Convert the value while preserving the original key and observation.
    pub fn try_map<U>(self, f: impl FnOnce(T) -> Result<U>) -> Result<Entry<U>> {
        f(self.value).map(|value| Entry {
            value,
            key: self.key,
            observation: self.observation,
        })
    }
}
impl Entry {
    /// Also accepts locally decoded TTL entries, which public RPC cannot query.
    pub fn decode(
        key: LedgerKey,
        value: LedgerEntryData,
        observation: Observation,
    ) -> Result<Self> {
        if value.to_key() != key {
            return Err(LDE_010.error("Ledger value does not match the requested key"));
        }
        Ok(Self {
            key,
            value,
            observation,
        })
    }
}

/// Passing a specific XDR key preserves its exact value type in single reads.
/// Use the [`LedgerKey`] enum for heterogeneous batches.
pub trait TypedLedgerKey: Into<LedgerKey> {
    /// XDR entry type associated with this key.
    type Value;
    /// Check the discriminant and extract this key’s data type.
    fn extract(value: LedgerEntryData) -> Result<Self::Value>;
}
impl TypedLedgerKey for LedgerKey {
    type Value = LedgerEntryData;
    fn extract(value: LedgerEntryData) -> Result<Self::Value> {
        Ok(value)
    }
}

macro_rules! typed_key {
    ($key:ty,$variant:ident,$value:ty) => {
        impl TypedLedgerKey for $key {
            type Value = $value;
            fn extract(value: LedgerEntryData) -> Result<Self::Value> {
                match value {
                    LedgerEntryData::$variant(entry) => Ok(entry),
                    _ => Err(LDE_010.failure()),
                }
            }
        }
    };
}
typed_key!(LedgerKeyAccount, Account, AccountEntry);
typed_key!(LedgerKeyTrustLine, Trustline, TrustLineEntry);
typed_key!(LedgerKeyOffer, Offer, OfferEntry);
typed_key!(LedgerKeyData, Data, DataEntry);
typed_key!(
    LedgerKeyClaimableBalance,
    ClaimableBalance,
    ClaimableBalanceEntry
);
typed_key!(LedgerKeyLiquidityPool, LiquidityPool, LiquidityPoolEntry);
typed_key!(LedgerKeyContractData, ContractData, ContractDataEntry);
typed_key!(LedgerKeyContractCode, ContractCode, ContractCodeEntry);
typed_key!(LedgerKeyConfigSetting, ConfigSetting, ConfigSettingEntry);
typed_key!(LedgerKeyTtl, Ttl, TtlEntry);

/// Native signing weights and threshold values from an account entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountThresholds {
    /// Weight of the account’s master key.
    pub master_weight: u8,
    /// Required combined weight for low-threshold operations.
    pub low: u8,
    /// Required combined weight for medium-threshold operations.
    pub medium: u8,
    /// Required combined weight for high-threshold operations.
    pub high: u8,
}
impl From<&Thresholds> for AccountThresholds {
    fn from(value: &Thresholds) -> Self {
        let [master_weight, low, medium, high] = value.0;
        Self {
            master_weight,
            low,
            medium,
            high,
        }
    }
}
/// Decoded account authorization bits alongside the original flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountFlagsView {
    /// Complete integer bitmask, including unrecognized bits.
    pub value: u32,
    /// Whether the issuer requires individual trustline authorization.
    pub auth_required: bool,
    /// Whether the issuer may revoke authorization.
    pub auth_revocable: bool,
    /// Whether authorization flags are immutable.
    pub auth_immutable: bool,
    /// Whether new trustlines can enable clawback.
    pub auth_clawback_enabled: bool,
}
impl From<u32> for AccountFlagsView {
    fn from(value: u32) -> Self {
        Self {
            value,
            auth_required: value & 1 != 0,
            auth_revocable: value & 2 != 0,
            auth_immutable: value & 4 != 0,
            auth_clawback_enabled: value & 8 != 0,
        }
    }
}
/// Trustline permissions decoded from the original flag word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrustlineFlagsView {
    /// Complete integer bitmask.
    pub value: u32,
    /// Whether this holding can participate in ordinary transfers.
    pub authorized: bool,
    /// Whether the line can maintain existing liabilities.
    pub authorized_to_maintain_liabilities: bool,
    /// Whether the issuer can claw back this balance.
    pub clawback_enabled: bool,
}
impl From<u32> for TrustlineFlagsView {
    fn from(value: u32) -> Self {
        Self {
            value,
            authorized: value & 1 != 0,
            authorized_to_maintain_liabilities: value & 2 != 0,
            clawback_enabled: value & 4 != 0,
        }
    }
}
impl Entry<AccountEntry> {
    /// Read the master weight and all three authorization thresholds.
    pub fn thresholds(&self) -> AccountThresholds {
        AccountThresholds::from(&self.value.thresholds)
    }
    /// Decode the account’s authorization bits.
    pub fn flags(&self) -> AccountFlagsView {
        self.value.flags.into()
    }
    /// Borrow outstanding account liabilities when available in the extension.
    pub fn liabilities(&self) -> Option<&Liabilities> {
        match &self.ext {
            AccountEntryExt::V0 => None,
            AccountEntryExt::V1(v) => Some(&v.liabilities),
        }
    }
}
impl Entry<TrustLineEntry> {
    /// Decode the trustline’s authorization and clawback bits.
    pub fn flags(&self) -> TrustlineFlagsView {
        self.value.flags.into()
    }
    /// Borrow trustline liabilities when available in the extension.
    pub fn liabilities(&self) -> Option<&Liabilities> {
        match &self.ext {
            TrustLineEntryExt::V0 => None,
            TrustLineEntryExt::V1(v) => Some(&v.liabilities),
        }
    }
}
impl Entry<OfferEntry> {
    /// Whether an offer avoids crossing at exactly the same price.
    pub fn passive(&self) -> bool {
        self.flags & OfferEntryFlags::PassiveFlag as u32 != 0
    }
}
impl Entry<ClaimableBalanceEntry> {
    /// Whether the issuer may reclaim this claimable balance.
    pub fn clawback_enabled(&self) -> bool {
        match &self.ext {
            ClaimableBalanceEntryExt::V0 => false,
            ClaimableBalanceEntryExt::V1(v) => v.flags & 1 != 0,
        }
    }
}
impl Entry<ContractCodeEntry> {
    /// Borrow the Wasm cost inputs for versions of the ledger entry that record them.
    pub fn cost_inputs(&self) -> Option<&ContractCodeCostInputs> {
        match &self.ext {
            ContractCodeEntryExt::V0 => None,
            ContractCodeEntryExt::V1(v) => Some(&v.cost_inputs),
        }
    }
}
impl Entry<ContractDataEntry> {
    /// Check both the instance key and value before borrowing the contract instance.
    pub fn instance(&self) -> Result<&ScContractInstance> {
        match (&self.value.key, &self.val) {
            (ScVal::LedgerKeyContractInstance, ScVal::ContractInstance(instance)) => Ok(instance),
            _ => Err(LDE_010.error("Missing contract instance value")),
        }
    }
    /// Project the Soroban storage key to a dynamic Rust value.
    pub fn parsed_key(&self) -> Parsed {
        values::parse_scval(&self.value.key)
    }
    /// Project the stored Soroban value to a dynamic Rust value.
    pub fn parsed_value(&self) -> Parsed {
        values::parse_scval(&self.val)
    }
    /// Decode the instance’s own storage map, rejecting ordinary contract data.
    pub fn storage(&self) -> Result<Parsed> {
        self.instance()
            .map(|v| values::parse_scval(&ScVal::Map(v.storage.clone())))
    }
}
