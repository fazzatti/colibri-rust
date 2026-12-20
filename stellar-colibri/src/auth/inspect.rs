use super::*;

/// Parsed fields of a standard Ed25519 contract signature record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ed25519Signature {
    /// Public key claimed by the record.
    pub public_key: AccountId,
    /// Raw signature bytes. Parsing alone does not establish validity.
    pub signature: [u8; 64],
}

/// View of one root or delegate in the credential tree.
#[derive(Debug, PartialEq, Eq)]
pub struct SignerInfo<'a> {
    /// Address responsible for this node.
    pub address: &'a ScAddress,
    /// Whether a nonempty signature value is present.
    pub signed: bool,
    /// Ed25519 records when the entire value has the standard layout.
    pub signatures: Option<Vec<Ed25519Signature>>,
    /// Original signature value, including custom contract encodings.
    pub raw_signature: &'a ScVal,
}
/// Borrowed invocation and the observable state of its authorization tree.
#[derive(Debug, PartialEq, Eq)]
pub struct AuthorizationInfo<'a> {
    /// Discriminant of the original credentials.
    pub credential_type: SorobanCredentialsType,
    /// Top-level signer, absent for source-account credentials.
    pub address: Option<&'a ScAddress>,
    /// Replay protection value from the address credentials.
    pub nonce: Option<i64>,
    /// Last valid ledger specified in the address credentials.
    pub signature_expiration_ledger: Option<u32>,
    /// Root followed by delegates in depth-first order.
    pub signers: Vec<SignerInfo<'a>>,
    /// Whether there is at least one signer and every signer supplied a value.
    pub signed: bool,
    /// Authorized invocation including all nested calls.
    pub invocation: &'a SorobanAuthorizedInvocation,
}
/// Structural check of signature presence and expiry, independent of signature
/// verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Readiness {
    /// Whether every required value is present and the credential has yet to expire.
    pub ready: bool,
    /// Whether the supplied ledger is beyond the entry’s validity window.
    pub expired: bool,
    /// Addresses of nodes with absent or empty signatures.
    pub unsigned_by: Vec<ScAddress>,
}

fn nodes(entry: &SorobanAuthorizationEntry) -> Vec<(&ScAddress, &ScVal)> {
    let Some(c) = address_credentials(entry) else {
        return Vec::new();
    };
    let mut nodes = vec![(&c.address, &c.signature)];
    if let SorobanCredentials::AddressWithDelegates(tree) = &entry.credentials {
        let mut stack: Vec<_> = tree.delegates.iter().rev().collect();
        while let Some(node) = stack.pop() {
            nodes.push((&node.address, &node.signature));
            stack.extend(node.nested_delegates.iter().rev());
        }
    }
    nodes
}

/// Borrow raw signature values in depth-first order, including unsigned placeholders.
pub fn signatures(entry: &SorobanAuthorizationEntry) -> Vec<&ScVal> {
    nodes(entry).into_iter().map(|(_, v)| v).collect()
}
/// Treat void and absent or empty vectors as unsigned.
pub fn signature_present(value: &ScVal) -> bool {
    match value {
        ScVal::Void | ScVal::Vec(None) => false,
        ScVal::Vec(Some(v)) => !v.is_empty(),
        _ => true,
    }
}

pub(crate) fn parse_signature(value: &ScVal) -> Option<Ed25519Signature> {
    let entries = values::map_ref(value).ok()?;
    if entries.len() != 2 {
        return None;
    }
    let bytes = |name| {
        values::record_field(entries, name)
            .and_then(values::bytes_ref)
            .ok()
    };
    let public_key = account_id(bytes("public_key")?.try_into().ok()?);
    let signature = bytes("signature")?.try_into().ok()?;
    Some(Ed25519Signature {
        public_key,
        signature,
    })
}
/// Parse a vector of standard key and signature records. Custom layouts return `None`.
pub fn parse_signatures(signature: &ScVal) -> Option<Vec<Ed25519Signature>> {
    match signature {
        ScVal::Vec(None) => Some(vec![]),
        ScVal::Vec(Some(v)) => v.iter().map(parse_signature).collect(),
        _ => None,
    }
}

/// Inspect root and nested signers in depth-first order, without cloning the invocation.
pub fn inspect(entry: &SorobanAuthorizationEntry) -> AuthorizationInfo<'_> {
    let c = address_credentials(entry);
    let signers: Vec<_> = nodes(entry)
        .into_iter()
        .map(|(address, raw_signature)| SignerInfo {
            address,
            raw_signature,
            signed: signature_present(raw_signature),
            signatures: parse_signatures(raw_signature),
        })
        .collect();
    AuthorizationInfo {
        credential_type: entry.credentials.discriminant(),
        address: c.map(|v| &v.address),
        nonce: c.map(|v| v.nonce),
        signature_expiration_ledger: c.map(|v| v.signature_expiration_ledger),
        signed: !signers.is_empty() && signers.iter().all(|s| s.signed),
        signers,
        invocation: &entry.root_invocation,
    }
}
/// Check expirations and collect missing signatures without contacting a network.
pub fn check_readiness(entry: &SorobanAuthorizationEntry, current_ledger: u32) -> Readiness {
    let expired = address_credentials(entry)
        .is_some_and(|v| crate::kernel::expired(current_ledger, v.signature_expiration_ledger));
    let unsigned_by: Vec<_> = nodes(entry)
        .into_iter()
        .filter(|(_, v)| !signature_present(v))
        .map(|(a, _)| a.clone())
        .collect();
    Readiness {
        ready: !expired && unsigned_by.is_empty(),
        expired,
        unsigned_by,
    }
}
