//! Stellar addresses, signer identities and checksum-aware StrKey validation.
//!
//! Use [`StrKeyType::matches`] for a quick shape test and [`StrKeyType::validate`]
//! for full validation. For a known address category, parse the typed ID directly.
//! Secret seeds have a separate zeroizing representation and require an explicit
//! `as_unredacted()` call to format.
use crate::{
    Result,
    error::codes::*,
    xdr::{self, MuxedAccountMed25519, PublicKey, Uint256},
};
pub use stellar_strkey::{
    HashX as Sha256Hash, PreAuthTx, Strkey as StrKey,
    ed25519::{
        MuxedAccount as MuxedAddress, PrivateKey as SecretSeed, PublicKey as Ed25519PublicKey,
        SignedPayload,
    },
};
pub use xdr::{
    AccountId, ClaimableBalanceId, ContractId, MuxedAccount, PoolId as LiquidityPoolId,
    ScAddress as Address, SignerKey,
};

/// Nine StrKey families in the Colibri compatibility surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrKeyType {
    /// G address for an Ed25519 public key.
    PublicKey,
    /// S seed for an Ed25519 key. Keep it private.
    SecretSeed,
    /// M address containing a public key and a 64-bit destination ID.
    MuxedAddress,
    /// T signer bound to a transaction hash.
    PreAuthTx,
    /// X signer identified by the digest of its preimage.
    Sha256Hash,
    /// P signer containing a public key and an additional payload.
    SignedPayload,
    /// C address of a contract.
    Contract,
    /// L identifier for a liquidity pool.
    LiquidityPool,
    /// B identifier for a claimable balance.
    ClaimableBalance,
}
const KEY_TYPES: [(StrKeyType, u8, &str); 9] = [
    (StrKeyType::PublicKey, b'G', "ed25519PublicKey"),
    (StrKeyType::SecretSeed, b'S', "ed25519SecretKey"),
    (StrKeyType::MuxedAddress, b'M', "med25519PublicKey"),
    (StrKeyType::PreAuthTx, b'T', "preAuthTx"),
    (StrKeyType::Sha256Hash, b'X', "sha256Hash"),
    (StrKeyType::SignedPayload, b'P', "signedPayload"),
    (StrKeyType::Contract, b'C', "contract"),
    (StrKeyType::LiquidityPool, b'L', "liquidityPool"),
    (StrKeyType::ClaimableBalance, b'B', "claimableBalance"),
];

impl StrKeyType {
    /// Look up the first character only, even in a truncated value.
    pub fn detect(value: &str) -> Option<Self> {
        let b = *value.as_bytes().first()?;
        KEY_TYPES.iter().find(|entry| entry.1 == b).map(|v| v.0)
    }
    /// First character of an encoded address of this type.
    pub const fn prefix(self) -> char {
        KEY_TYPES[self as usize].1 as char
    }
    /// Colibri’s portable name for this StrKey variant.
    pub const fn name(self) -> &'static str {
        KEY_TYPES[self as usize].2
    }
    /// Check the prefix, alphabet and encoded length only. Use `validate` to check
    /// integrity.
    pub fn matches(self, value: &str) -> bool {
        let length = match self {
            Self::MuxedAddress => value.len() == 69,
            Self::SignedPayload => (56..=165).contains(&value.len()),
            Self::ClaimableBalance => value.len() == 58,
            _ => value.len() == 56,
        };
        length
            && value.starts_with(self.prefix())
            && value.bytes().all(|b| matches!(b,b'A'..=b'Z'|b'2'..=b'7'))
    }
    /// Also verify the version byte, checksum, length prefix and canonical padding.
    pub fn validate(self, value: &str) -> bool {
        if !self.matches(value) {
            return false;
        }
        if self == Self::SecretSeed {
            return value.parse::<SecretSeed>().is_ok();
        }
        value.parse::<StrKey>().is_ok()
    }
}

/// Construct a base account ID from the raw Ed25519 verification key.
#[must_use]
pub fn account_id(bytes: [u8; 32]) -> AccountId {
    AccountId(PublicKey::PublicKeyTypeEd25519(Uint256(bytes)))
}

/// Extract the 32 raw Ed25519 public-key bytes.
pub const fn public_key(account: &AccountId) -> [u8; 32] {
    let PublicKey::PublicKeyTypeEd25519(bytes) = &account.0;
    bytes.0
}

/// Preserve all 64 bits of the muxed ID, including zero.
#[must_use]
pub fn muxed_account(account: &AccountId, id: u64) -> MuxedAccount {
    MuxedAccount::MuxedEd25519(MuxedAccountMed25519 {
        id,
        ed25519: Uint256(public_key(account)),
    })
}

/// Read the G address of an M address. A decoded muxed account always
/// contains the base account in Rust, with no additional lookup.
pub fn muxed_to_base(value: &str) -> Result<AccountId> {
    if !StrKeyType::MuxedAddress.matches(value) {
        return Err(ADDR_MTBA_001.failure());
    }
    value
        .parse::<MuxedAccount>()
        .map(MuxedAccount::account_id)
        .map_err(|e| ADDR_MTBA_002.caused_by(e))
}
/// Decode account ID XDR, including the discriminant.
pub fn parse_account_id(bytes: &[u8]) -> crate::Result<AccountId> {
    crate::wire::decode(bytes)
}
/// Decode a muxed account from XDR and preserve diagnostic information on failure.
pub fn parse_muxed_account(bytes: &[u8]) -> crate::Result<MuxedAccount> {
    crate::wire::decode(bytes).map_err(|e| {
        crate::wire::diagnostics::muxed_account(&crate::wire::diagnostics::discriminant(bytes))
            .with_cause(e)
    })
}
