use super::*;
use crate::{NetworkConfig, StellarToml};

/// Credentials for automatic protocol selection by Stellar address. A memo and
/// contract authorization handler cannot be supplied together.
#[derive(Clone)]
pub enum WebAuthCredentials<'a> {
    /// Native account credentials for a G or M address.
    Account {
        /// Envelope signer capabilities and optional client-domain signer.
        credentials: Sep10Credentials<'a>,
        /// Optional ID memo for an unmuxed address.
        memo: Option<u64>,
    },
    /// Contract authorization credentials for a C address.
    Contract(Sep45Credentials<'a>),
}
impl<'a> From<Sep10Credentials<'a>> for WebAuthCredentials<'a> {
    fn from(credentials: Sep10Credentials<'a>) -> Self {
        Self::Account {
            credentials,
            memo: None,
        }
    }
}
impl<'a> From<Sep45Credentials<'a>> for WebAuthCredentials<'a> {
    fn from(credentials: Sep45Credentials<'a>) -> Self {
        Self::Contract(credentials)
    }
}
impl<'a> WebAuthCredentials<'a> {
    /// Include a numeric ID memo on an account request.
    pub fn with_memo(credentials: Sep10Credentials<'a>, memo: u64) -> Self {
        Self::Account {
            credentials,
            memo: Some(memo),
        }
    }
}
/// WebAuth protocol router bound to one home domain and network.
#[derive(Clone)]
pub struct WebAuthClient {
    home_domain: String,
    network: NetworkConfig,
    sep10: Option<Sep10Client>,
    sep45: Option<Sep45Client>,
}
impl WebAuthClient {
    /// Validate the configuration and construct only the advertised protocol clients.
    pub fn new(config: &WebAuthConfig, options: impl Into<WebAuthOptions>) -> Result<Self> {
        let options = options.into();
        validate_config(config, &options)?;
        let sep10 = config
            .sep10
            .as_ref()
            .map(|_| Sep10Client::new(config, options.clone()))
            .transpose()?;
        let sep45 = config
            .sep45
            .as_ref()
            .map(|_| Sep45Client::new(config, options.clone()))
            .transpose()?;
        Ok(Self {
            home_domain: config.home_domain.trim_end_matches('/').into(),
            network: options.network,
            sep10,
            sep45,
        })
    }
    /// Discover protocols and signing identity in an existing SEP-1 document.
    pub fn from_toml(toml: &StellarToml, options: impl Into<WebAuthOptions>) -> Result<Self> {
        let config = toml
            .web_auth_config()
            .ok_or_else(|| WEBAUTH_INCOMPLETE_CONFIGURATION.failure())?;
        Self::new(&config, options)
    }
    /// Fetch the home domain’s configuration, validate it and construct the client.
    pub async fn from_domain(domain: &str, options: impl Into<WebAuthOptions>) -> Result<Self> {
        let options = options.into();
        let doc = StellarToml::fetch(domain, &options.http, options.discovery()).await?;
        Self::from_toml(&doc, options)
    }
    /// Home domain used for this authentication exchange.
    pub fn home_domain(&self) -> &str {
        &self.home_domain
    }
    /// Selected network, including its signing passphrase.
    pub fn network(&self) -> &NetworkConfig {
        &self.network
    }
    /// Whether the service has advertised and configured the selected protocol.
    pub fn supports(&self, protocol: Protocol) -> bool {
        match protocol {
            Protocol::Sep10 => self.sep10.is_some(),
            Protocol::Sep45 => self.sep45.is_some(),
        }
    }
    /// Classify a validated account address. Check `supports` separately for server
    /// availability.
    pub fn protocol_for(&self, account: &str) -> Result<Protocol> {
        protocol_for_account(account)
    }
    /// Require the advertised account authentication client.
    pub fn sep10(&self) -> Result<&Sep10Client> {
        self.sep10
            .as_ref()
            .ok_or_else(|| context(WEBAUTH_PROTOCOL_NOT_ADVERTISED.failure(), Protocol::Sep10))
    }
    /// Require the advertised contract authentication client.
    pub fn sep45(&self) -> Result<&Sep45Client> {
        self.sep45
            .as_ref()
            .ok_or_else(|| context(WEBAUTH_PROTOCOL_NOT_ADVERTISED.failure(), Protocol::Sep45))
    }
    /// Route by the account's validated address. Never fall back after failure.
    pub async fn authenticate<'a>(
        &self,
        account: &str,
        credentials: impl Into<WebAuthCredentials<'a>>,
        client_domain: Option<&str>,
    ) -> Result<WebAuthToken> {
        self.route(account, credentials.into(), client_domain).await
    }
    async fn route(
        &self,
        account: &str,
        credentials: WebAuthCredentials<'_>,
        client_domain: Option<&str>,
    ) -> Result<WebAuthToken> {
        let principal = Principal::parse(account)?;
        let client_domain = client_domain.map(str::to_owned);
        match (principal, credentials) {
            (Principal::Account(account), WebAuthCredentials::Account { credentials, memo }) => {
                let request = Sep10Request {
                    account,
                    memo,
                    client_domain,
                };
                self.sep10()?.authenticate(&request, &credentials).await
            }
            (Principal::Contract(account), WebAuthCredentials::Contract(credentials)) => {
                let request = Sep45Request {
                    account,
                    client_domain,
                };
                self.sep45()?.authenticate(&request, &credentials).await
            }
            (principal, _) => Err(context(
                WEBAUTH_OPTION_MISMATCH.failure(),
                principal.protocol(),
            )),
        }
    }
}
