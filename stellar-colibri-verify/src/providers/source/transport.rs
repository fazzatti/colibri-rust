use super::*;
use futures::TryStreamExt;
use reqwest::{Client, redirect::Policy};
use std::net::SocketAddr;
/// Ordered HTTP header names and string values.
pub type SourceHeaders = BTreeMap<String, String>;
/// Join repeated text values with commas and omit non-text values.
pub fn normalize_source_response_headers(headers: &reqwest::header::HeaderMap) -> SourceHeaders {
    headers
        .keys()
        .map(|k| {
            let values = headers
                .get_all(k)
                .iter()
                .filter_map(|v| v.to_str().ok())
                .collect::<Vec<_>>();
            (k.as_str().into(), values.join(", "))
        })
        .collect()
}
/// One authorized hop of a remote source request.
#[derive(Clone)]
pub struct SourceHttpTransportInput {
    /// Destination whose authority must be preserved for TLS and HTTP.
    pub url: Url,
    /// Request headers selected for this destination.
    pub headers: SourceHeaders,
    /// IP addresses approved by policy for this hop.
    pub approved_addresses: Vec<IpAddr>,
    /// Timeout for this request in milliseconds.
    pub timeout_ms: u64,
    /// Maximum permitted body size.
    pub max_bytes: usize,
}
/// One HTTP response, including redirect status when applicable.
#[derive(Clone)]
pub struct SourceHttpResponse {
    /// Numeric HTTP status.
    pub status: u16,
    /// Response metadata with normalized header names.
    pub headers: SourceHeaders,
    /// Response body within the caller's byte budget.
    pub bytes: Vec<u8>,
}
/// HTTP backend that must honor the approved destination list and disable redirects.
#[async_trait]
pub trait SourceHttpTransport: Send + Sync {
    /// Send a single request and return any redirect for independent validation.
    async fn request(&self, input: SourceHttpTransportInput) -> Result<SourceHttpResponse>;
}
/// Uses reqwest with explicit addresses, no ambient proxies and manual redirects.
#[derive(Default, Clone, Copy)]
pub struct PinnedAddressHttpTransport;
pub(super) fn redirect(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}
pub(super) fn timed_out(url: &Url, timeout_ms: u64) -> ColibriError {
    BLDV_058.data(json!({"url":locator(url.as_str()),"timeoutMs":timeout_ms}))
}
fn connection_error(input: &SourceHttpTransportInput, error: reqwest::Error) -> ColibriError {
    if error.is_timeout() {
        return timed_out(&input.url, input.timeout_ms);
    }
    BLDV_009
        .data(json!({"url":locator(input.url.as_str())}))
        .with_cause(error.without_url())
}
fn destination(url: &Url, approved: &[IpAddr]) -> Result<String> {
    if approved.is_empty() {
        return Err(BLDV_009.error("No approved address available"));
    }
    let Some(host) = url.host() else {
        return Err(BLDV_009.error("An absolute network URL is required"));
    };
    let literal = match host {
        url::Host::Domain(name) => return Ok(name.into()),
        url::Host::Ipv4(v) => IpAddr::V4(v),
        url::Host::Ipv6(v) => IpAddr::V6(v),
    };
    if !approved.contains(&literal) {
        return Err(BLDV_055.error("Literal IP address differs from the approved destination"));
    }
    Ok(literal.to_string())
}
/// Use the original authority for HTTP Host and TLS certificate validation.
/// A client is scoped to one hop and does not use ambient proxies or redirects.
pub fn build_pinned_source_request(
    input: &SourceHttpTransportInput,
) -> Result<reqwest::RequestBuilder> {
    build_pinned_source_request_with(Client::builder(), input)
}
/// Customize the TLS trust store while retaining address pinning and manual redirects.
pub fn build_pinned_source_request_with(
    builder: reqwest::ClientBuilder,
    input: &SourceHttpTransportInput,
) -> Result<reqwest::RequestBuilder> {
    let host = destination(&input.url, &input.approved_addresses)?;
    let addresses: Vec<_> = input
        .approved_addresses
        .iter()
        .map(|a| SocketAddr::new(*a, 0))
        .collect();
    builder
        .no_proxy()
        .redirect(Policy::none())
        .resolve_to_addrs(&host, &addresses)
        .timeout(Duration::from_millis(input.timeout_ms))
        .build()
        .map_err(|e| connection_error(input, e))
        .map(|client| {
            let mut request = client.get(input.url.clone());
            for (name, value) in &input.headers {
                if !name.eq_ignore_ascii_case("host") {
                    request = request.header(name, value);
                }
            }
            request
        })
}
/// Read a stream of response chunks subject to an aggregate archive budget.
///
/// An over-budget chunk is never appended. Stop polling the stream as soon
/// as its budget is exhausted by an oversize chunk or a transport error.
pub async fn collect_bounded_source_response<B: AsRef<[u8]>>(
    stream: impl futures::Stream<Item = Result<B>>,
    maximum: usize,
) -> Result<Vec<u8>> {
    futures::pin_mut!(stream);
    let mut bytes = Vec::new();
    while let Some(chunk) = stream.try_next().await? {
        let data = chunk.as_ref();
        assert_archive_limit(
            "archive byte",
            bytes.len().saturating_add(data.len()),
            maximum,
        )?;
        bytes.extend_from_slice(data);
    }
    Ok(bytes)
}

async fn read_response(
    response: reqwest::Response,
    input: &SourceHttpTransportInput,
) -> Result<SourceHttpResponse> {
    let status = response.status().as_u16();
    let headers = normalize_source_response_headers(response.headers());
    if let Some(size) = response.content_length() {
        assert_archive_limit(
            "archive byte",
            usize::try_from(size).unwrap_or(usize::MAX),
            input.max_bytes,
        )?;
    }
    let bytes = if redirect(status) {
        Vec::new()
    } else {
        let chunks = response
            .bytes_stream()
            .map_err(|e| connection_error(input, e));
        collect_bounded_source_response(chunks, input.max_bytes).await?
    };
    Ok(SourceHttpResponse {
        status,
        headers,
        bytes,
    })
}
#[async_trait]
impl SourceHttpTransport for PinnedAddressHttpTransport {
    async fn request(&self, input: SourceHttpTransportInput) -> Result<SourceHttpResponse> {
        let response = build_pinned_source_request(&input)?
            .send()
            .await
            .map_err(|e| connection_error(&input, e))?;
        read_response(response, &input).await
    }
}
