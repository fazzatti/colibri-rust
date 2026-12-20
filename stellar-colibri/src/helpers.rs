//! Common input validation and protocol derivations.
use crate::{ColibriError, Result, error::codes::*, hash, wire, xdr::*};
use rand::{RngCore, rngs::OsRng};
use serde_json::{Value, json};

/// A new independent salt for a contract deployment.
pub fn generate_random_salt() -> [u8; 32] {
    let mut salt = [0; 32];
    OsRng.fill_bytes(&mut salt);
    salt
}

/// Derive the ID using the canonical network-bound XDR preimage.
pub fn derive_contract_id(passphrase: &str, preimage: ContractIdPreimage) -> Result<ContractId> {
    let id = HashIdPreimage::ContractId(HashIdPreimageContractId {
        network_id: Hash(hash(passphrase)),
        contract_id_preimage: preimage,
    });
    wire::encode(&id).map(|bytes| ContractId(Hash(hash(bytes))))
}
/// Derive a contract ID from the network, deploying address and salt.
pub fn calculate_contract_id(
    passphrase: &str,
    source: &ScAddress,
    salt: [u8; 32],
) -> Result<ContractId> {
    derive_contract_id(
        passphrase,
        ContractIdPreimage::Address(ContractIdPreimageFromAddress {
            address: source.clone(),
            salt: Uint256(salt),
        }),
    )
}
/// Derive the Stellar Asset Contract ID for an asset on the selected network.
pub fn asset_contract_id(passphrase: &str, asset: &Asset) -> Result<ContractId> {
    derive_contract_id(passphrase, ContractIdPreimage::Asset(asset.clone()))
}

/// Copy a binary view to an owned, contiguous vector.
pub fn normalize_binary_data(bytes: impl AsRef<[u8]>) -> Vec<u8> {
    bytes.as_ref().to_vec()
}
/// Keep printable ASCII characters, including spaces.
pub fn drop_non_printable(value: &str) -> String {
    value.chars().filter(|c| (' '..='~').contains(c)).collect()
}
/// Reject whitespace-only input and otherwise preserve the original string.
pub fn non_blank<'a>(value: &'a str, subject: &str) -> Result<&'a str> {
    if value.trim().is_empty() {
        Err(HLP_STR_00
            .error(format!("\"{subject}\" is a blank string. Need non-blank."))
            .with_details("An unexpected error occurred"))
    } else {
        Ok(value)
    }
}
/// Convert a failed precondition to `HLP_BOOL_00` with the supplied subject.
pub fn require(check: bool, subject: &str) -> Result<()> {
    if check {
        Ok(())
    } else {
        Err(HLP_BOOL_00
            .error(format!("\"{subject}\" is falsy, need a truthy value."))
            .with_details("An unexpected error occurred"))
    }
}
/// Loose external input validation, for example wallet or API JSON.
pub fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        Value::Number(n) => n.as_f64() != Some(0.0),
        _ => true,
    }
}
/// Whether the JSON value is a string containing a non-whitespace character.
pub fn is_non_blank(value: &Value) -> bool {
    value.as_str().is_some_and(|s| !s.trim().is_empty())
}
/// Whether the slice length is in the inclusive range.
pub fn is_bounded<T>(items: &[T], min: usize, max: usize) -> bool {
    (min..=max).contains(&items.len())
}

/// Validate untyped array and bound inputs before accepting decoded configuration.
pub fn validate_array(value: &Value, min: &Value, max: &Value) -> Result<()> {
    let len = value.as_array().map(Vec::len);
    if let (Some(n), Some(lo), Some(hi)) = (len, min.as_u64(), max.as_u64())
        && (lo..=hi).contains(&(n as u64))
    {
        return Ok(());
    }
    Err(HLP_BND_01.data(json!({"length":len,"min":min,"max":max})))
}
/// A variable-size array whose length is validated once. Its mutable view
/// can replace elements but cannot violate the length invariant.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BoundedArray<T, const MIN: usize, const MAX: usize>(Vec<T>);

impl<T, const MIN: usize, const MAX: usize> TryFrom<Vec<T>> for BoundedArray<T, MIN, MAX> {
    type Error = ColibriError;
    fn try_from(items: Vec<T>) -> Result<Self> {
        if is_bounded(&items, MIN, MAX) {
            return Ok(Self(items));
        }
        let length = items.len();
        Err(HLP_BND_01
            .error(format!(
                "Array length {length} not in bounds [{MIN}, {MAX}]"
            ))
            .with_details(
                "The provided array does not satisfy the required bounded length constraints.",
            )
            .with_data(json!({"length":length,"min":MIN,"max":MAX})))
    }
}
impl<T, const MIN: usize, const MAX: usize> BoundedArray<T, MIN, MAX> {
    /// Release the checked vector without copying its elements.
    pub fn into_inner(self) -> Vec<T> {
        self.0
    }
}
impl<T, const MIN: usize, const MAX: usize> std::ops::Deref for BoundedArray<T, MIN, MAX> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}
impl<T, const MIN: usize, const MAX: usize> std::ops::DerefMut for BoundedArray<T, MIN, MAX> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}
