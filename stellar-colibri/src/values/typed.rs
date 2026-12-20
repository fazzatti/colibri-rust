use super::*;
use crate::{
    ColibriError, Result,
    error::codes::*,
    wire,
    xdr::{
        AccountId, ContractId, Int256Parts, ScBytes, ScMapEntry, ScString, ScSymbol, UInt256Parts,
    },
};
use std::{collections::BTreeMap, fmt, str::FromStr};

/// Bidirectional Soroban conversion. Implement this for an application-defined
/// contract type or use the generated implementations from the binding generator.
pub trait SorobanValue: Sized {
    /// Encode this native value with its exact ABI representation.
    fn to_scval(&self) -> Result<ScVal>;
    /// Check and decode a borrowed Soroban value.
    fn from_scval(value: &ScVal) -> Result<Self>;
    /// Serialize the value’s Soroban representation as binary XDR.
    fn to_xdr(&self) -> Result<Vec<u8>> {
        self.to_scval()
            .and_then(|v| wire::encode(&v))
            .map_err(value_error)
    }
    /// Decode binary XDR and require the expected ABI type.
    fn from_xdr(bytes: &[u8]) -> Result<Self> {
        wire::decode::<ScVal>(bytes)
            .map_err(value_error)
            .and_then(|v| Self::from_scval(&v))
    }
    /// Serialize the Soroban XDR as hexadecimal text.
    fn to_hex(&self) -> Result<String> {
        self.to_scval()
            .and_then(|v| wire::to_hex(&v))
            .map_err(value_error)
    }
    /// Decode a hexadecimal XDR value and check its type.
    fn from_hex(text: &str) -> Result<Self> {
        wire::from_hex::<ScVal>(text)
            .map_err(value_error)
            .and_then(|v| Self::from_scval(&v))
    }
    /// Serialize the Soroban XDR as standard base64.
    fn to_base64(&self) -> Result<String> {
        self.to_scval()
            .and_then(|v| wire::base64(&v))
            .map_err(value_error)
    }
    /// Decode a base64 XDR value and check its type.
    fn from_base64(text: &str) -> Result<Self> {
        wire::from_base64::<ScVal>(text)
            .map_err(value_error)
            .and_then(|v| Self::from_scval(&v))
    }
}
fn value_error(e: ColibriError) -> ColibriError {
    if e.is(HLP_XDR_09) {
        SV_001.caused_by(e)
    } else {
        e
    }
}

/// A Soroban symbol. This is encoded differently from a string.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Symbol(ScSymbol);

impl Symbol {
    /// Require a valid symbol alphabet and an encoded length of at most 32 bytes.
    pub fn new(text: &str) -> Result<Self> {
        ScSymbol::try_from(text)
            .map_err(|_| invalid("Symbol exceeds the 32-byte limit"))
            .and_then(Self::checked)
    }
    fn checked(raw: ScSymbol) -> Result<Self> {
        validate_symbol(&raw).map(|()| Self(raw))
    }
    /// Borrow the validated ASCII symbol.
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(self.0.0.as_slice()).expect("symbols are validated ASCII")
    }
    /// Consume the symbol and retain its original XDR representation.
    pub fn into_inner(self) -> ScSymbol {
        self.0
    }
}
impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
impl FromStr for Symbol {
    type Err = ColibriError;
    fn from_str(s: &str) -> Result<Self> {
        Self::new(s)
    }
}
impl SorobanValue for Symbol {
    fn to_scval(&self) -> Result<ScVal> {
        Ok(ScVal::Symbol(self.0.clone()))
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        match value {
            ScVal::Symbol(v) => Self::checked(v.clone()),
            _ => Err(mismatch("symbol", value)),
        }
    }
}
impl SorobanValue for ScVal {
    fn to_scval(&self) -> Result<ScVal> {
        Ok(self.clone())
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        Ok(value.clone())
    }
}

macro_rules! scalar {
    ($ty:ty,$variant:ident) => {
        impl SorobanValue for $ty {
            fn to_scval(&self) -> Result<ScVal> {
                Ok(ScVal::$variant(self.clone().into()))
            }
            fn from_scval(value: &ScVal) -> Result<Self> {
                match value {
                    ScVal::$variant(v) => Ok(v.clone().into()),
                    _ => Err(mismatch(stringify!($ty), value)),
                }
            }
        }
    };
}
scalar!(bool, Bool);
scalar!(u32, U32);
scalar!(i32, I32);
scalar!(u64, U64);
scalar!(i64, I64);
scalar!(TimePoint, Timepoint);
scalar!(Duration, Duration);
scalar!(ScError, Error);
scalar!(ScString, String);
scalar!(ScBytes, Bytes);
scalar!(crate::xdr::ScContractInstance, ContractInstance);
scalar!(crate::xdr::ScNonceKey, LedgerKeyNonce);

impl SorobanValue for () {
    fn to_scval(&self) -> Result<ScVal> {
        Ok(ScVal::Void)
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        match value {
            ScVal::Void => Ok(()),
            _ => Err(mismatch("void", value)),
        }
    }
}
impl SorobanValue for u128 {
    fn to_scval(&self) -> Result<ScVal> {
        Ok((*self).into())
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        match value {
            ScVal::U128(v) => Ok(v.into()),
            _ => Err(mismatch("u128", value)),
        }
    }
}
impl SorobanValue for i128 {
    fn to_scval(&self) -> Result<ScVal> {
        Ok((*self).into())
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        match value {
            ScVal::I128(v) => Ok(v.into()),
            _ => Err(mismatch("i128", value)),
        }
    }
}
pub(super) trait WideInteger: Sized {
    type Parts;
    fn from_parts(v: &Self::Parts) -> Self;
    fn parts(self) -> Self::Parts;
}
macro_rules! wide {
    ($ty:ty, $variant:ident, $parts:ident, $word:ty) => {
        impl WideInteger for $ty {
            type Parts = $parts;
            fn from_parts(v: &Self::Parts) -> Self {
                let high = (v.hi_hi as $word) << 64 | v.hi_lo as $word;
                let low = (v.lo_hi as $word) << 64 | v.lo_lo as $word;
                Self::from_words(high, low)
            }
            fn parts(self) -> Self::Parts {
                let (hi, lo) = self.into_words();
                $parts {
                    hi_hi: (hi >> 64) as _,
                    hi_lo: hi as u64,
                    lo_hi: (lo >> 64) as u64,
                    lo_lo: lo as u64,
                }
            }
        }
        impl SorobanValue for $ty {
            fn to_scval(&self) -> Result<ScVal> {
                Ok(ScVal::$variant(self.parts()))
            }
            fn from_scval(value: &ScVal) -> Result<Self> {
                match value {
                    ScVal::$variant(v) => Ok(Self::from_parts(v)),
                    _ => Err(mismatch(stringify!($ty), value)),
                }
            }
        }
    };
}
wide!(U256, U256, UInt256Parts, u128);
wide!(I256, I256, Int256Parts, i128);

impl SorobanValue for String {
    fn to_scval(&self) -> Result<ScVal> {
        self.clone()
            .try_into()
            .map(|v| ScVal::String(ScString(v)))
            .map_err(invalid_xdr)
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        match value {
            ScVal::String(s) => s.0.to_utf8_string().map_err(invalid_xdr),
            _ => Err(mismatch("string", value)),
        }
    }
}
/// Variable-width bytes. Arrays `[u8; N]` encode as fixed-length `BytesN`.
#[derive(Debug, Default, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Bytes(pub Vec<u8>);
impl SorobanValue for Bytes {
    fn to_scval(&self) -> Result<ScVal> {
        self.0
            .clone()
            .try_into()
            .map(|v| ScVal::Bytes(ScBytes(v)))
            .map_err(invalid_xdr)
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        bytes_ref(value).map(|b| Self(b.to_vec()))
    }
}
/// Borrow the byte payload without copying it.
pub fn bytes_ref(value: &ScVal) -> Result<&[u8]> {
    match value {
        ScVal::Bytes(s) => Ok(s.0.as_slice()),
        _ => Err(mismatch("bytes", value)),
    }
}
impl<const N: usize> SorobanValue for [u8; N] {
    fn to_scval(&self) -> Result<ScVal> {
        bytes(self)
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        bytes_ref(value)?
            .try_into()
            .map_err(|_| invalid(format!("Expected {N} bytes")))
    }
}
/// Contract ABI address, restricted to G and C.
impl SorobanValue for ScAddress {
    fn to_scval(&self) -> Result<ScVal> {
        validate_address(self, false).map(|()| ScVal::Address(self.clone()))
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        address_value(value, false)
    }
}
/// Require an ABI-compatible address, optionally permitting a muxed account.
pub fn address_value(value: &ScVal, muxed: bool) -> Result<ScAddress> {
    match value {
        ScVal::Address(a) => validate_address(a, muxed).map(|()| a.clone()),
        _ => Err(mismatch("address", value)),
    }
}
/// A contract argument that may include a muxed account ID.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct MuxedAddress(pub ScAddress);
impl SorobanValue for MuxedAddress {
    fn to_scval(&self) -> Result<ScVal> {
        validate_address(&self.0, true).map(|()| ScVal::Address(self.0.clone()))
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        address_value(value, true).map(Self)
    }
}
impl SorobanValue for AccountId {
    fn to_scval(&self) -> Result<ScVal> {
        Ok(ScVal::Address(ScAddress::Account(self.clone())))
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        match value {
            ScVal::Address(ScAddress::Account(id)) => Ok(id.clone()),
            _ => Err(mismatch("account", value)),
        }
    }
}
impl SorobanValue for ContractId {
    fn to_scval(&self) -> Result<ScVal> {
        Ok(ScVal::Address(ScAddress::Contract(self.clone())))
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        match value {
            ScVal::Address(ScAddress::Contract(id)) => Ok(id.clone()),
            _ => Err(mismatch("contract", value)),
        }
    }
}
impl<T: SorobanValue> SorobanValue for Option<T> {
    fn to_scval(&self) -> Result<ScVal> {
        match self {
            None => Ok(ScVal::Void),
            Some(v) => v.to_scval(),
        }
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        match value {
            ScVal::Void => Ok(None),
            v => T::from_scval(v).map(Some),
        }
    }
}
/// In the contract ABI a success is untagged and an error uses `ScVal::Error`.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum AbiResult<T, E = ScError> {
    /// Untagged success payload.
    Ok(T),
    /// Error encoded in the protocol’s dedicated error arm.
    Err(E),
}
impl<T: SorobanValue, E: SorobanValue> SorobanValue for AbiResult<T, E> {
    fn to_scval(&self) -> Result<ScVal> {
        let (wire, is_error) = match self {
            Self::Ok(v) => (v.to_scval()?, false),
            Self::Err(e) => (e.to_scval()?, true),
        };
        wrap_result(is_error, wire)
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        match value {
            ScVal::Error(ScError::Contract(n)) => E::from_scval(value)
                .or_else(|_| E::from_scval(&ScVal::U32(*n)))
                .map(Self::Err),
            ScVal::Error(_) => E::from_scval(value).map(Self::Err),
            _ => T::from_scval(value).map(Self::Ok),
        }
    }
}
/// Borrow a present vector payload, including an empty vector.
pub fn vector_ref(value: &ScVal) -> Result<&[ScVal]> {
    match value {
        ScVal::Vec(Some(v)) => Ok(v),
        _ => Err(mismatch("vector", value)),
    }
}
/// Borrow a canonical map after verifying its key order.
pub fn map_ref(value: &ScVal) -> Result<&[ScMapEntry]> {
    match value {
        ScVal::Map(Some(m)) => require_ordered(m).map(|()| &m[..]),
        _ => Err(mismatch("map", value)),
    }
}
impl<T: SorobanValue> SorobanValue for Vec<T> {
    fn to_scval(&self) -> Result<ScVal> {
        self.iter()
            .map(T::to_scval)
            .collect::<Result<Vec<_>>>()
            .and_then(vector)
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        vector_ref(value)?.iter().map(T::from_scval).collect()
    }
}
impl<K: SorobanValue + Ord, V: SorobanValue> SorobanValue for BTreeMap<K, V> {
    fn to_scval(&self) -> Result<ScVal> {
        let entries = self
            .iter()
            .map(|(key, val)| Ok((key.to_scval()?, val.to_scval()?)))
            .collect::<Result<Vec<_>>>()?;
        map(entries)
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        map_ref(value)?
            .iter()
            .map(|item| Ok((K::from_scval(&item.key)?, V::from_scval(&item.val)?)))
            .collect()
    }
}
impl<T: SorobanValue> SorobanValue for Box<T> {
    fn to_scval(&self) -> Result<ScVal> {
        self.as_ref().to_scval()
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        T::from_scval(value).map(Box::new)
    }
}
/// Require a present vector of a specific length for tuple or union decoding.
pub fn exact_vector(value: &ScVal, n: usize) -> Result<&[ScVal]> {
    let values = vector_ref(value)?;
    if values.len() == n {
        Ok(values)
    } else {
        Err(invalid(format!(
            "Expected {n} fields, got {}",
            values.len()
        )))
    }
}
/// Look up a named field in an XDR record.
pub fn record_field<'a>(entries: &'a [ScMapEntry], name: &str) -> Result<&'a ScVal> {
    entries
        .iter()
        .find_map(|e| match &e.key {
            ScVal::Symbol(s) if s.0.as_slice() == name.as_bytes() => Some(&e.val),
            _ => None,
        })
        .ok_or_else(|| invalid(format!("Missing field {name}")))
}
/// Read a tagged vector as a symbol and its positional payload.
pub fn split_union(value: &ScVal) -> Result<(Symbol, &[ScVal])> {
    let (tag, fields) = vector_ref(value)?
        .split_first()
        .ok_or_else(|| invalid("Union has no tag"))?;
    Symbol::from_scval(tag).map(|tag| (tag, fields))
}

macro_rules! tuple {
    ($count:literal,$($ty:ident:$idx:tt),+) => {
        impl<$($ty:SorobanValue),+> SorobanValue for ($($ty,)+){
            fn to_scval(&self)->Result<ScVal>{ vector(vec![$(self.$idx.to_scval()?),+]) }
            fn from_scval(value:&ScVal)->Result<Self>{
                let values=exact_vector(value,$count)?;
                Ok(($($ty::from_scval(&values[$idx])?,)+))
            }
        }
    }
}
tuple!(1,A:0);
tuple!(2,A:0,B:1);
tuple!(3,A:0,B:1,C:2);
tuple!(4,A:0,B:1,C:2,D:3);
tuple!(5,A:0,B:1,C:2,D:3,E:4);
tuple!(6,A:0,B:1,C:2,D:3,E:4,F:5);
tuple!(7,A:0,B:1,C:2,D:3,E:4,F:5,G:6);
tuple!(8,A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7);
tuple!(9,A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,J:8);
tuple!(10,A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,J:8,K:9);
tuple!(11,A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,J:8,K:9,L:10);
tuple!(12,A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,J:8,K:9,L:10,M:11);

pub(crate) fn wrap_result(is_error: bool, value: ScVal) -> Result<ScVal> {
    match (is_error, value) {
        (true, ScVal::U32(n)) => Ok(ScVal::Error(ScError::Contract(n))),
        (true, e @ ScVal::Error(_)) => Ok(e),
        (true, _) | (false, ScVal::Error(_)) => Err(invalid("Ambiguous contract Result encoding")),
        (false, v) => Ok(v),
    }
}
/// A named ABI record, decoded once with canonical key order and validated
/// symbol keys. A missing field is represented by Void for evolution-compatible
/// optional fields, just like the dynamic specification codec.
#[derive(Debug)]
pub struct RecordFields<'a>(BTreeMap<&'a str, &'a ScVal>);
impl<'a> RecordFields<'a> {
    /// Index the fields of a canonical map, requiring valid symbol keys.
    pub fn parse(raw: &'a ScVal) -> Result<Self> {
        let mut fields = BTreeMap::new();
        for entry in map_ref(raw)? {
            let ScVal::Symbol(key) = &entry.key else {
                return Err(mismatch("symbol", &entry.key));
            };
            validate_symbol(key)?;
            let name = std::str::from_utf8(key.0.as_slice()).expect("validated ASCII");
            fields.insert(name, &entry.val);
        }
        Ok(Self(fields))
    }
    /// Decode a named field, presenting absent fields as void to support optional
    /// additions.
    pub fn get<T: SorobanValue>(&self, name: &str) -> Result<T> {
        T::from_scval(self.0.get(name).copied().unwrap_or(&ScVal::Void))
    }
}
/// The empty ABI tuple is an empty vector. Rust unit represents ABI Void.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EmptyTuple;
impl SorobanValue for EmptyTuple {
    fn to_scval(&self) -> Result<ScVal> {
        vector(vec![])
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        exact_vector(value, 0).map(|_| Self)
    }
}
/// A reserved instance-storage key. Encodes with a distinct tag from Soroban void.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Ord, PartialOrd, Hash)]
pub struct LedgerKeyContractInstance;
impl SorobanValue for LedgerKeyContractInstance {
    fn to_scval(&self) -> Result<ScVal> {
        Ok(ScVal::LedgerKeyContractInstance)
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        match value {
            ScVal::LedgerKeyContractInstance => Ok(Self),
            _ => Err(mismatch("ledgerKeyContractInstance", value)),
        }
    }
}

/// A lossless system tag. Even invalid UTF-8 bytes survive an XDR round trip.
/// Tags can identify contract executables but cannot be used as contract arguments.
#[derive(Clone, Debug, Default, PartialEq, Eq, Ord, PartialOrd, Hash)]
pub struct ExecutableTag(pub Vec<u8>);
impl ExecutableTag {
    /// Retain arbitrary executable tag bytes without Unicode normalization.
    pub fn new(tag: impl Into<Vec<u8>>) -> Self {
        Self(tag.into())
    }
    /// Borrow a UTF-8 view when this opaque tag contains valid text.
    pub fn as_str(&self) -> std::result::Result<&str, std::str::Utf8Error> {
        std::str::from_utf8(&self.0)
    }
}
impl SorobanValue for ExecutableTag {
    fn to_scval(&self) -> Result<ScVal> {
        self.0
            .clone()
            .try_into()
            .map(|v| ScVal::ExecutableTag(ScString(v)))
            .map_err(invalid_xdr)
    }
    fn from_scval(value: &ScVal) -> Result<Self> {
        match value {
            ScVal::ExecutableTag(s) => Ok(Self(s.0.as_slice().to_vec())),
            _ => Err(mismatch("executableTag", value)),
        }
    }
}
