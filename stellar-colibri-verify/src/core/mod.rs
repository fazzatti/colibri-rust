//! Pure recipe, metadata, policy, evidence and comparison operations.
use super::*;
mod input;
mod limits;
mod metadata;
mod recipe;
mod redaction;
pub use input::*;
pub use limits::*;
pub use metadata::*;
pub use recipe::*;
pub use redaction::*;
/// Replaceable acceptance checks for commands, options, images and downloads.
pub mod policy;
pub use policy::*;

mod compare;
pub use compare::compare_wasm_bytes;
/// Compute the lowercase hexadecimal SHA-256 digest of the supplied bytes.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(stellar_colibri::hash(bytes))
}

/// Verifier package version embedded in evidence.
pub const BUILD_VERIFICATION_PACKAGE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Enumerate the stable verification error identifiers.
pub fn verification_error_codes() -> impl Iterator<Item = ErrorCode> {
    codes::ALL
        .iter()
        .copied()
        .filter(|e| e.source == "@colibri/build-verification")
}
mod evidence;
pub use evidence::*;
mod report;
pub use report::*;
