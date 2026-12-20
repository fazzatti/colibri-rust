//! SEP-1 discovery for issuers, validators, currencies and web authentication.
//!
//! Parse a document with `text.parse::<StellarToml>()`, or use
//! [`StellarToml::from_domain`] to discover the standard HTTPS endpoint.
//! Typed fields are read-only. [`StellarToml::raw`] preserves extension keys.
//! Typed signing and contract IDs for authentication are always parsed,
//! even when validation is disabled for document inspection.
use crate::{
    AccountId, ColibriError, ContractId, Result,
    error::{Diagnostic, codes::*},
    http::{self, HttpClient, Request, Response, Url, header},
};
use serde_json::json;
use std::{ops::Deref, str::FromStr, time::Duration};
mod data;
mod domain;
mod validation;
pub use data::*;
pub use domain::stellar_toml_url;

/// Maximum size of a remote `stellar.toml` file in bytes.
pub const MAX_FILE_SIZE: usize = 100 * 1024;
/// Validation and network policies for issuer discovery.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct StellarTomlOptions {
    /// Maximum duration of the download. Defaults to ten seconds.
    pub timeout: Duration,
    /// Allow plain HTTP for test services. Disabled by default.
    pub allow_http: bool,
    /// Validate the parsed configuration. Enabled by default.
    pub validate: bool,
}
impl Default for StellarTomlOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(10),
            allow_http: false,
            validate: true,
        }
    }
}
/// Parsed SEP-1 document with typed fields, source domain and complete TOML table.
#[derive(Debug, Clone, PartialEq)]
pub struct StellarToml {
    domain: Option<String>,
    data: StellarTomlData,
    raw: toml::Table,
}
impl Deref for StellarToml {
    type Target = StellarTomlData;
    fn deref(&self) -> &Self::Target {
        &self.data
    }
}
impl FromStr for StellarToml {
    type Err = ColibriError;
    fn from_str(text: &str) -> Result<Self> {
        Self::from_string(text)
    }
}

fn nonempty(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|s| !s.is_empty())
}

/// Provide consistent diagnostics for native and application TOML parsers.
pub fn parse_error(domain: Option<&str>, reason: &str) -> ColibriError {
    let root_cause = if reason.is_empty() {
        "Invalid TOML syntax"
    } else {
        reason
    };
    SEP1_003
        .error("Cannot parse stellar.toml")
        .with_details("Check TOML syntax and the types of known fields")
        .with_data(json!({"domain":domain}))
        .with_diagnostic(Diagnostic {
            root_cause: root_cause.into(),
            suggestion: "Check field names, table headers and quoted strings".into(),
            materials: vec!["https://toml.io/".into()],
        })
}
fn too_large(domain: &str, size: u64) -> ColibriError {
    SEP1_004
        .error("stellar.toml exceeds 100 KiB")
        .with_data(json!({"domain":domain,"size":size,"maxSize":MAX_FILE_SIZE}))
}
fn transport_failure(domain: &str, cause: ColibriError) -> ColibriError {
    if cause.is(http::LIMIT) {
        let size = cause
            .data()
            .and_then(|d| d["size"].as_u64())
            .unwrap_or_default();
        return too_large(domain, size).with_cause(cause);
    }
    SEP1_001
        .error(format!("Failed to fetch stellar.toml from '{domain}'"))
        .with_data(json!({"domain":domain}))
        .with_cause(cause)
}
fn response_text(domain: &str, response: Response) -> Result<String> {
    if !(200..300).contains(&response.status) {
        return Err(SEP1_001.error(format!("Failed to fetch stellar.toml from '{domain}'"))
 .with_data(json!({"domain":domain,"statusCode":response.status,"statusText":response.status_text}))
 .with_details(format!("HTTP {} {}",response.status,response.status_text).trim_end()));
    }
    if let Some(size) = response
        .headers
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        && size > MAX_FILE_SIZE as u64
    {
        return Err(too_large(domain, size));
    }
    String::from_utf8(response.body)
        .map_err(|e| parse_error(Some(domain), "Invalid UTF-8").with_cause(e.utf8_error()))
}

impl StellarToml {
    /// Origin domain when discovered or supplied at parse time.
    pub fn domain(&self) -> Option<&str> {
        self.domain.as_deref()
    }
    /// Borrow every TOML field including extensions unknown to the typed model.
    pub fn raw(&self) -> &toml::Table {
        &self.raw
    }
    /// Parse and validate a local document using the default HTTPS policy.
    pub fn from_string(content: &str) -> Result<Self> {
        Self::parse_with(content, None, Default::default())
    }
    /// Parse local text with an optional source domain and explicit validation policy.
    pub fn parse_with(
        content: &str,
        domain: Option<&str>,
        options: StellarTomlOptions,
    ) -> Result<Self> {
        let parse = |e: toml::de::Error| parse_error(domain, e.message()).with_cause(e);
        let raw: toml::Table = toml::from_str(content).map_err(parse)?;
        let data = raw.clone().try_into().map_err(parse)?;
        let result = Self {
            domain: domain.map(str::to_owned),
            data,
            raw,
        };
        if options.validate {
            result.validate(options.allow_http)?
        }
        Ok(result)
    }
    /// Download and validate the domain’s well-known SEP-1 document.
    pub async fn from_domain(domain: &str) -> Result<Self> {
        Self::discover(domain, HttpClient::new(), Default::default()).await
    }
    /// Discover a domain using an existing HTTP client and custom bounds.
    pub async fn fetch(
        domain: &str,
        http: &HttpClient,
        options: StellarTomlOptions,
    ) -> Result<Self> {
        Self::discover(domain, Ok(http.clone()), options).await
    }
    async fn discover(
        domain: &str,
        client: Result<HttpClient>,
        options: StellarTomlOptions,
    ) -> Result<Self> {
        let ((domain, url), http) = stellar_toml_url(domain, options.allow_http)
            .and_then(|endpoint| client.map(|http| (endpoint, http)))?;
        let mut request = Request::get(url);
        request.headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("text/plain, application/toml"),
        );
        request.max_bytes = MAX_FILE_SIZE;
        request.timeout = options.timeout;
        let response = http.send(request).await.map_err(|e| {
            if e.is(http::TIMEOUT) {
                SEP1_007
                    .data(json!({"domain":domain,"timeoutMs":options.timeout.as_millis()}))
                    .with_cause(e)
            } else {
                transport_failure(domain, e)
            }
        })?;
        let text = response_text(domain, response)?;
        Self::parse_with(&text, Some(domain), options)
    }
    /// Whether a nonempty federation URL is present.
    pub fn has_federation(&self) -> bool {
        nonempty(&self.federation_server).is_some()
    }
    /// Whether a SEP-6 transfer service is advertised.
    pub fn has_transfer_server(&self) -> bool {
        nonempty(&self.transfer_server).is_some()
    }
    /// Whether an interactive transfer service is advertised.
    pub fn has_transfer_server_sep24(&self) -> bool {
        nonempty(&self.transfer_server_sep24).is_some()
    }
    /// Whether both an account authentication endpoint and signing key are present.
    pub fn has_web_auth(&self) -> bool {
        nonempty(&self.web_auth_endpoint).is_some() && nonempty(&self.signing_key).is_some()
    }
    /// Whether the service, key and WebAuth contract fields are present.
    pub fn has_web_auth_for_contracts(&self) -> bool {
        nonempty(&self.web_auth_for_contracts_endpoint).is_some()
            && nonempty(&self.signing_key).is_some()
            && nonempty(&self.web_auth_contract_id).is_some()
    }
    /// Extract the account endpoint and parsed signing key when configured.
    pub fn sep10_config(&self) -> Option<Sep10Config> {
        Some(Sep10Config {
            web_auth_endpoint: nonempty(&self.web_auth_endpoint)?.into(),
            signing_key: self.signing_key.as_ref()?.parse().ok()?,
            network_passphrase: self.network_passphrase.clone(),
        })
    }
    /// Extract the contract endpoint, parsed signing key and contract address.
    pub fn sep45_config(&self) -> Option<Sep45Config> {
        Some(Sep45Config {
            web_auth_endpoint: nonempty(&self.web_auth_for_contracts_endpoint)?.into(),
            signing_key: self.signing_key.as_ref()?.parse().ok()?,
            contract_id: self.web_auth_contract_id.as_ref()?.parse().ok()?,
            network_passphrase: self.network_passphrase.clone(),
        })
    }
    /// Require an origin domain and signing identity with at least one enabled WebAuth
    /// protocol.
    pub fn web_auth_config(&self) -> Option<WebAuthDiscoveryConfig> {
        let home_domain = self.domain().filter(|s| !s.is_empty())?.to_owned();
        let signing_key = self.signing_key.as_ref()?.parse().ok()?;
        let sep10 = nonempty(&self.web_auth_endpoint).map(|s| Sep10Endpoint { endpoint: s.into() });
        let sep45 = self.sep45_config().map(|c| Sep45Endpoint {
            endpoint: c.web_auth_endpoint,
            contract_id: c.contract_id,
        });
        if sep10.is_none() && sep45.is_none() {
            return None;
        }
        Some(WebAuthDiscoveryConfig {
            home_domain,
            signing_key,
            network_passphrase: self.network_passphrase.clone(),
            sep10,
            sep45,
        })
    }
    /// Find the first matching currency code, optionally narrowing by issuer.
    pub fn find_currency(&self, code: &str, issuer: Option<&str>) -> Option<&Currency> {
        self.currencies.iter().find(|c| {
            c.code.as_deref() == Some(code) && issuer.is_none_or(|i| c.issuer.as_deref() == Some(i))
        })
    }
    /// Iterate assets declaring exactly the requested code template.
    pub fn find_currencies_by_template<'a>(
        &'a self,
        pattern: &'a str,
    ) -> impl Iterator<Item = &'a Currency> {
        self.currencies
            .iter()
            .filter(move |c| c.code_template.as_deref() == Some(pattern))
    }
    /// Iterate currencies with the selected lifecycle status.
    pub fn currencies_by_status(&self, status: CurrencyStatus) -> impl Iterator<Item = &Currency> {
        self.currencies
            .iter()
            .filter(move |c| c.status == Some(status))
    }
}
