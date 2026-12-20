//! Soroban ABI values, native Rust codecs and lossless map access.
//!
//! [`ScVal`] is the original XDR representation. [`SorobanValue`] handles
//! type-safe conversions. [`parse_scval`] produces a convenient dynamic view
//! of ledger data. Use [`parse_entries`] to preserve duplicate and mixed keys.
//!
//! ```
//! use stellar_colibri::values::{SorobanValue, Symbol};
//! let tuple = (Symbol::new("balance")?, Some(42_i128));
//! let encoded = tuple.to_xdr()?;
//! let decoded = <(Symbol, Option<i128>)>::from_xdr(&encoded)?;
//! assert_eq!(decoded, tuple);
//! # Ok::<(), stellar_colibri::ColibriError>(())
//! ```
mod parsed;
mod typed;
pub use crate::xdr::{Duration, ScAddress, ScError, ScErrorCode, ScVal, TimePoint};
use crate::{
    ColibriError, Result,
    error::codes::*,
    xdr::{ScMap, ScMapEntry, ScSymbol, ScValType, ScVec},
};
pub use ethnum::{I256, U256};
pub use parsed::*;
use serde_json::json;
pub use typed::*;

pub(crate) fn invalid(message: impl Into<String>) -> ColibriError {
    SV_001.error(message)
}
pub(crate) fn mismatch(expected: &str, value: &ScVal) -> ColibriError {
    let actual = type_name(value);
    SV_002
        .error(format!("Expected {expected}, received {actual}"))
        .with_data(json!({"expected":expected,"actual":actual}))
}
/// Construct a schema-definition error for a custom Soroban codec.
pub fn schema_error(message: impl Into<String>) -> ColibriError {
    SV_003.error(message)
}

/// Validate and encode a Soroban symbol with a maximum of 32 bytes.
pub fn symbol(text: &str) -> Result<ScVal> {
    Symbol::new(text).and_then(|symbol| symbol.to_scval())
}
/// Encode UTF-8 text using the string discriminant.
pub fn string(text: impl Into<String>) -> Result<ScVal> {
    text.into().to_scval()
}
/// Encode a binary sequence as Soroban bytes.
pub fn bytes(value: impl AsRef<[u8]>) -> Result<ScVal> {
    Bytes(value.as_ref().to_vec()).to_scval()
}
/// Parse a Stellar address and preserve its exact protocol discriminant.
pub fn address(text: &str) -> Result<ScVal> {
    text.parse::<ScAddress>()
        .map(ScVal::Address)
        .map_err(invalid_xdr)
}

/// A vector with an actual XDR payload, including when empty.
pub fn vector(values: Vec<ScVal>) -> Result<ScVal> {
    values
        .try_into()
        .map(|v| ScVal::Vec(Some(ScVec(v))))
        .map_err(invalid_xdr)
}
/// Sort using the protocol's signed and lexicographic key order.
/// Duplicate keys are rejected.
pub fn map(entries: impl IntoIterator<Item = (ScVal, ScVal)>) -> Result<ScVal> {
    ordered_map(
        entries
            .into_iter()
            .map(|(key, val)| ScMapEntry { key, val })
            .collect(),
    )
}
fn ordered_map(mut entries: Vec<ScMapEntry>) -> Result<ScVal> {
    entries.sort_by(|a, b| a.key.cmp(&b.key));
    require_ordered(&entries)?;
    entries
        .try_into()
        .map(|inner| ScVal::Map(Some(ScMap(inner))))
        .map_err(invalid_xdr)
}
pub(crate) fn require_ordered(entries: &[ScMapEntry]) -> Result<()> {
    if entries.windows(2).all(|p| p[0].key < p[1].key) {
        Ok(())
    } else {
        Err(invalid(
            "Map keys must be strictly increasing without duplicates",
        ))
    }
}
/// A struct represented as a canonically ordered map of symbols.
pub fn record(fields: impl IntoIterator<Item = (impl AsRef<str>, ScVal)>) -> Result<ScVal> {
    let entries = fields
        .into_iter()
        .map(|(name, val)| symbol(name.as_ref()).map(|key| ScMapEntry { key, val }))
        .collect::<Result<Vec<_>>>()?;
    ordered_map(entries)
}
/// A discriminated union, consisting of a symbol followed by variant fields.
pub fn union(tag: &str, values: Vec<ScVal>) -> Result<ScVal> {
    let mut data = Vec::with_capacity(values.len() + 1);
    data.push(symbol(tag)?);
    data.extend(values);
    vector(data)
}

/// Valid contract arguments exclude ledger-only values, absent wire containers,
/// invalid symbols, unordered maps and unsupported address variants.
pub fn require_contract_value(value: &ScVal) -> Result<()> {
    validate(value, 0)
}
fn validate(value: &ScVal, depth: u32) -> Result<()> {
    if depth > 100 {
        return Err(invalid("Nested contract value exceeds depth budget"));
    }
    match value {
        ScVal::ContractInstance(_)
        | ScVal::LedgerKeyContractInstance
        | ScVal::LedgerKeyNonce(_)
        | ScVal::ExecutableTag(_) => Err(invalid("System value in contract argument")),
        ScVal::Vec(None) | ScVal::Map(None) => Err(invalid("Missing container payload")),
        ScVal::Vec(Some(v)) => v.iter().try_for_each(|x| validate(x, depth + 1)),
        ScVal::Map(Some(v)) => {
            require_ordered(v)?;
            v.iter().try_for_each(|p| {
                validate(&p.key, depth + 1)?;
                validate(&p.val, depth + 1)
            })
        }
        ScVal::Symbol(s) => validate_symbol(s),
        ScVal::Address(a) => validate_address(a, true),
        _ => Ok(()),
    }
}
pub(crate) fn validate_symbol(symbol: &ScSymbol) -> Result<()> {
    if symbol
        .0
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'_')
    {
        Ok(())
    } else {
        Err(invalid(
            "Symbols use at most 32 ASCII letters, digits or underscores",
        ))
    }
}
pub(crate) fn validate_address(a: &ScAddress, muxed: bool) -> Result<()> {
    match a {
        ScAddress::Account(_) | ScAddress::Contract(_) => Ok(()),
        ScAddress::MuxedAccount(_) if muxed => Ok(()),
        _ => Err(invalid("Unsupported contract address kind")),
    }
}

/// A stable Colibri label corresponding to each XDR discriminant.
pub fn type_name(value: &ScVal) -> &'static str {
    name(value.discriminant())
}
/// Look up the Soroban value type name from its numeric identifier.
pub fn type_name_from_id(id: i32) -> Result<&'static str> {
    ScValType::try_from(id)
        .map(name)
        .map_err(|e| HLP_XDR_11.caused_by(e))
}
fn name(t: ScValType) -> &'static str {
    const NAMES: [&str; 23] = [
        "bool",
        "void",
        "error",
        "u32",
        "i32",
        "u64",
        "i64",
        "timepoint",
        "duration",
        "u128",
        "i128",
        "u256",
        "i256",
        "bytes",
        "string",
        "symbol",
        "vec",
        "map",
        "address",
        "contractInstance",
        "ledgerKeyContractInstance",
        "ledgerKeyNonce",
        "executableTag",
    ];
    NAMES[t as usize]
}

pub(crate) fn invalid_xdr(error: crate::xdr::Error) -> ColibriError {
    SV_001.caused_by(error)
}
