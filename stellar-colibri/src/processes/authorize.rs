use super::*;

pub use crate::kernel::LedgerValidity;
use crate::kernel::{self, Expiry};
impl LedgerValidity {
    /// Resolve an absolute sequence or add a checked distance to RPC’s latest ledger.
    pub async fn resolve(self, rpc: &RpcClient) -> Result<u32> {
        let ledgers = match kernel::expiry(self) {
            Expiry::Absolute(sequence) => return Ok(sequence),
            Expiry::Relative(count) => count,
            Expiry::InvalidLedger => return Err(SAE_002.failure()),
            Expiry::InvalidDistance => return Err(SAE_003.failure()),
            Expiry::InvalidSeconds => return Err(SAE_004.failure()),
        };
        let latest = rpc
            .latest_ledger()
            .await
            .map_err(|e| SAE_005.caused_by(e))?;
        kernel::advance(latest.sequence, ledgers)
            .ok_or_else(|| SAE_002.error("Expiration exceeds the ledger sequence range"))
    }
}
/// Policy for authorizing a batch of Soroban entries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AuthOptions {
    /// Ledger validity for newly signed entries.
    pub validity: LedgerValidity,
    /// Drop source-only and unsupported unsigned entries. Missing required signers still
    /// fail.
    pub remove_unsigned: bool,
}
/// Verify immutable authorization fields after invoking a custom signer.
/// A provider can substitute a delegation tree, never a different invocation.
fn check_entry(
    original: &SorobanAuthorizationEntry,
    signed: &SorobanAuthorizationEntry,
    until: u32,
) -> Result<()> {
    let old =
        auth::address_credentials(original).expect("only address credentials sent for signing");
    let new = auth::address_credentials(signed)
        .ok_or_else(|| SAE_007.error("Signer removed address credentials"))?;
    if !kernel::same_authorization(
        old.nonce,
        new.nonce,
        old.address == new.address,
        original.root_invocation == signed.root_invocation,
        until,
        new.signature_expiration_ledger,
    ) {
        return Err(SAE_007.error("Signer changed the authorization request"));
    }
    Ok(())
}
fn find_signer<'a>(signers: &'a Signers, address: &ScAddress) -> Result<&'a dyn AuthEntrySigner> {
    for candidate in &signers.auth {
        if candidate
            .try_signs_for(address)
            .map_err(|e| SAE_000.caused_by(e))?
        {
            return Ok(candidate.as_ref());
        }
    }
    Err(SAE_006.data(json!({"requiredSigner":address.to_string()})))
}
async fn sign_one(
    entry: &SorobanAuthorizationEntry,
    address: &ScAddress,
    signers: &Signers,
    until: u32,
    passphrase: &str,
) -> Result<SorobanAuthorizationEntry> {
    let signer = find_signer(signers, address)?;
    let signed = signer
        .sign_auth_entry(entry, until, passphrase, None)
        .await
        .map_err(|e| SAE_007.caused_by(e))?;
    check_entry(entry, &signed, until)?;
    Ok(signed)
}
/// Source credentials come first, then previously signed entries and finally
/// entries signed during this pass. Partially signed delegate trees are retained.
pub async fn sign_auth_entries(
    entries: &[SorobanAuthorizationEntry],
    rpc: &RpcClient,
    signers: &Signers,
    passphrase: &str,
    options: AuthOptions,
) -> Result<Vec<SorobanAuthorizationEntry>> {
    let until = options.validity.resolve(rpc).await?;
    let mut sources = vec![];
    let mut signed = vec![];
    let mut pending = vec![];
    for entry in entries {
        let Some(c) = auth::address_credentials(entry) else {
            if !options.remove_unsigned {
                sources.push(entry.clone());
            }
            continue;
        };
        if auth::signatures(entry)
            .into_iter()
            .any(auth::signature_present)
        {
            signed.push(entry.clone());
            continue;
        }
        match &c.address {
            address @ (ScAddress::Account(_) | ScAddress::Contract(_)) => {
                pending.push(sign_one(entry, address, signers, until, passphrase).await?)
            }
            _ if !options.remove_unsigned => pending.push(entry.clone()),
            _ => {}
        }
    }
    sources.extend(signed);
    sources.extend(pending);
    Ok(sources)
}
