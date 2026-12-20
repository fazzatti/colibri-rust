//! Shape checks for untyped inputs. Use the typed constructors to validate
//! checksums, numeric ranges and network configuration before signing.
use crate::NetworkType;
pub use crate::{
    event::is_event_id,
    helpers::{is_bounded, is_non_blank, is_truthy},
    strkey::StrKeyType,
};
use serde::Deserialize;
pub use serde_json::Value;

/// A non-null JSON scalar or container. Represent a missing key with `Option`.
pub fn is_defined(value: &Value) -> bool {
    !value.is_null()
}

/// Test a legacy decimal ID's spelling. For the full range check use
/// [NativeAccount::parse_muxed_address](crate::NativeAccount::parse_muxed_address).
pub fn is_muxed_id(text: &str) -> bool {
    text == "0"
        || ((1..=20).contains(&text.len())
            && !text.starts_with('0')
            && text.bytes().all(|b| b.is_ascii_digit()))
}

/// A signing weight must be an integer that fits in a byte.
pub fn is_signing_threshold(value: &Value) -> bool {
    value
        .as_f64()
        .is_some_and(|v| (0.0..=255.0).contains(&v) && v.fract() == 0.0)
}

/// Recognize the network type tag and the presence of a passphrase.
/// Use [NetworkConfig::from_json](crate::NetworkConfig::from_json) for validation.
pub fn is_network_config(value: &Value) -> bool {
    value.get("networkPassphrase").is_some()
        && value
            .get("type")
            .is_some_and(|tag| NetworkType::deserialize(tag).is_ok())
}

/// A lowercase SHA-256 digest in hexadecimal.
pub fn is_wasm_hash(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Non-empty ASCII letters and digits, as in classic asset codes.
pub fn is_alphanumeric(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// The Colibri ASCII domain pattern. This is a format hint for forms and
/// does not resolve the name or authorize an HTTP request.
pub fn is_domain(text: &str) -> bool {
    let Some((name, suffix)) = text.rsplit_once('.') else {
        return false;
    };
    suffix.len() >= 2
        && suffix.bytes().all(|b| b.is_ascii_alphabetic())
        && name.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}
