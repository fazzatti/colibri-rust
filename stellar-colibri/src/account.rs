//! Native Stellar accounts with optional keypair ownership.
use crate::{
    Result,
    error::codes::*,
    signer::{KeypairSigner, LocalSigner},
    strkey::{StrKeyType, muxed_account},
    xdr::*,
};
use std::sync::Arc;

/// A Stellar account ID with an optional shared signer for its master key.
#[derive(Clone)]
pub struct NativeAccount {
    id: AccountId,
    master: Option<Arc<dyn KeypairSigner>>,
}
impl NativeAccount {
    /// Track a public account without a signing capability.
    pub fn new(id: AccountId) -> Self {
        Self { id, master: None }
    }
    /// Check the G-address shape before decoding the public key.
    pub fn from_address(address: &str) -> Result<Self> {
        if !StrKeyType::PublicKey.matches(address) {
            return Err(ACC_NAT_005.failure());
        }
        Self::from_public_key(address)
    }
    /// Decode a Stellar public key and return a read-only account.
    pub fn from_public_key(address: &str) -> Result<Self> {
        address
            .parse()
            .map(Self::new)
            .map_err(|e| ACC_NAT_001.caused_by(e))
    }
    /// Ask the signer for its account and retain it for subsequent transactions.
    pub fn from_master_signer(signer: impl KeypairSigner + 'static) -> Result<Self> {
        signer
            .signing_account()
            .map(|id| Self::new(id).with_master_signer(signer))
    }
    /// Attach an application-provided signer without changing or verifying the account
    /// ID.
    #[must_use]
    pub fn with_master_signer(mut self, signer: impl KeypairSigner + 'static) -> Self {
        self.master = Some(Arc::new(signer));
        self
    }
    /// Borrow the base account identifier, including when using muxed destinations.
    pub fn address(&self) -> &AccountId {
        &self.id
    }
    /// Clone the signer handle, or return `ACC_NAT_004` for a read-only account.
    pub fn shared_signer(&self) -> Result<Arc<dyn KeypairSigner>> {
        self.master
            .clone()
            .ok_or_else(|| ACC_NAT_004.data(serde_json::json!({"address": self.id.to_string()})))
    }
    /// Borrow the master signer, or return `ACC_NAT_004` if none was supplied.
    pub fn signer(&self) -> Result<&dyn KeypairSigner> {
        self.master
            .as_deref()
            .ok_or_else(|| ACC_NAT_004.data(serde_json::json!({"address": self.id.to_string()})))
    }
    /// Pair this public key with an unsigned 64-bit destination ID for a classic
    /// operation.
    pub fn muxed_address(&self, id: u64) -> MuxedAccount {
        muxed_account(&self.id, id)
    }
    /// Muxed destination for token calls that accept a contract MuxedAddress.
    /// It has the same StrKey as `muxed_address` and a distinct XDR union.
    pub fn muxed_sc_address(&self, id: u64) -> ScAddress {
        let PublicKey::PublicKeyTypeEd25519(ed25519) = &self.id.0;
        ScAddress::MuxedAccount(MuxedEd25519Account {
            id,
            ed25519: ed25519.clone(),
        })
    }
    /// Parse a decimal destination ID and construct the corresponding M address.
    pub fn parse_muxed_address(&self, id: &str) -> Result<MuxedAccount> {
        id.parse::<u64>()
            .ok()
            .filter(|v| v.to_string() == id)
            .map(|v| self.muxed_address(v))
            .ok_or_else(|| ACC_NAT_002.failure())
    }
    /// Construct the key for reading this account through `LedgerEntries`.
    pub fn account_key(&self) -> LedgerKey {
        LedgerKey::Account(LedgerKeyAccount {
            account_id: self.id.clone(),
        })
    }
    /// Construct a trustline key for an issued asset or pool share.
    pub fn trustline_key(&self, asset: TrustLineAsset) -> LedgerKey {
        LedgerKey::Trustline(LedgerKeyTrustLine {
            account_id: self.id.clone(),
            asset,
        })
    }
}
impl From<LocalSigner> for NativeAccount {
    fn from(signer: LocalSigner) -> Self {
        Self::new(signer.public_key()).with_master_signer(signer)
    }
}
/// An account view that supplies both identity and native ledger keys.
/// Custom account backends can retain their own address representation.
pub trait Account {
    /// Address type the account exposes to a caller.
    type Address;

    /// Borrow the account identity without requiring a signer.
    fn address(&self) -> &Self::Address;
    /// Ledger key for the account itself.
    fn account_key(&self) -> LedgerKey;
    /// Ledger key for this account’s holding of the given asset.
    fn trustline_key(&self, asset: TrustLineAsset) -> LedgerKey;
}
impl Account for NativeAccount {
    type Address = AccountId;

    fn address(&self) -> &AccountId {
        NativeAccount::address(self)
    }
    fn account_key(&self) -> LedgerKey {
        NativeAccount::account_key(self)
    }
    fn trustline_key(&self, asset: TrustLineAsset) -> LedgerKey {
        NativeAccount::trustline_key(self, asset)
    }
}
