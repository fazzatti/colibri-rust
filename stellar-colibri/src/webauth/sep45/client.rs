use super::*;

fn rpc_client(options: &WebAuthOptions) -> Result<RpcClient> {
    if let Some(rpc) = &options.rpc {
        return Ok(rpc.clone());
    }
    options
        .network
        .require_rpc_url()
        .map(|url| RpcClient::with_transport(HttpRpc::new(url, options.http.clone())))
        .map_err(|cause| context(WEBAUTH_MISSING_RPC.caused_by(cause), Protocol::Sep45))
}
impl Sep45Client {
    /// Bind the client to a WebAuth contract, server and RPC service.
    pub fn new(config: &WebAuthConfig, options: impl Into<WebAuthOptions>) -> Result<Self> {
        let endpoint = config
            .sep45
            .as_ref()
            .ok_or_else(|| context(WEBAUTH_PROTOCOL_NOT_ADVERTISED.failure(), Protocol::Sep45))?;
        let options = options.into();
        let anchor = Anchor::new(config, options.clone(), &endpoint.endpoint, Protocol::Sep45)?;
        let rpc = rpc_client(&options)?;
        Ok(Self {
            anchor,
            contract: endpoint.contract_id.clone(),
            rpc,
        })
    }
    /// Authentication endpoint used for the challenge and submission.
    pub fn endpoint(&self) -> &str {
        self.anchor.url.as_str()
    }
    /// Expected serving identity and signing passphrase.
    pub fn server(&self) -> &ServerIdentity {
        &self.anchor.identity
    }
    /// Contract whose `web_auth_verify` invocation is permitted.
    pub fn web_auth_contract_id(&self) -> &ContractId {
        &self.contract
    }
    pub(super) fn check(&self, challenge: &Sep45Challenge) -> Result<()> {
        let v = challenge.verified();
        if self.server() != &v.server || self.contract != v.web_auth_contract_id {
            return Err(SEP45_CLI_INVALID_STATE
                .error("Challenge belongs to another server, network or contract"));
        }
        Ok(())
    }
    /// Request and validate authorization entries against the server and latest ledger.
    pub async fn get_challenge(&self, request: &Sep45Request) -> Result<Sep45Challenge> {
        let domain = request.client_domain.as_deref();
        let raw = self
            .anchor
            .get(FIELD, &request.account.to_string(), None, domain)
            .await?;
        let entries = decode_sep45_authorization_entries(&raw)?;
        let client_domain_account = if verify::has_domain(&entries) {
            Some(self.anchor.domain_key(domain).await?)
        } else {
            None
        };
        let input = Sep45Verification {
            request: request.clone(),
            server: self.server().clone(),
            web_auth_contract_id: self.contract.clone(),
            client_domain_account,
            latest_ledger: latest(&self.rpc).await?,
        };
        verify::validate(&raw, entries, &input)
    }
    /// Run enforcing simulation and check the ledger footprint before submission.
    pub async fn prepare_challenge(
        &self,
        challenge: &Sep45AuthorizedChallenge,
    ) -> Result<Sep45PreparedChallenge> {
        self.check(challenge.original())?;
        simulate_sep45_challenge(challenge, &self.rpc)
            .await
            .map(|receipt| Sep45PreparedChallenge {
                authorized: challenge.clone(),
                receipt: Arc::new(receipt),
            })
    }
    /// Submit the prepared authorization entries to the bound service for a token.
    pub async fn submit_challenge(
        &self,
        challenge: &Sep45PreparedChallenge,
    ) -> Result<WebAuthToken> {
        self.check(challenge.authorized.original())?;
        let info = challenge.authorized.verified();
        self.anchor
            .submit(
                FIELD,
                challenge.to_xdr(),
                info.account.to_string(),
                None,
                info.client_domain.clone(),
            )
            .await
    }
    /// Request, authorize, simulate and submit a SEP-45 challenge.
    pub async fn authenticate(
        &self,
        request: &Sep45Request,
        credentials: &Sep45Credentials<'_>,
    ) -> Result<WebAuthToken> {
        let challenge = self.get_challenge(request).await?;
        let authorized = self.authorize_challenge(&challenge, credentials).await?;
        let prepared = self.prepare_challenge(&authorized).await?;
        self.submit_challenge(&prepared).await
    }
}
