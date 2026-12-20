//! Injectable HTTP I/O for RPC, Friendbot, TOML discovery and WebAuth.
//! Redirects are disabled so credentials cannot be replayed to a different host.
//! All response bodies are bounded while streaming, including chunked responses.
use crate::{ColibriError, ErrorCode, Result, async_trait};
use reqwest::redirect::Policy;
pub use reqwest::{Method, header, header::HeaderMap};
use std::{sync::Arc, time::Duration};
pub use url::Url;

/// Failure creating the client, opening a connection or reading a response.
pub const TRANSPORT: ErrorCode = ErrorCode::new(
    "HTTP_001",
    "TRANSPORT_FAILURE",
    "http",
    "stellar-colibri/http",
);
/// A response exceeded its configured byte budget.
pub const LIMIT: ErrorCode = ErrorCode::new(
    "HTTP_002",
    "RESPONSE_TOO_LARGE",
    "http",
    "stellar-colibri/http",
);
/// A caller required a successful HTTP status and received another status.
pub const STATUS: ErrorCode = ErrorCode::new(
    "HTTP_003",
    "UNEXPECTED_STATUS",
    "http",
    "stellar-colibri/http",
);
/// The request exceeded its deadline.
pub const TIMEOUT: ErrorCode =
    ErrorCode::new("HTTP_005", "TIMEOUT", "http", "stellar-colibri/http");
/// The response body could not be parsed as JSON.
pub const JSON: ErrorCode =
    ErrorCode::new("HTTP_004", "INVALID_JSON", "http", "stellar-colibri/http");

/// Requests and responses omit Debug to avoid accidental logging of tokens.
#[derive(Clone)]
pub struct Request {
    /// HTTP method to send.
    pub method: Method,
    /// Absolute destination, including any query parameters.
    pub url: Url,
    /// Outgoing headers. These can contain private credentials.
    pub headers: HeaderMap,
    /// Encoded request payload, empty for an ordinary GET.
    pub body: Vec<u8>,
    /// Maximum allowed size of the response body in bytes.
    pub max_bytes: usize,
    /// Deadline for the whole exchange, including body reads.
    pub timeout: Duration,
}
impl Request {
    /// Create an empty GET with a 30-second timeout and the standard XDR size cap.
    pub fn get(url: Url) -> Self {
        Self {
            method: Method::GET,
            url,
            headers: HeaderMap::new(),
            body: vec![],
            max_bytes: crate::wire::MAX_XDR_BYTES,
            timeout: Duration::from_secs(30),
        }
    }
    /// Create a POST with an encoded JSON body and the corresponding content type.
    pub fn post_json(url: Url, data: &serde_json::Value) -> Self {
        let mut request = Self::get(url);
        request.method = Method::POST;
        request.headers.insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/json"),
        );
        request.body = data.to_string().into_bytes();
        request
    }
}
/// Buffered reply. Check the status before interpreting a successful payload.
#[derive(Clone)]
pub struct Response {
    /// Numeric HTTP response code.
    pub status: u16,
    /// Reason phrase when the adapter provides one.
    pub status_text: String,
    /// Headers received from the service.
    pub headers: HeaderMap,
    /// Response bytes before application decoding.
    pub body: Vec<u8>,
}
impl Response {
    /// Construct a response with an empty reason phrase and no headers.
    pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            status_text: String::new(),
            headers: HeaderMap::new(),
            body: body.into(),
        }
    }
    /// Return the response for any 2xx status or a typed status error.
    pub fn require_success(self) -> Result<Self> {
        if !(200..300).contains(&self.status) {
            return Err(STATUS.data(serde_json::json!({"status":self.status})));
        }
        Ok(self)
    }
    /// Decode JSON without imposing a status policy.
    pub fn json(&self) -> Result<serde_json::Value> {
        serde_json::from_slice(&self.body).map_err(|e| JSON.caused_by(e))
    }
}
/// Application adapter for asynchronous HTTP exchanges.
#[async_trait]
pub trait Transport: Send + Sync {
    /// Perform one exchange. Bound incoming bytes as they arrive to avoid excessive
    /// buffering.
    async fn send(&self, request: Request) -> Result<Response>;
}

/// A reusable connection pool or an application-owned transport.
#[derive(Clone)]
pub struct HttpClient(Arc<dyn Transport>);
impl HttpClient {
    /// Build a pooled client with automatic redirects disabled.
    pub fn new() -> Result<Self> {
        reqwest::Client::builder()
            .redirect(Policy::none())
            .user_agent(concat!("stellar-colibri/", env!("CARGO_PKG_VERSION")))
            .build()
            .map(Self::with_transport)
            .map_err(transport_error)
    }
    /// Share a custom adapter across clones of this client.
    pub fn with_transport(transport: impl Transport + 'static) -> Self {
        Self(Arc::new(transport))
    }
    /// Apply the request deadline and enforce the final response byte limit.
    pub async fn send(&self, request: Request) -> Result<Response> {
        let max = request.max_bytes;
        let response = tokio::time::timeout(request.timeout, self.0.send(request))
            .await
            .map_err(|e| TIMEOUT.caused_by(e))??;
        check_size(response.body.len(), max)?;
        Ok(response)
    }
}
fn transport_error(e: reqwest::Error) -> ColibriError {
    TRANSPORT.caused_by(e.without_url())
}
fn check_size(len: usize, limit: usize) -> Result<()> {
    if len > limit {
        return Err(LIMIT.data(serde_json::json!({"limit":limit,"size":len})));
    }
    Ok(())
}
#[async_trait]
impl Transport for reqwest::Client {
    async fn send(&self, request: Request) -> Result<Response> {
        let mut response = self
            .request(request.method, request.url)
            .headers(request.headers)
            .body(request.body)
            .send()
            .await
            .map_err(transport_error)?;
        let status = response.status().as_u16();
        let headers = response.headers().clone();
        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| transport_error(e).with_data(serde_json::json!({"phase":"body"})))?
        {
            check_size(body.len().saturating_add(chunk.len()), request.max_bytes)?;
            body.extend_from_slice(&chunk);
        }
        Ok(Response {
            status,
            status_text: response
                .status()
                .canonical_reason()
                .unwrap_or_default()
                .into(),
            headers,
            body,
        })
    }
}
