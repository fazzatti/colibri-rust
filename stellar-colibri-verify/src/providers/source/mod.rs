//! Bounded source downloads. Every redirect gets a fresh policy check
//! against exactly the addresses used by the transport.
use super::*;
use std::{collections::BTreeMap, net::IpAddr, time::Duration};
use url::Url;
mod dns;
mod local;
mod transport;
pub use dns::*;
pub use local::*;
pub use transport::*;

/// Borrowed source, verification mode and resource budget.
#[derive(Clone, Copy)]
pub struct VerificationSourceProviderInput<'a> {
    /// Requested location or supplied archive.
    pub source: &'a VerificationSource,
    /// True for strict SEP-58 verification.
    pub strict: bool,
    /// Limits for retrieving this source.
    pub limits: &'a BuildVerificationLimits,
    /// The URL came from the contract being inspected, never from the operator.
    pub metadata_url: bool,
}
/// Load source material and report where it came from.
#[async_trait]
pub trait VerificationSourceProvider: Send + Sync {
    /// Resolve one requested source within the given limits.
    async fn resolve(
        &self,
        input: VerificationSourceProviderInput<'_>,
    ) -> Result<ResolvedVerificationSource>;
}
mod github;
mod http;
pub use github::*;
pub use http::*;

/// Select a local, HTTP or GitHub provider from the source kind.
#[derive(Clone, Default)]
pub struct DefaultVerificationSourceProvider {
    /// Shared HTTP client for remote sources.
    pub client: PinnedHttpClient,
    /// Static headers for explicit source URLs.
    pub url_headers: SourceHeaders,
    /// Optional credential for GitHub sources.
    pub github_token: Option<zeroize::Zeroizing<String>>,
}
/// Configuration for the built-in source dispatcher.
pub type DefaultVerificationSourceProviderOptions = DefaultVerificationSourceProvider;
#[async_trait]
impl VerificationSourceProvider for DefaultVerificationSourceProvider {
    async fn resolve(
        &self,
        input: VerificationSourceProviderInput<'_>,
    ) -> Result<ResolvedVerificationSource> {
        match input.source {
            VerificationSource::Archive { .. } => {
                ArchiveVerificationSourceProvider.resolve(input).await
            }
            VerificationSource::Path { .. } => FileVerificationSourceProvider.resolve(input).await,
            VerificationSource::Url { .. } => {
                HttpVerificationSourceProvider {
                    client: self.client.clone(),
                    headers: self.url_headers.clone(),
                }
                .resolve(input)
                .await
            }
            VerificationSource::GithubArchive { .. }
            | VerificationSource::GithubReleaseAsset { .. } => {
                GitHubVerificationSourceProvider {
                    client: self.client.clone(),
                    token: self.github_token.clone(),
                }
                .resolve(input)
                .await
            }
        }
    }
}
