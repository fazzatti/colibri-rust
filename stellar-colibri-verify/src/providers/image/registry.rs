use super::*;
use std::time::Duration;
use url::Url;
use zeroize::Zeroizing;

// Handle 401 challenges and registry errors here after the transport
// validates the origin, pins DNS and follows any permitted redirects.
fn inspect_all_statuses(_: u16) -> bool {
    true
}

fn origin(registry: &str) -> String {
    match registry {
        "docker.io" => "https://registry-1.docker.io".into(),
        s if s == "localhost" || s.starts_with("localhost:") => format!("http://{s}"),
        s => format!("https://{s}"),
    }
}
fn invalid_challenge() -> ColibriError {
    BLDV_104.failure()
}
fn parameters(header: &str) -> Result<BTreeMap<&str, &str>> {
    let mut remaining = header
        .strip_prefix("Bearer ")
        .ok_or_else(invalid_challenge)?;
    let mut fields = BTreeMap::new();
    while !remaining.is_empty() {
        let (key, tail) = remaining
            .trim_start()
            .split_once("=\"")
            .ok_or_else(invalid_challenge)?;
        let (value, rest) = tail.split_once('"').ok_or_else(invalid_challenge)?;
        if fields.insert(key, value).is_some() {
            return Err(invalid_challenge());
        }
        remaining = rest.trim_start();
        if remaining.is_empty() {
            break;
        }
        remaining = remaining.strip_prefix(',').ok_or_else(invalid_challenge)?;
    }
    Ok(fields)
}
fn challenge(headers: &SourceHeaders) -> Result<Url> {
    let header = headers
        .get("www-authenticate")
        .ok_or_else(invalid_challenge)?;
    let fields = parameters(header)?;
    let realm = fields.get("realm").ok_or_else(invalid_challenge)?;
    let mut url = Url::parse(realm).map_err(|e| BLDV_104.caused_by(e))?;
    for key in ["service", "scope"] {
        if let Some(value) = fields.get(key).filter(|v| !v.is_empty()) {
            let others: Vec<_> = url
                .query_pairs()
                .filter(|(k, _)| k != key)
                .map(|(k, v)| (k.into_owned(), v.into_owned()))
                .collect();
            url.query_pairs_mut()
                .clear()
                .extend_pairs(others)
                .append_pair(key, value);
        }
    }
    Ok(url)
}
fn token(response: &PinnedHttpResource) -> Result<Zeroizing<String>> {
    ensure_status(response, BLDV_018)?;
    #[derive(Deserialize)]
    struct Token {
        token: Option<String>,
        access_token: Option<String>,
    }
    let out: Token = decode(&response.bytes, BLDV_018)?;
    out.token
        .or(out.access_token)
        .filter(|s| !s.is_empty())
        .map(Zeroizing::new)
        .ok_or_else(|| {
            BLDV_018.error("Registry token was missing from the authentication response")
        })
}

pub(super) struct Registry<'a> {
    options: &'a OciContainerImageResolver,
    prefix: String,
    limits: BuildVerificationLimits,
    token: Option<Zeroizing<String>>,
}
impl<'a> Registry<'a> {
    pub(super) fn new(
        options: &'a OciContainerImageResolver,
        parsed: &ContainerImageReference,
    ) -> Self {
        Self {
            options,
            prefix: format!("{}/v2/{}/", origin(&parsed.registry), parsed.repository),
            limits: BuildVerificationLimits {
                max_redirects: options.max_redirects,
                download_timeout_ms: options.download_timeout_ms,
                ..Default::default()
            },
            token: None,
        }
    }
    async fn fetch(
        &self,
        url: &str,
        accept: &str,
        authentication: bool,
    ) -> Result<PinnedHttpResource> {
        let mut headers = SourceHeaders::from([("accept".into(), accept.into())]);
        let mut maximum = self.options.max_metadata_bytes;
        if authentication {
            maximum = maximum.min(1024 * 1024);
        } else if let Some(token) = &self.token {
            headers.insert("authorization".into(), format!("Bearer {}", token.as_str()));
        }
        let mut delays = [25, 100].into_iter();
        loop {
            let mut request = PinnedHttpRequest::new(url, &self.limits);
            request.max_bytes = maximum;
            request.accept_status = inspect_all_statuses;
            request.headers = headers.clone();
            let error = match self.options.client.retrieve(request).await {
                Ok(response) => return Ok(response),
                Err(e) if e.is(BLDV_055) => {
                    return Err(BLDV_105.data(json!({"url":locator(url)})).with_cause(e));
                }
                Err(e) => e,
            };
            let Some(delay) = delays.next() else {
                return Err(BLDV_018.caused_by(error));
            };
            tokio::time::sleep(Duration::from_millis(delay)).await;
        }
    }
    pub(super) async fn request(&mut self, path: &str, accept: &str) -> Result<PinnedHttpResource> {
        let url = format!("{}{path}", self.prefix);
        let response = self.fetch(&url, accept, false).await?;
        if response.status != 401 || self.token.is_some() {
            return Ok(response);
        }
        let token_url = challenge(&response.headers)?;
        let auth = self
            .fetch(token_url.as_str(), "application/json", true)
            .await?;
        self.token = Some(token(&auth)?);
        self.fetch(&url, accept, false).await
    }
}
