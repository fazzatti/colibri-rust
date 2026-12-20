use super::{I256, ScError, ScErrorCode, ScVal, U256};
use crate::{
    Result,
    error::codes::*,
    wire,
    xdr::{ContractExecutable, ScMapEntry, ScValType},
};
use num_bigint::BigInt;
use std::collections::BTreeMap;

/// Convenient ledger and event projection. Raw XDR remains available to callers.
/// A UTF-8 failure yields the original bytes without replacement characters.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Parsed {
    /// Void or a missing optional payload.
    Null,
    /// Logical value.
    Bool(bool),
    /// Integer projected without precision loss.
    Integer(BigInt),
    /// Text, including formatted identifiers and UTF-8 symbols.
    Text(String),
    /// Binary data or text that could not be decoded as UTF-8.
    Bytes(Vec<u8>),
    /// Ordered sequence, also used for tuples and tagged unions.
    List(Vec<Parsed>),
    /// Named fields with string keys.
    Record(BTreeMap<String, Parsed>),
    /// Explicit key and value pairs retaining non-record key types.
    Map(Vec<(Parsed, Parsed)>),
}
impl Parsed {
    /// Whether this value can be accessed by field name.
    pub fn is_record(&self) -> bool {
        matches!(self, Self::Record(_))
    }
    /// Whether this is an ordered map of arbitrary key and value pairs.
    pub fn is_map(&self) -> bool {
        matches!(self, Self::Map(_))
    }
    /// View a list beginning with text as a union tag and its remaining fields.
    pub fn as_union(&self) -> Option<(&str, &[Self])> {
        match self {
            Self::List(items) => match items.as_slice() {
                [Self::Text(tag), values @ ..] => Some((tag, values)),
                _ => None,
            },
            _ => None,
        }
    }
    /// Borrow a named record field, returning `None` for any other shape.
    pub fn get(&self, name: &str) -> Option<&Self> {
        match self {
            Self::Record(items) => items.get(name),
            _ => None,
        }
    }
}
fn text(raw: &[u8]) -> Parsed {
    match std::str::from_utf8(raw) {
        Ok(value) => Parsed::Text(value.into()),
        Err(_) => Parsed::Bytes(raw.to_vec()),
    }
}
fn field(key: &str, value: &str) -> Parsed {
    Parsed::Record(BTreeMap::from([(key.into(), Parsed::Text(value.into()))]))
}
/// Borrow map entries without projection, canonicalization, sorting or deduplication.
pub fn parse_entries(value: &ScVal) -> Result<&[ScMapEntry]> {
    match value {
        ScVal::Map(Some(entries)) => Ok(entries),
        ScVal::Map(None) => Ok(&[]),
        _ => Err(HLP_XDR_09.error("Expected scvMap")),
    }
}
fn parsed_map(entries: &[ScMapEntry]) -> Parsed {
    let pairs = entries
        .iter()
        .map(|item| (parse_scval(&item.key), parse_scval(&item.val)))
        .collect::<Vec<_>>();
    let mut keys = Vec::with_capacity(pairs.len());
    for (key, _) in &pairs {
        if let Parsed::Text(k) = key {
            keys.push(k.clone());
        } else {
            return Parsed::Map(pairs);
        }
    }
    Parsed::Record(
        keys.into_iter()
            .zip(pairs.into_iter().map(|(_, v)| v))
            .collect(),
    )
}

/// Project a slice of protocol values in order.
pub fn parse_scvals(values: &[ScVal]) -> Vec<Parsed> {
    values.iter().map(parse_scval).collect()
}
/// Parse an untyped XDR payload, distinguishing an unknown discriminant
/// from malformed data in a supported arm.
pub fn parse_xdr(bytes: &[u8]) -> Result<Parsed> {
    let prefix = bytes
        .first_chunk::<4>()
        .ok_or_else(|| HLP_XDR_09.failure())?;
    ScValType::try_from(i32::from_be_bytes(*prefix)).map_err(|e| HLP_XDR_10.caused_by(e))?;
    wire::decode::<ScVal>(bytes).map(|v| parse_scval(&v))
}
/// Convert a raw Soroban value to a dynamic projection for inspection.
pub fn parse_scval(value: &ScVal) -> Parsed {
    use Parsed::{Bool, Integer, List, Null, Text};
    match value {
        ScVal::Void => Null,
        ScVal::Bool(v) => Bool(*v),
        ScVal::String(v) | ScVal::ExecutableTag(v) => text(v.0.as_slice()),
        ScVal::Symbol(v) => text(v.0.as_slice()),
        ScVal::Bytes(v) => Parsed::Bytes(v.0.to_vec()),
        ScVal::Address(v) => Text(v.to_string()),
        ScVal::Vec(v) => List(parse_scvals(v.as_ref().map_or(&[], |v| &v[..]))),
        ScVal::Map(v) => parsed_map(v.as_ref().map_or(&[], |v| &v[..])),
        ScVal::ContractInstance(v) => field("executable", executable_name(&v.executable)),
        ScVal::LedgerKeyContractInstance => field("ledgerKeyType", "contractInstance"),
        ScVal::LedgerKeyNonce(_) => field("ledgerKeyType", "nonce"),
        ScVal::Error(e) => {
            let (kind, code) = error_parts(e);
            Parsed::Record(BTreeMap::from([
                ("type".into(), Text(kind.into())),
                ("code".into(), Integer(code.into())),
            ]))
        }
        value => Integer(integer(value).expect("remaining discriminants are numeric")),
    }
}
/// Name the executable type, including externally referenced code.
pub fn executable_name(v: &ContractExecutable) -> &'static str {
    match v {
        ContractExecutable::Wasm(_) => "contractExecutableWasm",
        ContractExecutable::StellarAsset => "contractExecutableStellarAsset",
        ContractExecutable::ExternalRef(_) => "contractExecutableExternalRef",
    }
}
/// Read signed or unsigned integers and time values without losing precision.
pub fn integer(value: &ScVal) -> Option<BigInt> {
    match value {
        ScVal::Timepoint(p) => Some(p.0.into()),
        ScVal::Duration(d) => Some(d.0.into()),
        ScVal::U32(v) => Some((*v).into()),
        ScVal::I32(v) => Some((*v).into()),
        ScVal::U64(v) => Some((*v).into()),
        ScVal::I64(v) => Some((*v).into()),
        ScVal::U128(v) => Some(u128::from(v).into()),
        ScVal::I128(v) => Some(i128::from(v).into()),
        ScVal::U256(v) => Some(BigInt::from_bytes_be(
            num_bigint::Sign::Plus,
            &U256::from_parts(v).to_be_bytes(),
        )),
        ScVal::I256(v) => Some(BigInt::from_signed_bytes_be(
            &I256::from_parts(v).to_be_bytes(),
        )),
        _ => None,
    }
}

/// Preserve the contract error number or the host's error code and domain.
pub fn error_parts(value: &ScError) -> (&'static str, u32) {
    use ScError::*;
    let (kind, code): (&str, &ScErrorCode) = match value {
        Contract(number) => return ("sceContract", *number),
        WasmVm(e) => ("sceWasmVm", e),
        Context(e) => ("sceContext", e),
        Storage(e) => ("sceStorage", e),
        Object(e) => ("sceObject", e),
        Crypto(e) => ("sceCrypto", e),
        Events(e) => ("sceEvents", e),
        Budget(e) => ("sceBudget", e),
        Value(e) => ("sceValue", e),
        Auth(e) => ("sceAuth", e),
    };
    (kind, *code as u32)
}
use super::WideInteger;
/// Lossless portable JSON projection. Byte arrays use unsigned octets and
/// non-record maps remain ordered lists of key-value pairs.
impl Parsed {
    /// Convert integers to arbitrary-precision JSON numbers and general maps to ordered
    /// pairs.
    pub fn to_json(&self) -> serde_json::Value {
        use serde_json::{Value, json};
        match self {
            Self::Null => Value::Null,
            Self::Bool(b) => Value::Bool(*b),
            Self::Text(s) => Value::String(s.clone()),
            Self::Integer(n) => {
                Value::Number(n.to_string().parse().expect("integer is a JSON number"))
            }
            Self::Bytes(v) => json!(v),
            Self::List(items) => Value::Array(items.iter().map(Self::to_json).collect()),
            Self::Record(fields) => Value::Object(
                fields
                    .iter()
                    .map(|(k, v)| (k.clone(), v.to_json()))
                    .collect(),
            ),
            Self::Map(entries) => Value::Array(
                entries
                    .iter()
                    .map(|(k, v)| json!([k.to_json(), v.to_json()]))
                    .collect(),
            ),
        }
    }
}
