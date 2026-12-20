use super::*;
pub use crate::sep1::{Sep10Endpoint, Sep45Endpoint, WebAuthDiscoveryConfig as WebAuthConfig};
use crate::{AccountId, Client, NetworkConfig, RpcClient, StellarToml, sep1::StellarTomlOptions};
use std::sync::Arc;
pub use tokio_util::sync::CancellationToken;

/// Network, transport and exchange policies shared by the two WebAuth clients.
#[derive(Clone)]
pub struct WebAuthOptions {
    /// Signing identity and network endpoints.
    pub network: NetworkConfig,
    /// HTTP client for discovery, challenges and token requests.
    pub http: HttpClient,
    /// Optional injected service for SEP-45 ledger reads and simulation.
    pub rpc: Option<RpcClient>,
    /// Override the network’s plain HTTP policy for authentication services.
    pub allow_http: Option<bool>,
    /// Maximum duration for a service request, 30 seconds by default.
    pub timeout: Duration,
    /// Format of the signed challenge POST, JSON by default.
    pub submission_format: SubmissionFormat,
    /// Unix seconds. Supply a controlled clock when replaying a challenge.
    pub clock: Arc<dyn Fn() -> u64 + Send + Sync>,
}
impl WebAuthOptions {
    /// Configure a client with the default pooled HTTP transport.
    pub fn new(network: NetworkConfig) -> Result<Self> {
        HttpClient::new().map(|http| Self::with_http(network, http))
    }
    /// Reuse an existing HTTP transport with explicit network configuration.
    pub fn with_http(network: NetworkConfig, http: HttpClient) -> Self {
        Self {
            network,
            http,
            rpc: None,
            allow_http: None,
            timeout: Duration::from_secs(30),
            submission_format: SubmissionFormat::Json,
            clock: Arc::new(unix_seconds),
        }
    }
    pub(super) fn allows_http(&self) -> bool {
        self.allow_http.unwrap_or(self.network.allow_http())
    }
    pub(super) fn discovery(&self) -> StellarTomlOptions {
        StellarTomlOptions {
            timeout: self.timeout,
            allow_http: self.allows_http(),
            validate: true,
        }
    }
}
impl From<&Client> for WebAuthOptions {
    fn from(client: &Client) -> Self {
        Self {
            rpc: Some(client.rpc().clone()),
            ..Self::with_http(client.network().clone(), client.http().clone())
        }
    }
}
/// Immutable identity bound to a verified challenge, shared between protocols.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerIdentity {
    /// Domain whose authentication service is being accessed.
    pub home_domain: String,
    /// Domain expected in the challenge’s WebAuth binding.
    pub web_auth_domain: String,
    /// Signing account advertised by the home domain.
    pub server_account: AccountId,
    /// Exact network passphrase used to verify the server’s signature.
    pub network_passphrase: String,
}

pub(super) fn validate_config(config: &WebAuthConfig, options: &WebAuthOptions) -> Result<()> {
    if config.home_domain.trim_end_matches('/').trim().is_empty()
        || (config.sep10.is_none() && config.sep45.is_none())
    {
        return Err(WEBAUTH_INCOMPLETE_CONFIGURATION.failure());
    }
    if let Some(passphrase) = &config.network_passphrase
        && passphrase != options.network.passphrase()
    {
        return Err(WEBAUTH_NETWORK_MISMATCH
            .data(json!({"expected":options.network.passphrase(),"actual":passphrase})));
    }
    Ok(())
}
#[derive(Clone)]
pub(super) struct Anchor {
    pub url: Url,
    pub identity: ServerIdentity,
    pub protocol: Protocol,
    pub transport: WebAuthTransport,
    options: WebAuthOptions,
}
fn endpoint(raw: &str, allow_http: bool) -> Result<Url> {
    let url = Url::parse(raw).map_err(|e| WEBAUTH_INCOMPLETE_CONFIGURATION.caused_by(e))?;
    let permitted = matches!(url.scheme(), "https") || (allow_http && url.scheme() == "http");
    if !permitted
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        return Err(WEBAUTH_INCOMPLETE_CONFIGURATION
            .error("Expected a secure endpoint without credentials or fragment"));
    }
    Ok(url)
}
impl Anchor {
    pub fn new(
        config: &WebAuthConfig,
        options: WebAuthOptions,
        raw: &str,
        protocol: Protocol,
    ) -> Result<Self> {
        validate_config(config, &options)?;
        let url = endpoint(raw, options.allows_http()).map_err(|e| context(e, protocol))?;
        let identity = ServerIdentity {
            home_domain: config.home_domain.trim_end_matches('/').into(),
            web_auth_domain: url[url::Position::BeforeHost..url::Position::AfterPort].into(),
            server_account: config.signing_key.clone(),
            network_passphrase: options.network.passphrase().into(),
        };
        let transport = WebAuthTransport {
            http: options.http.clone(),
            timeout: options.timeout,
        };
        Ok(Self {
            url,
            identity,
            transport,
            protocol,
            options,
        })
    }
    pub fn now(&self) -> u64 {
        (self.options.clock)()
    }
    pub async fn domain_key(&self, domain: Option<&str>) -> Result<AccountId> {
        let (unexpected, discovery, key) = match self.protocol {
            Protocol::Sep10 => (
                SEP10_CHAL_CLIENT_DOMAIN_UNEXPECTED,
                SEP10_CHAL_CLIENT_DOMAIN_DISCOVERY,
                SEP10_CHAL_CLIENT_DOMAIN_SIGNING_KEY,
            ),
            Protocol::Sep45 => (
                SEP45_CHAL_CLIENT_DOMAIN_UNEXPECTED,
                SEP45_CHAL_CLIENT_DOMAIN_DISCOVERY,
                SEP45_CHAL_CLIENT_DOMAIN_SIGNING_KEY,
            ),
        };
        let domain = domain
            .filter(|s| !s.is_empty())
            .ok_or_else(|| unexpected.failure())?;
        let doc = StellarToml::fetch(domain, &self.options.http, self.options.discovery())
            .await
            .map_err(|e| discovery.data(json!({"clientDomain":domain})).with_cause(e))?;
        doc.signing_key
            .as_ref()
            .and_then(|k| k.parse().ok())
            .ok_or_else(|| key.data(json!({"clientDomain":domain})))
    }
    fn missing(&self, field: &str) -> ColibriError {
        let code = match self.protocol {
            Protocol::Sep10 => SEP10_CLIENT_REQUEST_FAILED,
            Protocol::Sep45 => SEP45_CLI_REQUEST_FAILED,
        };
        code.error(format!("Missing response field `{field}`"))
    }
    pub async fn get(
        &self,
        field: &str,
        account: &str,
        memo: Option<u64>,
        client_domain: Option<&str>,
    ) -> Result<String> {
        let mut params = vec![
            ("account", account),
            ("home_domain", &self.identity.home_domain),
        ];
        let memo = memo.map(|v| v.to_string());
        if let Some(id) = memo.as_deref() {
            params.push(("memo", id))
        }
        if let Some(domain) = client_domain {
            params.push(("client_domain", domain))
        }
        let response = self
            .transport
            .get(&self.url, &params, self.protocol)
            .await?;
        let data = response.body[field]
            .as_str()
            .ok_or_else(|| self.missing(field))?;
        if let Some(pass) = response.body.get("network_passphrase")
            && pass != &self.identity.network_passphrase
        {
            return Err(context(
                WEBAUTH_NETWORK_MISMATCH
                    .data(json!({"expected":self.identity.network_passphrase,"actual":pass})),
                self.protocol,
            ));
        }
        Ok(data.into())
    }
    pub async fn submit(
        &self,
        field: &str,
        raw: &str,
        account: String,
        memo: Option<u64>,
        domain: Option<String>,
    ) -> Result<WebAuthToken> {
        let response = self
            .transport
            .post(
                &self.url,
                field,
                raw,
                self.options.submission_format,
                self.protocol,
            )
            .await?;
        let token = response.body["token"]
            .as_str()
            .ok_or_else(|| self.missing("token"))?;
        WebAuthToken::authenticated_at(
            token,
            TokenContext {
                protocol: self.protocol,
                account,
                memo,
                home_domain: self.identity.home_domain.clone(),
                web_auth_domain: self.identity.web_auth_domain.clone(),
                client_domain: domain,
            },
            self.now(),
        )
    }
}
