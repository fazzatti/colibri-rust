use super::*;
use zeroize::Zeroizing;

fn repository_name(owner: &str, repository: &str) -> Result<String> {
    for (field, value) in [("owner", owner), ("repository", repository)] {
        if value.is_empty()
            || value == "."
            || value.contains("..")
            || !value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'))
        {
            return Err(BLDV_011.data(json!({"field":field,"value":value})));
        }
    }
    Ok(format!("{owner}/{repository}"))
}
/// Extract a complete lowercase commit ID from GitHub's revision response.
pub fn decode_github_revision(bytes: &[u8], repository: &str, revision: &str) -> Result<String> {
    let details = json!({"repository":repository,"revision":revision});
    let value: Value =
        serde_json::from_slice(bytes).map_err(|e| BLDV_059.data(details.clone()).with_cause(e))?;
    value["sha"]
        .as_str()
        .filter(|s| {
            matches!(s.len(), 40 | 64)
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        })
        .map(str::to_owned)
        .ok_or_else(|| BLDV_136.data(details))
}
/// Find a release asset by exact name and return its API URL.
pub fn decode_github_release_asset(
    bytes: &[u8],
    repository: &str,
    tag: &str,
    asset: &str,
) -> Result<String> {
    let details = json!({"repository":repository,"tag":tag,"asset":asset});
    let value: Value =
        serde_json::from_slice(bytes).map_err(|e| BLDV_060.data(details.clone()).with_cause(e))?;
    let row = value["assets"]
        .as_array()
        .and_then(|items| items.iter().find(|item| item["name"] == asset));
    row.and_then(|item| item["url"].as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| BLDV_137.data(details))
}
fn component(value: &str) -> Result<String> {
    if matches!(value, "" | "." | "..") {
        return Err(BLDV_011.error("Expected a non-empty revision or release tag"));
    }
    let mut url = Url::parse("https://github.com/").unwrap();
    url.path_segments_mut().unwrap().push(value);
    Ok(url.path()[1..].into())
}
/// Retrieve source from a repository revision or named release asset.
#[derive(Clone, Default)]
pub struct GitHubVerificationSourceProvider {
    /// Address-pinned client used for metadata and archive downloads.
    pub client: PinnedHttpClient,
    /// Optional credential for GitHub API requests.
    pub token: Option<Zeroizing<String>>,
}
/// Settings for loading GitHub sources.
pub type GitHubVerificationSourceProviderOptions = GitHubVerificationSourceProvider;

impl GitHubVerificationSourceProvider {
    async fn api(
        &self,
        url: &str,
        maximum: usize,
        binary: bool,
        limits: &BuildVerificationLimits,
    ) -> Result<PinnedHttpResource> {
        let mut request = PinnedHttpRequest::new(url, limits);
        request.max_bytes = maximum.min(limits.max_archive_bytes);
        let headers = |url: &Url| {
            let mut headers = SourceHeaders::new();
            headers.insert("user-agent".into(), "colibri-build-verification".into());
            if url.origin().ascii_serialization() == "https://api.github.com" {
                let accept = if binary {
                    "application/octet-stream"
                } else {
                    "application/vnd.github+json"
                };
                headers.insert("accept".into(), accept.into());
                if let Some(token) = &self.token {
                    headers.insert("authorization".into(), format!("Bearer {}", token.as_str()));
                }
            }
            headers
        };
        request.headers_for_url = Some(&headers);
        self.client.retrieve(request).await
    }
    async fn archive(
        &self,
        repo: String,
        revision: &str,
        format: GitHubArchiveFormat,
        limits: &BuildVerificationLimits,
    ) -> Result<ResolvedVerificationSource> {
        let name = component(revision)?;
        let endpoint = format!("https://api.github.com/repos/{repo}/commits/{name}");
        let info = self.api(&endpoint, 2 * 1024 * 1024, false, limits).await?;
        let sha = decode_github_revision(&info.bytes, &repo, revision)?;
        let (kind, extension) = match format {
            GitHubArchiveFormat::Zip => ("zipball", "zip"),
            GitHubArchiveFormat::TarGzip => ("tarball", "tar.gz"),
        };
        let url = format!("https://api.github.com/repos/{repo}/{kind}/{sha}");
        let archive = self
            .api(&url, limits.max_archive_bytes, false, limits)
            .await?;
        archive
            .into_source(
                SourceKind::GithubArchive,
                format!("{sha}.{extension}"),
                None,
            )
            .map(|mut source| {
                let e = &mut source.evidence;
                e.requested_locator = Some(format!("https://github.com/{repo}/tree/{name}"));
                e.requested_revision = Some(revision.into());
                e.resolved_revision = Some(sha);
                source
            })
    }
    async fn release(
        &self,
        repo: String,
        tag: &str,
        asset: &str,
        limits: &BuildVerificationLimits,
    ) -> Result<ResolvedVerificationSource> {
        if asset.is_empty() || asset.contains(['/', '\\', '\0']) {
            return Err(BLDV_011.error("Choose an exact GitHub asset file name"));
        }
        let name = component(tag)?;
        let endpoint = format!("https://api.github.com/repos/{repo}/releases/tags/{name}");
        let info = self.api(&endpoint, 4 * 1024 * 1024, false, limits).await?;
        let url = decode_github_release_asset(&info.bytes, &repo, tag, asset)?;
        let archive = self
            .api(&url, limits.max_archive_bytes, true, limits)
            .await?;
        archive
            .into_source(SourceKind::GithubReleaseAsset, asset.into(), None)
            .map(|mut source| {
                source.evidence.requested_locator =
                    Some(format!("https://github.com/{repo}/releases/tag/{name}"));
                source
            })
    }
}
#[async_trait]
impl VerificationSourceProvider for GitHubVerificationSourceProvider {
    async fn resolve(
        &self,
        input: VerificationSourceProviderInput<'_>,
    ) -> Result<ResolvedVerificationSource> {
        match input.source {
            VerificationSource::GithubArchive {
                owner,
                repository,
                revision,
                format,
            } => {
                let repo = repository_name(owner, repository)?;
                self.archive(repo, revision, format.unwrap_or_default(), input.limits)
                    .await
            }
            VerificationSource::GithubReleaseAsset {
                owner,
                repository,
                tag,
                asset,
            } => {
                let repo = repository_name(owner, repository)?;
                self.release(repo, tag, asset, input.limits).await
            }
            _ => Err(BLDV_103.failure()),
        }
    }
}
