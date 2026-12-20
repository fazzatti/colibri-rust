//! SEP-10 challenge, verification, sequential wallet signing and exchange.
//! The challenge and signed state expose shared, immutable transactions.
use super::{
    Anchor, CancellationToken, Protocol, ServerIdentity, WebAuthConfig, WebAuthOptions,
    WebAuthToken, context,
};
use crate::{
    ColibriError, EnvelopeSigner, Result, error::codes::*, signer, transaction as tx, wire, xdr::*,
};
use serde_json::json;
use std::sync::Arc;
mod verify;
pub use verify::{has_sep10_client_domain_operation, verify_sep10_challenge};
mod signing;
pub use signing::{sep10_signer_key, sign_sep10_transaction};

/// Parameters bound to an account authentication challenge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sep10Request {
    /// G or M account to authenticate.
    pub account: MuxedAccount,
    /// Optional ID memo, permitted only for G addresses.
    pub memo: Option<u64>,
    /// Client domain requesting a separate signature.
    pub client_domain: Option<String>,
}
impl Sep10Request {
    /// Request a challenge without a memo or client domain.
    pub fn new(account: impl Into<MuxedAccount>) -> Self {
        Self {
            account: account.into(),
            memo: None,
            client_domain: None,
        }
    }
    fn validate(&self) -> Result<()> {
        if self.memo.is_some() && matches!(self.account, MuxedAccount::MuxedEd25519(_)) {
            return Err(context(
                WEBAUTH_OPTION_MISMATCH.error("A muxed account cannot include a memo"),
                Protocol::Sep10,
            ));
        }
        Ok(())
    }
}
/// Independent facts required to validate an encoded SEP-10 challenge.
#[derive(Clone, Debug)]
pub struct Sep10Verification {
    /// Expected server, domains and signing network.
    pub server: ServerIdentity,
    /// Original request including any memo and client domain.
    pub request: Sep10Request,
    /// Public key discovered for the requested client domain.
    pub client_domain_account: Option<AccountId>,
    /// Verification time expressed in Unix seconds.
    pub now: u64,
}
/// Successful verification binds these fields to a server-signed transaction.
#[derive(Clone, Debug)]
pub struct VerifiedSep10Challenge {
    /// Server identity that signed this challenge.
    pub server: ServerIdentity,
    /// Account confirmed by the challenge operations.
    pub account: MuxedAccount,
    /// Verified ID memo, if present.
    pub memo: Option<u64>,
    /// Verified client domain, if requested.
    pub client_domain: Option<String>,
    /// Account responsible for the client-domain signature.
    pub client_domain_account: Option<AccountId>,
    /// Validity interval carried by the challenge.
    pub time_bounds: TimeBounds,
}
/// Verified server transaction retained unchanged for one or more wallet prompts.
#[derive(Clone, Debug)]
pub struct Sep10Challenge {
    verified: Arc<VerifiedSep10Challenge>,
    transaction: Arc<TransactionEnvelope>,
    xdr: Arc<str>,
}
impl Sep10Challenge {
    /// Borrow the verified challenge context.
    pub fn verified(&self) -> &VerifiedSep10Challenge {
        &self.verified
    }
    /// Borrow the original transaction with the server signature.
    pub fn transaction(&self) -> &TransactionEnvelope {
        &self.transaction
    }
    /// Borrow the server-provided base64 challenge.
    pub fn to_xdr(&self) -> &str {
        &self.xdr
    }
    /// Borrow the authenticated account including any muxed ID.
    pub fn account(&self) -> &MuxedAccount {
        &self.verified.account
    }
    /// Return the verified request memo.
    pub fn memo(&self) -> Option<u64> {
        self.verified.memo
    }
    /// Borrow the verified client domain if present.
    pub fn client_domain(&self) -> Option<&str> {
        self.verified.client_domain.as_deref()
    }
    /// Borrow the expected client-domain signer.
    pub fn client_domain_account(&self) -> Option<&AccountId> {
        self.verified.client_domain_account.as_ref()
    }
    /// Inspect the validity window before a wallet interaction.
    pub fn time_bounds(&self) -> &TimeBounds {
        &self.verified.time_bounds
    }
    /// Network passphrase under which the challenge signature was verified.
    pub fn network_passphrase(&self) -> &str {
        &self.verified.server.network_passphrase
    }
}
/// Verified challenge with the account and any client-domain signatures appended.
#[derive(Clone)]
pub struct Sep10SignedChallenge {
    original: Sep10Challenge,
    transaction: Arc<TransactionEnvelope>,
    xdr: Arc<str>,
}
impl Sep10SignedChallenge {
    /// Borrow the context bound to the original challenge.
    pub fn verified(&self) -> &VerifiedSep10Challenge {
        self.original.verified()
    }
    /// Borrow the original server-signed challenge.
    pub fn original(&self) -> &Sep10Challenge {
        &self.original
    }
    /// Borrow the complete signed transaction for inspection.
    pub fn transaction(&self) -> &TransactionEnvelope {
        &self.transaction
    }
    /// Borrow the signed base64 challenge to submit to the authentication endpoint.
    pub fn to_xdr(&self) -> &str {
        &self.xdr
    }
}

/// Wallets and cancellation policy for a SEP-10 exchange.
#[derive(Clone)]
pub struct Sep10Credentials<'a> {
    /// Account signers in prompt order.
    pub signers: Vec<&'a dyn EnvelopeSigner>,
    /// Independent signer for the optional client-domain operation.
    pub client_domain_signer: Option<&'a dyn EnvelopeSigner>,
    /// Cancellation signal checked around prompts and submission.
    pub signal: CancellationToken,
}
impl<'a> Sep10Credentials<'a> {
    /// Start with one account signer and a fresh cancellation token.
    pub fn new(signer: &'a dyn EnvelopeSigner) -> Self {
        Self {
            signers: vec![signer],
            client_domain_signer: None,
            signal: CancellationToken::new(),
        }
    }
    /// Append another account signing capability for multisignature authentication.
    #[must_use]
    pub fn with_signer(mut self, signer: &'a dyn EnvelopeSigner) -> Self {
        self.signers.push(signer);
        self
    }
    /// Configure the signer for the requested client domain.
    #[must_use]
    pub fn with_domain_signer<'b>(self, signer: &'b dyn EnvelopeSigner) -> Sep10Credentials<'b>
    where
        'a: 'b,
    {
        let mut result: Sep10Credentials<'b> = self;
        result.client_domain_signer = Some(signer);
        result
    }
    fn check_signal(&self) -> Result<()> {
        if self.signal.is_cancelled() {
            return Err(SEP10_SIGNING_FAILED
                .error("Signing cancelled")
                .with_data(json!({"cancelled":true})));
        }
        Ok(())
    }
}
/// Account WebAuth client bound to a service, network and home domain.
#[derive(Clone)]
pub struct Sep10Client {
    anchor: Anchor,
}
impl Sep10Client {
    /// Validate the advertised account service and construct the client.
    pub fn new(config: &WebAuthConfig, options: impl Into<WebAuthOptions>) -> Result<Self> {
        let endpoint = config
            .sep10
            .as_ref()
            .ok_or_else(|| context(WEBAUTH_PROTOCOL_NOT_ADVERTISED.failure(), Protocol::Sep10))?;
        Anchor::new(config, options.into(), &endpoint.endpoint, Protocol::Sep10)
            .map(|anchor| Self { anchor })
    }
    /// URL used for both challenge and token requests.
    pub fn endpoint(&self) -> &str {
        self.anchor.url.as_str()
    }
    /// Expected signing identity and network for this client.
    pub fn server(&self) -> &ServerIdentity {
        &self.anchor.identity
    }
    /// Request a challenge, discover any client-domain key and validate the server
    /// transaction.
    pub async fn get_challenge(&self, request: &Sep10Request) -> Result<Sep10Challenge> {
        request.validate()?;
        let domain = request.client_domain.as_deref();
        let raw = self
            .anchor
            .get(
                "transaction",
                &request.account.to_string(),
                request.memo,
                domain,
            )
            .await?;
        let tx = verify::decode(&raw)?;
        let client_domain_account = if verify::has_client_domain(&tx) {
            Some(self.anchor.domain_key(domain).await?)
        } else {
            None
        };
        let input = Sep10Verification {
            request: request.clone(),
            server: self.server().clone(),
            client_domain_account,
            now: self.anchor.now(),
        };
        verify::validate(&raw, tx, &input)
    }
    fn check(&self, challenge: &Sep10Challenge) -> Result<()> {
        // The immutable envelope was verified once. Recheck its binding and clock
        // between prompts to avoid prompting for a challenge that just expired.
        if challenge.verified.server != self.anchor.identity {
            return Err(SEP10_INVALID_STATE.error("Challenge belongs to another server or network"));
        }
        verify::time(challenge.time_bounds(), self.anchor.now())
    }
    /// Recheck identity and time bounds, then send the signed challenge to the
    /// authentication service.
    pub async fn submit_challenge(&self, challenge: &Sep10SignedChallenge) -> Result<WebAuthToken> {
        self.check(challenge.original())?;
        let info = challenge.verified();
        self.anchor
            .submit(
                "transaction",
                challenge.to_xdr(),
                info.account.to_string(),
                info.memo,
                info.client_domain.clone(),
            )
            .await
    }
    /// Request, verify, sign and submit a SEP-10 challenge without sending a transaction
    /// to Stellar.
    pub async fn authenticate(
        &self,
        request: &Sep10Request,
        credentials: &Sep10Credentials<'_>,
    ) -> Result<WebAuthToken> {
        credentials.check_signal()?;
        let challenge = self.get_challenge(request).await?;
        let signed = self.sign_challenge(&challenge, credentials).await?;
        tokio::select! {
            biased;
            _ = credentials.signal.cancelled() => Err(SEP10_SIGNING_FAILED.error("Exchange cancelled").with_data(json!({"cancelled":true}))),
            result = self.submit_challenge(&signed) => result,
        }
    }
}
