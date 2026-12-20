use super::*;
/// Produce an evidence-safe representation of a source locator.
pub fn redact_source_url(raw: &str) -> String {
    locator(raw)
}

/// Retrieve remote material with explicit address resolution and per-hop policy.
#[derive(Clone)]
pub struct PinnedHttpClient {
    /// Evaluate each URL and resolved address set before connecting.
    pub policy: Arc<dyn SourceRetrievalPolicy>,
    /// Send one request to approved destinations.
    pub transport: Arc<dyn SourceHttpTransport>,
    /// Map hostnames to candidate IP addresses.
    pub address_resolver: Arc<dyn SourceAddressResolver>,
}
impl Default for PinnedHttpClient {
    fn default() -> Self {
        Self {
            policy: Arc::new(DefaultSourceRetrievalPolicy::default()),
            transport: Arc::new(PinnedAddressHttpTransport),
            address_resolver: Arc::new(SystemSourceAddressResolver),
        }
    }
}
/// Compute headers for each destination, including redirects.
pub type SourceHeadersForUrl<'a> = &'a (dyn Fn(&Url) -> SourceHeaders + Sync);
/// Bounded download request with redirect and authentication rules.
pub struct PinnedHttpRequest<'a> {
    /// Optional replacement for the static headers, responsible for checking each origin.
    pub headers_for_url: Option<SourceHeadersForUrl<'a>>,
    /// Initial absolute URL.
    pub url: &'a str,
    /// Static headers subject to credential removal across origins.
    pub headers: SourceHeaders,
    /// Per-hop time and redirect budgets.
    pub limits: &'a BuildVerificationLimits,
    /// Maximum accepted response body in bytes.
    pub max_bytes: usize,
    /// Registry clients inspect authentication challenges and other status codes.
    pub accept_status: fn(u16) -> bool,
}
fn reject_non_success(_: u16) -> bool {
    false
}
impl<'a> PinnedHttpRequest<'a> {
    /// Use the archive size bound and accept successful HTTP responses by default.
    pub fn new(url: &'a str, limits: &'a BuildVerificationLimits) -> Self {
        Self {
            url,
            headers: SourceHeaders::new(),
            headers_for_url: None,
            limits,
            max_bytes: limits.max_archive_bytes,
            accept_status: reject_non_success,
        }
    }
}
/// Final response paired with its policy decision and redacted locators.
pub struct PinnedHttpResource {
    /// Original locator prepared for reporting.
    pub requested_url: String,
    /// Reportable destination after following redirects.
    pub final_url: String,
    /// Final HTTP response status.
    pub status: u16,
    /// Response headers, which may contain sensitive values.
    pub headers: SourceHeaders,
    /// Bounded response payload.
    pub bytes: Vec<u8>,
    /// Decision approving the final hop.
    pub policy: PolicyDecision,
    requested_path: String,
    final_path: String,
}
impl std::fmt::Debug for PinnedHttpResource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PinnedHttpResource")
            .field("requested_url", &self.requested_url)
            .field("final_url", &self.final_url)
            .field("status", &self.status)
            .field("size", &self.bytes.len())
            .finish_non_exhaustive()
    }
}
impl PinnedHttpResource {
    fn archive_format(&self) -> Result<VerificationArchiveFormat> {
        detect_archive_format(&self.final_path, None)
            .or_else(|_| detect_archive_format(&self.requested_path, None))
            .map_err(|e| BLDV_085.data(json!({"url":self.final_url})).with_cause(e))
    }
    pub(super) fn into_source(
        self,
        kind: SourceKind,
        name: String,
        format: Option<VerificationArchiveFormat>,
    ) -> Result<ResolvedVerificationSource> {
        ResolvedVerificationSource::archive(name, self.bytes, format).map(|mut out| {
            let info = &mut out.evidence;
            info.kind = kind;
            info.requested_locator = Some(self.requested_url);
            info.resolved_locator = Some(self.final_url);
            info.content_type = self.headers.get("content-type").cloned();
            info.policy = Some(self.policy);
            out
        })
    }
}
fn following(
    current: &Url,
    response: &SourceHttpResponse,
    redirect: usize,
    max: usize,
) -> Result<Url> {
    if redirect >= max {
        return Err(BLDV_056.data(json!({"url":locator(current.as_str()),"maximum":max})));
    }
    let location = response
        .headers
        .get("location")
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            BLDV_092.data(json!({"url":locator(current.as_str()),"status":response.status}))
        })?;
    current.join(location).map_err(|e| {
        BLDV_009
            .data(json!({"url":locator(current.as_str())}))
            .with_cause(e)
    })
}
pub(super) fn strip_credentials(headers: &mut SourceHeaders) {
    headers.retain(|key, _| !is_credential_bearing_name(key));
}
fn normalize_transport_error(url: &Url, e: ColibriError) -> ColibriError {
    if e.code.starts_with("BLDV_") {
        return e;
    }
    BLDV_009
        .data(json!({"url":locator(url.as_str())}))
        .with_cause(e)
}
impl PinnedHttpClient {
    async fn approved(
        &self,
        current: &Url,
        redirect: usize,
    ) -> Result<(PolicyDecision, Vec<IpAddr>)> {
        let hostname = current
            .host_str()
            .ok_or_else(|| BLDV_009.error("Expected an absolute source URL"))?;
        let addresses = self.address_resolver.resolve(hostname).await?;
        let facts = SourceRetrievalFacts {
            url: current.to_string(),
            redirect,
            resolved_addresses: addresses.iter().map(ToString::to_string).collect(),
        };
        let policy = self.policy.evaluate(&facts).await?;
        policy
            .require(
                BLDV_055,
                "Source retrieval rejected",
                json!({"url":locator(current.as_str()),"reasons":policy.reasons}),
            )
            .map(|()| (policy, addresses))
    }
    async fn request(
        &self,
        current: &Url,
        index: usize,
        input: &PinnedHttpRequest<'_>,
    ) -> Result<(SourceHttpResponse, PolicyDecision)> {
        let (policy, approved_addresses) = self.approved(current, index).await?;
        let request = SourceHttpTransportInput {
            url: current.clone(),
            headers: input
                .headers_for_url
                .map_or_else(|| input.headers.clone(), |callback| callback(current)),
            approved_addresses,
            timeout_ms: input.limits.download_timeout_ms,
            max_bytes: input.max_bytes,
        };
        let response = self
            .transport
            .request(request)
            .await
            .map_err(|e| normalize_transport_error(current, e))?;
        assert_archive_limit("archive byte", response.bytes.len(), input.max_bytes)
            .map(|()| (response, policy))
    }
    /// Validate and pin every hop. Once the origin changes, static credentials
    /// are gone for the remainder of the chain, including a redirect back.
    pub async fn retrieve(&self, mut input: PinnedHttpRequest<'_>) -> Result<PinnedHttpResource> {
        let requested_url = locator(input.url);
        let mut current = Url::parse(input.url)
            .map_err(|e| BLDV_009.data(json!({"url":requested_url})).with_cause(e))?;
        let requested_path = current.path().into();
        let mut index = 0;
        let timeout = input.limits.download_timeout_ms;
        loop {
            if current.scheme() != "https" {
                strip_credentials(&mut input.headers);
            }
            let (response, policy) = tokio::time::timeout(
                Duration::from_millis(timeout),
                self.request(&current, index, &input),
            )
            .await
            .map_err(|_| transport::timed_out(&current, timeout))??;
            if transport::redirect(response.status) {
                let next = following(&current, &response, index, input.limits.max_redirects)?;
                if next.origin() != current.origin() {
                    strip_credentials(&mut input.headers);
                }
                current = next;
                index += 1;
                continue;
            }
            if !(200..300).contains(&response.status) && !(input.accept_status)(response.status) {
                return Err(BLDV_009
                    .data(json!({"url":locator(current.as_str()),"status":response.status})));
            }
            return Ok(PinnedHttpResource {
                requested_url,
                final_url: locator(current.as_str()),
                status: response.status,
                headers: response.headers,
                bytes: response.bytes,
                policy,
                requested_path,
                final_path: current.path().into(),
            });
        }
    }
}
/// Follow a bounded request using the supplied policy, transport and resolver.
pub async fn retrieve_pinned_http_resource(
    client: &PinnedHttpClient,
    input: PinnedHttpRequest<'_>,
) -> Result<PinnedHttpResource> {
    client.retrieve(input).await
}
/// Download source archives from explicitly supplied URLs.
#[derive(Clone, Default)]
pub struct HttpVerificationSourceProvider {
    /// Client used to check every network destination.
    pub client: PinnedHttpClient,
    /// Static request headers for URL sources.
    pub headers: SourceHeaders,
}
/// Settings for HTTP source retrieval.
pub type HttpVerificationSourceProviderOptions = HttpVerificationSourceProvider;
#[async_trait]
impl VerificationSourceProvider for HttpVerificationSourceProvider {
    async fn resolve(
        &self,
        input: VerificationSourceProviderInput<'_>,
    ) -> Result<ResolvedVerificationSource> {
        let VerificationSource::Url { url } = input.source else {
            return Err(BLDV_102.failure());
        };
        let mut request = PinnedHttpRequest::new(url, input.limits);
        request.headers = self.headers.clone();
        let kind = if input.metadata_url {
            strip_credentials(&mut request.headers);
            SourceKind::MetadataUrl
        } else {
            SourceKind::Url
        };
        let response = self.client.retrieve(request).await?;
        let format = response.archive_format()?;
        let name = response.final_path.clone();
        response.into_source(kind, name, Some(format))
    }
}
