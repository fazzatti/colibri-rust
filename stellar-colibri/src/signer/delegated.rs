use super::*;
use crate::auth::{address_credentials, is_delegated};
use serde_json::json;

/// A node in a CAP-71 signing tree. Nodes may be represented entirely by
/// delegates. Sibling order is canonical, independent of construction order.
#[derive(Clone)]
pub struct DelegatedSigner {
    address: ScAddress,
    signer: Option<Arc<dyn AuthEntrySigner>>,
    children: Vec<Self>,
}
impl DelegatedSigner {
    /// Create a delegate node without a signer or children.
    pub fn new(address: ScAddress) -> Self {
        Self {
            address,
            signer: None,
            children: vec![],
        }
    }
    /// Provide the capability responsible for signing at this address.
    #[must_use]
    pub fn with_signer(mut self, signer: impl AuthEntrySigner + 'static) -> Self {
        self.signer = Some(Arc::new(signer));
        self
    }
    /// Replace the children, sorting by address and rejecting duplicate siblings.
    pub fn with_delegates(mut self, mut delegates: Vec<Self>) -> Result<Self> {
        delegates.sort_by(|a, b| a.address.cmp(&b.address));
        if let Some(repeated) = delegates
            .windows(2)
            .find(|pair| pair[0].address == pair[1].address)
        {
            return Err(SIG_DEL_001.data(json!({"address":self.address.to_string(),"delegate":repeated[0].address.to_string()})));
        }
        self.children = delegates;
        Ok(self)
    }
    /// Address represented by this node.
    pub fn address(&self) -> &ScAddress {
        &self.address
    }
    /// Direct children in canonical address order.
    pub fn nested_delegates(&self) -> &[Self] {
        &self.children
    }
    fn nodes(&self) -> Result<VecM<SorobanDelegateSignature>> {
        self.children
            .iter()
            .map(|c| {
                c.nodes().map(|nested_delegates| SorobanDelegateSignature {
                    address: c.address.clone(),
                    signature: ScVal::Void,
                    nested_delegates,
                })
            })
            .collect::<Result<Vec<_>>>()
            .and_then(|nodes| nodes.try_into().map_err(Into::into))
    }
    /// Preserve an existing delegate tree or create a fresh unsigned tree with the
    /// requested expiry.
    pub fn prepare(
        &self,
        entry: &SorobanAuthorizationEntry,
        until: u32,
    ) -> Result<SorobanAuthorizationEntry> {
        if is_delegated(entry) {
            return Ok(entry.clone());
        }
        let mut top = address_credentials(entry)
            .cloned()
            .ok_or_else(|| SIG_DEL_002.failure())?;
        top.signature_expiration_ledger = until;
        top.signature = ScVal::Void;
        self.nodes().map(|delegates| SorobanAuthorizationEntry {
            root_invocation: entry.root_invocation.clone(),
            credentials: SorobanCredentials::AddressWithDelegates(
                SorobanAddressCredentialsWithDelegates {
                    address_credentials: top,
                    delegates,
                },
            ),
        })
    }
}
impl Targeted for DelegatedSigner {
    fn signs_for(&self, target: &ScAddress) -> bool {
        self.address == *target
    }
}
#[async_trait]
impl AuthEntrySigner for DelegatedSigner {
    async fn sign_auth_entry(
        &self,
        entry: &SorobanAuthorizationEntry,
        until: u32,
        passphrase: &str,
        for_address: Option<&ScAddress>,
    ) -> Result<SorobanAuthorizationEntry> {
        let mut result = self.prepare(entry, until)?;
        let mut stack = vec![(self, for_address.unwrap_or(&self.address))];
        while let Some((node, target)) = stack.pop() {
            if let Some(signer) = &node.signer {
                result = signer
                    .sign_auth_entry(&result, until, passphrase, Some(target))
                    .await
                    .map_err(|e| {
                        if e.code.starts_with("SIG_DEL_") {
                            e
                        } else {
                            SIG_DEL_003
                                .data(json!({"address":target.to_string()}))
                                .with_cause(e)
                        }
                    })?;
            }
            stack.extend(
                node.children
                    .iter()
                    .rev()
                    .map(|child| (child, &child.address)),
            );
        }
        Ok(result)
    }
}
