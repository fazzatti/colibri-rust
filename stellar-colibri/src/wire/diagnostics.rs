//! Typed diagnostics for adapters that read untyped XDR data. These constructors
//! also work for RPC and wallet libraries using a different XDR representation.
//! Include only public data when creating diagnostic metadata.
use crate::{ColibriError, ErrorCode, error::codes::*};
use serde_json::json;
fn unknown(code: ErrorCode, label: &str, kind: &str, details: &str) -> ColibriError {
    code.error(format!("Unknown {label} type: {kind}"))
        .with_details(details)
        .with_data(json!({"assetType":kind}))
}
/// Report an unsupported asset discriminant.
pub fn asset(kind: &str) -> ColibriError {
    unknown(
        HLP_XDR_05,
        "asset",
        kind,
        "Expected native, credit alphanum4 or credit alphanum12",
    )
}
/// Report an unsupported change-trust asset variant.
pub fn change_trust_asset(kind: &str) -> ColibriError {
    unknown(
        HLP_XDR_06,
        "ChangeTrustAsset",
        kind,
        "Expected native, credit or pool share",
    )
}
/// Report an unsupported ledger trustline asset variant.
pub fn trustline_asset(kind: &str) -> ColibriError {
    unknown(
        HLP_XDR_12,
        "TrustLineAsset",
        kind,
        "Expected native, credit or pool share",
    )
}
/// Report a muxed-account discriminant that cannot be converted.
pub fn muxed_account(kind: &str) -> ColibriError {
    unknown(
        HLP_XDR_07,
        "muxed account",
        kind,
        "Expected keyTypeEd25519 or keyTypeMuxedEd25519",
    )
}
/// Describe malformed XDR with a caller-provided reason.
pub fn invalid(reason: &str) -> ColibriError {
    HLP_XDR_08
        .error(format!("Failed to parse XDR: {reason}"))
        .with_details("The provided XDR data could not be parsed")
        .with_data(json!({}))
}
/// Identify which input failed conversion to the requested protocol type.
pub fn conversion(input: &str, ty: &str) -> ColibriError {
    HLP_XDR_09
        .error(format!("Failed to parse XDR as {ty}"))
        .with_details(format!("Could not parse {input} input as {ty}"))
        .with_data(
            json!({"valueType":input,"xdrType":ty,"value":{"valueType":input,"xdrTypeName":ty}}),
        )
}
/// A discriminator for which part of an external authorization entry failed.
#[derive(Debug, Copy, Clone)]
pub enum AuthField {
    /// Decoding the authorization entry to retrieve the address discriminant failed.
    AddressType,
    /// Decoding the authorization entry to retrieve the signer failed.
    Signer,
    /// Reading the signer’s credentials failed.
    SignerCredentials,
    /// Signer lookup requires address credentials.
    MissingSignerCredentials,
    /// Reading credentials to identify the address type failed.
    AddressTypeCredentials,
    /// Address type lookup requires address credentials.
    MissingAddressTypeCredentials,
}
impl AuthField {
    /// Construct a diagnostic containing the encoded authorization entry.
    pub fn error(self, entry: &str) -> ColibriError {
        let (code, what, details) = match self {
            Self::AddressType => (
                HLP_XDR_01,
                "Failed to get address type from SorobanAuthorizationEntry",
                "Could not extract address type from the authorization entry credentials",
            ),
            Self::Signer => (
                HLP_XDR_02,
                "Failed to get signer from SorobanAuthorizationEntry",
                "Could not extract signer address from the authorization entry",
            ),
            Self::SignerCredentials => (
                HLP_XDR_13,
                "Failed to get address credentials for SorobanAuthorizationEntry signer",
                "Could not read the authorization entry credentials required to extract its signer",
            ),
            Self::MissingSignerCredentials => (
                HLP_XDR_14,
                "Missing address credentials for SorobanAuthorizationEntry signer",
                "The authorization entry does not contain address credentials from which a signer can be extracted",
            ),
            Self::AddressTypeCredentials => (
                HLP_XDR_15,
                "Failed to get address credentials for SorobanAuthorizationEntry address type",
                "Could not read the authorization entry credentials required to extract its address type",
            ),
            Self::MissingAddressTypeCredentials => (
                HLP_XDR_16,
                "Missing address credentials for SorobanAuthorizationEntry address type",
                "The authorization entry does not contain address credentials from which an address type can be extracted",
            ),
        };
        code.error(what)
            .with_details(details)
            .with_data(json!({"value":{"authEntryXDR":entry}}))
    }
}
/// Describe a decoded address that cannot act as an authorization signer.
pub fn invalid_signer(entry: &str, signer: &str) -> ColibriError {
    HLP_XDR_03
        .error("Invalid signer address extracted from SorobanAuthorizationEntry")
        .with_details(
            "Expected a valid Ed25519 public key or contract ID, but got an invalid address",
        )
        .with_data(json!({"value":{"authEntryXDR":entry,"signer":signer}}))
}
/// Record the encoded transaction result that failed to decode.
pub fn transaction_result(raw: &str) -> ColibriError {
    HLP_XDR_04
        .error("Unexpected format of TransactionResult XDR")
        .with_details(
            "The TransactionResult XDR does not match the expected format for error parsing",
        )
        .with_data(json!({"value":{"errorResultXDR":raw}}))
}
/// Identify a known Soroban value unsupported by the requested conversion.
pub fn unsupported_value(kind: &str) -> ColibriError {
    HLP_XDR_10
        .error(format!("Unsupported ScVal type: {kind}"))
        .with_details("The ScVal type has no supported native representation")
        .with_data(json!({"value":{"scValType":kind}}))
}
/// Identify a Soroban value discriminant the decoder does not recognize.
pub fn unknown_value(kind: &str) -> ColibriError {
    HLP_XDR_11
        .error(format!("Unknown ScVal type: {kind}"))
        .with_details("The ScVal type is not recognized")
        .with_data(json!({"value":{"scValType":kind}}))
}
/// Read the wire discriminant for error reporting without assuming its value.
pub(crate) fn discriminant(bytes: &[u8]) -> String {
    bytes
        .first_chunk()
        .map(|b| i32::from_be_bytes(*b).to_string())
        .unwrap_or_else(|| "missing".into())
}
