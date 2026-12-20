use super::*;
use crate::async_trait;

/// Auth entries can carry arbitrary contract-defined signature payloads.
#[derive(Clone, Debug)]
pub struct ContractAuthContext {
    /// Last authorization ledger requested from the contract wallet.
    pub valid_until_ledger_seq: u32,
    /// Network passphrase for this challenge.
    pub network_passphrase: String,
}
/// Application callback for contract-specific challenge authorization.
#[async_trait]
pub trait ContractAuthHandler: Send + Sync {
    /// Return the authorized entry, preserving the challenge’s invocation and network
    /// binding.
    async fn authorize(
        &self,
        entry: SorobanAuthorizationEntry,
        context: ContractAuthContext,
    ) -> Result<SorobanAuthorizationEntry>;
}
#[async_trait]
impl<F, Fut> ContractAuthHandler for F
where
    F: Fn(SorobanAuthorizationEntry, ContractAuthContext) -> Fut + Send + Sync,
    Fut: Future<Output = Result<SorobanAuthorizationEntry>> + Send,
{
    async fn authorize(
        &self,
        entry: SorobanAuthorizationEntry,
        context: ContractAuthContext,
    ) -> Result<SorobanAuthorizationEntry> {
        self(entry, context).await
    }
}
/// A wallet can replace the entire client entry. Enforcing simulation checks
/// the result against the deployed account's policy before exchange.
#[derive(Clone)]
pub struct ContractAuth<'a>(Arc<dyn ContractAuthHandler + 'a>);
impl<'a> ContractAuth<'a> {
    /// Construct a contract wallet adapter from an async function consuming the entire
    /// entry.
    pub fn custom<F, Fut>(handler: F) -> Self
    where
        F: Fn(SorobanAuthorizationEntry, ContractAuthContext) -> Fut + Send + Sync + 'a,
        Fut: Future<Output = Result<SorobanAuthorizationEntry>> + Send + 'a,
    {
        Self::from_handler(handler)
    }
    /// Use an application implementation of the authorization callback.
    pub fn from_handler(handler: impl ContractAuthHandler + 'a) -> Self {
        Self(Arc::new(handler))
    }
    /// Adapt an existing Soroban authorization signer.
    pub fn from_signer(signer: &'a dyn AuthEntrySigner) -> Self {
        Self::custom(move |entry, ctx| async move {
            signer
                .sign_auth_entry(
                    &entry,
                    ctx.valid_until_ledger_seq,
                    &ctx.network_passphrase,
                    None,
                )
                .await
        })
    }
    /// Use a local Ed25519 signer for a contract that accepts its signature layout.
    pub fn ed25519(signer: &'a LocalSigner) -> Self {
        Self::from_signer(signer)
    }
    /// Only for contracts whose authorization policy accepts an empty signature.
    pub fn none() -> Self {
        Self::custom(|entry, _| async move { Ok(entry) })
    }
    /// Invoke the wallet handler directly with an entry and signing context.
    pub async fn authorize(
        &self,
        entry: SorobanAuthorizationEntry,
        context: ContractAuthContext,
    ) -> Result<SorobanAuthorizationEntry> {
        self.0.authorize(entry, context).await
    }
}
/// Contract wallet, optional domain identity and authorization lifetime.
#[derive(Clone)]
pub struct Sep45Credentials<'a> {
    /// Capability that fills the client contract’s signature value.
    pub authorize: ContractAuth<'a>,
    /// Signer for the optional client-domain entry.
    pub client_domain_signer: Option<&'a dyn AuthEntrySigner>,
    /// Requested lifetime in ledgers, capped by the server’s expiration.
    pub authorization_validity_ledgers: u32,
}
impl<'a> Sep45Credentials<'a> {
    /// Configure a wallet with a default lifetime of six ledgers.
    pub fn new(authorize: ContractAuth<'a>) -> Self {
        Self {
            authorize,
            client_domain_signer: None,
            authorization_validity_ledgers: 6,
        }
    }
    /// Add the capability advertised by the client domain.
    #[must_use]
    pub fn with_domain_signer<'b>(self, signer: &'b dyn AuthEntrySigner) -> Sep45Credentials<'b>
    where
        'a: 'b,
    {
        let mut result: Sep45Credentials<'b> = self;
        result.client_domain_signer = Some(signer);
        result
    }
    /// Request a positive ledger lifetime for the authorization entries.
    #[must_use]
    pub fn with_validity(mut self, ledgers: u32) -> Self {
        self.authorization_validity_ledgers = ledgers;
        self
    }
}
fn set_expiration(entry: &mut SorobanAuthorizationEntry, until: u32) -> Result<()> {
    let SorobanCredentials::Address(c) = &mut entry.credentials else {
        return Err(SEP45_CHAL_UNSUPPORTED_CREDENTIAL_TYPE.failure());
    };
    c.signature_expiration_ledger = until;
    Ok(())
}
fn handler_error(error: ColibriError) -> ColibriError {
    if error.code.starts_with("SEP45_") {
        error
    } else {
        SEP45_AUTH_HANDLER_FAILED.caused_by(error)
    }
}
/// Check the selected signer against the discovered domain key and authorize its entry.
/// The subsequent enforcing simulation validates the returned authorization.
pub async fn sign_sep45_client_domain_entry(
    entry: &SorobanAuthorizationEntry,
    signer: &dyn AuthEntrySigner,
    expected: &AccountId,
    until: u32,
    passphrase: &str,
) -> Result<SorobanAuthorizationEntry> {
    let mut entry = entry.clone();
    set_expiration(&mut entry, until)?;
    let address = ScAddress::Account(expected.clone());
    if auth::address_credentials(&entry)
        .expect("legacy address")
        .address
        != address
        || !signer.signs_for(&address)
    {
        return Err(
            SEP45_CHAL_CLIENT_DOMAIN_SIGNING_KEY.data(json!({"expected":expected.to_string()}))
        );
    }
    signer
        .sign_auth_entry(&entry, until, passphrase, None)
        .await
        .map_err(handler_error)
}
async fn authorize_domain(
    entries: &mut AuthorizationEntries,
    verified: &VerifiedSep45Challenge,
    credentials: &Sep45Credentials<'_>,
    until: u32,
) -> Result<()> {
    if let (Some(index), Some(account)) = (
        verified.client_domain_entry_index,
        &verified.client_domain_account,
    ) {
        let signer = credentials
            .client_domain_signer
            .ok_or_else(|| SEP45_AUTH_CLIENT_DOMAIN_SIGNER_MISSING.failure())?;
        entries.iter_mut().into_slice()[index] = sign_sep45_client_domain_entry(
            &entries[index],
            signer,
            account,
            until,
            &verified.server.network_passphrase,
        )
        .await?;
    }
    Ok(())
}
impl Sep45Client {
    /// Recheck the server and ledger, obtain the wallet’s authorized entry and sign any
    /// required domain entry.
    pub async fn authorize_challenge(
        &self,
        challenge: &Sep45Challenge,
        credentials: &Sep45Credentials<'_>,
    ) -> Result<Sep45AuthorizedChallenge> {
        self.check(challenge)?;
        let validity = credentials.authorization_validity_ledgers;
        if validity == 0 {
            return Err(SEP45_AUTH_INVALID_VALIDITY.failure());
        }
        let latest = latest(&self.rpc).await?;
        let expiration = challenge.server_expiration_ledger();
        verify::check_expiration(latest, expiration)?;
        let until = crate::kernel::server_limited_expiry(latest, validity, expiration);
        let verified = challenge.verified();
        let mut entries = challenge.entries().clone();
        let index = verified.client_entry_index;
        let mut entry = entries[index].clone();
        set_expiration(&mut entry, until).expect("the verified client entry is a legacy address");
        let context = ContractAuthContext {
            valid_until_ledger_seq: until,
            network_passphrase: verified.server.network_passphrase.clone(),
        };
        entries.iter_mut().into_slice()[index] = credentials
            .authorize
            .authorize(entry, context)
            .await
            .map_err(|cause| SEP45_AUTH_HANDLER_FAILED.caused_by(cause))?;
        authorize_domain(&mut entries, verified, credentials, until).await?;
        encode_sep45_authorization_entries(&entries)
            .map_err(|e| SEP45_AUTH_INVALID_RETURNED_ENTRY.caused_by(e))
            .map(|xdr| Sep45AuthorizedChallenge {
                original: challenge.clone(),
                entries: Arc::new(entries),
                xdr: xdr.into(),
                until,
            })
    }
}
