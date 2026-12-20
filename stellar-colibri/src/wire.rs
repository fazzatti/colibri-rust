//! Bounded XDR codecs. Explicit limits prevent unbounded reads from a server.
use crate::{
    ColibriError, Result,
    xdr::{Limits, ReadXdr, WriteXdr},
};
use std::any::type_name;

/// Default maximum binary size for one XDR value, 64 MiB.
pub const MAX_XDR_BYTES: usize = 64 * 1024 * 1024;
/// Construct the SDK’s default depth and byte limits.
pub const fn limits() -> Limits {
    Limits {
        depth: 100,
        len: MAX_XDR_BYTES,
    }
}

/// Serialize a protocol value to bounded binary XDR.
pub fn encode<T: WriteXdr>(value: &T) -> Result<Vec<u8>> {
    value.to_xdr(limits()).map_err(Into::into)
}
/// Serialize a protocol value to standard base64 XDR.
pub fn base64<T: WriteXdr>(value: &T) -> Result<String> {
    value.to_xdr_base64(limits()).map_err(Into::into)
}

fn parse_error<T>(kind: &str, e: crate::xdr::Error) -> ColibriError {
    diagnostics::conversion(kind, type_name::<T>()).with_cause(e)
}
/// Decode one complete bounded value and reject trailing bytes.
pub fn decode<T: ReadXdr>(data: impl AsRef<[u8]>) -> Result<T> {
    T::from_xdr(data, limits()).map_err(|e| parse_error::<T>("object", e))
}
/// Decode standard base64 followed by one bounded XDR value.
pub fn from_base64<T: ReadXdr>(data: impl AsRef<str>) -> Result<T> {
    T::from_xdr_base64(data.as_ref(), limits()).map_err(|e| parse_error::<T>("string", e))
}
/// Hexadecimal XDR with lowercase digits.
pub fn to_hex<T: WriteXdr>(value: &T) -> Result<String> {
    encode(value).map(hex::encode)
}

/// Read hex XDR subject to the standard byte limit.
pub fn from_hex<T: ReadXdr>(text: &str) -> Result<T> {
    from_hex_with_limit(text, MAX_XDR_BYTES)
}

/// Apply a smaller application limit before allocating the decoded bytes.
pub fn from_hex_with_limit<T: ReadXdr>(text: &str, maximum: usize) -> Result<T> {
    let too_large = maximum.min(MAX_XDR_BYTES) * 2;
    if text.len() > too_large {
        return Err(diagnostics::conversion("string", type_name::<T>())
            .with_details("Hexadecimal XDR exceeds the configured byte limit"));
    }
    hex::decode(text)
        .map_err(|e| diagnostics::conversion("string", type_name::<T>()).with_cause(e))
        .and_then(decode)
}

/// Dynamic input for a typed object, bytes, base64 or hexadecimal XDR.
pub enum XdrInput<'a, T> {
    /// An already decoded value, moved without serialization.
    Value(T),
    /// Binary XDR for the requested type.
    Bytes(&'a [u8]),
    /// Standard base64 representation of the XDR bytes.
    Base64(&'a str),
    /// Hexadecimal representation of the XDR bytes.
    Hex(&'a str),
}
impl<T: ReadXdr> XdrInput<'_, T> {
    /// Return the supplied value or decode its indicated representation.
    pub fn resolve(self) -> Result<T> {
        match self {
            Self::Value(value) => Ok(value),
            Self::Bytes(bytes) => decode(bytes),
            Self::Base64(raw) => from_base64(raw),
            Self::Hex(raw) => from_hex(raw),
        }
    }
}
/// Best effort XDR for diagnostic output. Use [`base64()`] for protocol messages.
pub fn soft_xdr<E>(convert: impl FnOnce() -> std::result::Result<String, E>) -> String {
    convert().unwrap_or_else(|_| "Failed to convert to XDR".into())
}
pub mod diagnostics;
