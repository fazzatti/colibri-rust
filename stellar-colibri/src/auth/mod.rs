//! Authorization entries, signature inspection and classic threshold rules.
//!
//! Signature presence and readiness are structural checks. A contract account
//! may interpret arbitrary ScVals and is the authority on its signing policy.
use crate::{
    Result,
    error::codes::*,
    hash,
    strkey::{account_id, public_key},
    values, wire,
    xdr::*,
};

mod inspect;
mod params;
mod requirements;
pub use inspect::*;
pub use params::*;
pub use requirements::*;

/// Borrow the root credentials for legacy, V2 or delegated entries. Source accounts
/// return `None`.
pub fn address_credentials(
    entry: &SorobanAuthorizationEntry,
) -> Option<&SorobanAddressCredentials> {
    match &entry.credentials {
        SorobanCredentials::SourceAccount => None,
        SorobanCredentials::Address(v) | SorobanCredentials::AddressV2(v) => Some(v),
        SorobanCredentials::AddressWithDelegates(v) => Some(&v.address_credentials),
    }
}
fn entry_text(entry: &SorobanAuthorizationEntry) -> String {
    wire::soft_xdr(|| wire::base64(entry))
}
/// Extract the top-level address discriminant, rejecting source-account credentials.
pub fn address_type(entry: &SorobanAuthorizationEntry) -> Result<ScAddressType> {
    address_credentials(entry)
        .map(|v| v.address.discriminant())
        .ok_or_else(|| {
            wire::diagnostics::AuthField::MissingAddressTypeCredentials.error(&entry_text(entry))
        })
}
/// Require a top-level account or contract address suitable for signing.
pub fn address_signer(entry: &SorobanAuthorizationEntry) -> Result<&ScAddress> {
    let signer = &address_credentials(entry)
        .ok_or_else(|| {
            wire::diagnostics::AuthField::MissingSignerCredentials.error(&entry_text(entry))
        })?
        .address;
    match signer {
        ScAddress::Account(_) | ScAddress::Contract(_) => Ok(signer),
        _ => Err(wire::diagnostics::invalid_signer(
            &entry_text(entry),
            &signer.to_string(),
        )),
    }
}
/// Read the signer from a base64 authorization entry supplied by a wallet.
/// Decoding failures retain the underlying XDR error in the source chain.
pub fn address_signer_from_xdr(entry: &str) -> Result<ScAddress> {
    let auth = wire::from_base64(entry).map_err(|e| {
        wire::diagnostics::AuthField::Signer
            .error(entry)
            .with_cause(e)
    })?;
    address_signer(&auth).cloned()
}

/// Inspect an encoded authorization entry without interpreting a signature.
pub fn address_type_from_xdr(entry: &str) -> Result<ScAddressType> {
    let auth = wire::from_base64(entry).map_err(|e| {
        wire::diagnostics::AuthField::AddressType
            .error(entry)
            .with_cause(e)
    })?;
    address_type(&auth)
}

/// Whether any entry on this operation uses delegated credentials.
pub fn operation_has_delegated_authorization(operation: &Operation) -> bool {
    operation.auths().any(is_delegated)
}
/// Whether the entry explicitly carries a delegate tree.
pub fn is_delegated(entry: &SorobanAuthorizationEntry) -> bool {
    matches!(
        &entry.credentials,
        SorobanCredentials::AddressWithDelegates(_)
    )
}

/// Exact digest for a custom signer. V2 and delegated signatures bind the
/// top-level address to the nonce, expiry, invocation and network.
pub fn authorization_hash(
    entry: &SorobanAuthorizationEntry,
    until: u32,
    passphrase: &str,
) -> Result<[u8; 32]> {
    let c = address_credentials(entry).ok_or_else(|| {
        wire::diagnostics::AuthField::MissingSignerCredentials.error(&entry_text(entry))
    })?;
    let network_id = Hash(hash(passphrase));
    let nonce = c.nonce;
    let invocation = entry.root_invocation.clone();
    let preimage = if matches!(entry.credentials, SorobanCredentials::Address(_)) {
        HashIdPreimage::SorobanAuthorization(HashIdPreimageSorobanAuthorization {
            network_id,
            nonce,
            signature_expiration_ledger: until,
            invocation,
        })
    } else {
        HashIdPreimage::SorobanAuthorizationWithAddress(
            HashIdPreimageSorobanAuthorizationWithAddress {
                network_id,
                nonce,
                signature_expiration_ledger: until,
                invocation,
                address: c.address.clone(),
            },
        )
    };
    wire::encode(&preimage).map(hash)
}

/// Encode an Ed25519 signature using the canonical two-field Soroban record.
pub fn ed25519_signature(account: &AccountId, signature: [u8; 64]) -> ScVal {
    // Both field names and both fixed-size byte arrays fit their XDR bounds.
    let key = values::bytes(public_key(account)).expect("32-byte key");
    let signature = values::bytes(signature).expect("64-byte signature");
    let data = values::record([("public_key", key), ("signature", signature)])
        .expect("two distinct symbols");
    values::vector(vec![data]).expect("one signature record")
}

/// Applies a custom signature to the root or every matching delegate,
/// retaining signatures in unrelated nodes. The input is never modified.
pub fn authorize_entry(
    entry: &SorobanAuthorizationEntry,
    until: u32,
    passphrase: &str,
    for_address: Option<&ScAddress>,
    sign: impl FnOnce([u8; 32]) -> Result<ScVal>,
) -> Result<SorobanAuthorizationEntry> {
    if address_credentials(entry).is_none() {
        return Ok(entry.clone());
    }
    authorization_hash(entry, until, passphrase)
        .and_then(sign)
        .and_then(|signature| with_signature(entry, until, for_address, signature))
}

/// Attach the output of an offline signing round, including a custom account's payload.
pub fn with_signature(
    entry: &SorobanAuthorizationEntry,
    until: u32,
    for_address: Option<&ScAddress>,
    signature: ScVal,
) -> Result<SorobanAuthorizationEntry> {
    let mut updated = entry.clone();
    let mut matched = false;
    let root = match &mut updated.credentials {
        SorobanCredentials::SourceAccount => return Ok(updated),
        SorobanCredentials::Address(c) | SorobanCredentials::AddressV2(c) => c,
        SorobanCredentials::AddressWithDelegates(c) => {
            if let Some(target) = for_address {
                matched = set_delegates(&mut c.delegates, target, &signature);
            }
            &mut c.address_credentials
        }
    };
    root.signature_expiration_ledger = until;
    if for_address.is_none_or(|a| a == &root.address) {
        root.signature = signature;
        matched = true;
    }
    if !matched {
        return Err(HLP_XDR_03.error("No credential node for the requested address"));
    }
    Ok(updated)
}

fn set_delegates(
    nodes: &mut VecM<SorobanDelegateSignature>,
    target: &ScAddress,
    signature: &ScVal,
) -> bool {
    let mut matched = false;
    for node in nodes.iter_mut() {
        if &node.address == target {
            node.signature = signature.clone();
            matched = true;
        }
        matched |= set_delegates(&mut node.nested_delegates, target, signature);
    }
    matched
}
