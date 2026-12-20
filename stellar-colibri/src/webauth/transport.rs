use super::*;
use crate::http::{Request, Response, header};
use url::form_urlencoded::Serializer;

/// Wire encoding accepted by the authentication server for signed submissions.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub enum SubmissionFormat {
    /// Single-field JSON object.
    #[default]
    Json,
    /// URL-encoded form body.
    Form,
}

/// Carries authentication data. Intentionally does not implement Debug.
pub struct JsonResponse {
    /// Original HTTP status code.
    pub status: u16,
    /// Parsed service response.
    pub body: Value,
}

/// Bounded HTTP adapter for WebAuth challenge and token exchanges.
#[derive(Clone)]
pub struct WebAuthTransport {
    /// Shared service transport.
    pub http: HttpClient,
    /// Time limit for each request.
    pub timeout: Duration,
}
impl WebAuthTransport {
    /// Create a transport with a 30-second deadline.
    pub fn new(http: HttpClient) -> Self {
        Self {
            http,
            timeout: Duration::from_secs(30),
        }
    }
    /// Request a challenge, replacing matching query fields and retaining unrelated
    /// parameters.
    pub async fn get(
        &self,
        endpoint: &Url,
        params: &[(&str, &str)],
        protocol: Protocol,
    ) -> Result<JsonResponse> {
        let mut url = endpoint.clone();
        let retained = url
            .query_pairs()
            .filter(|(key, _)| !params.iter().any(|(name, _)| key == *name))
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect::<Vec<_>>();
        url.set_query(None);
        if !retained.is_empty() || !params.is_empty() {
            url.query_pairs_mut()
                .extend_pairs(retained)
                .extend_pairs(params);
        }
        self.request(Request::get(url), protocol).await
    }
    /// Submit an encoded challenge in the selected format.
    pub async fn post(
        &self,
        endpoint: &Url,
        field: &str,
        value: &str,
        format: SubmissionFormat,
        protocol: Protocol,
    ) -> Result<JsonResponse> {
        let request = match format {
            SubmissionFormat::Json => Request::post_json(endpoint.clone(), &json!({(field):value})),
            SubmissionFormat::Form => {
                let mut req = Request::get(endpoint.clone());
                req.method = http::Method::POST;
                req.headers.insert(
                    header::CONTENT_TYPE,
                    header::HeaderValue::from_static("application/x-www-form-urlencoded"),
                );
                req.body = Serializer::new(String::new())
                    .append_pair(field, value)
                    .finish()
                    .into_bytes();
                req
            }
        };
        self.request(request, protocol).await
    }
    async fn request(&self, mut request: Request, protocol: Protocol) -> Result<JsonResponse> {
        let endpoint = redact(&request.url);
        request.timeout = self.timeout;
        request.max_bytes = 1024 * 1024;
        request.headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("application/json"),
        );
        self.http
            .send(request)
            .await
            .map_err(|e| receive_failure(e, self.timeout))
            .and_then(parse)
            .map_err(|e| {
                let mut meta = e.meta.clone().unwrap_or_default();
                meta["endpoint"] = json!(endpoint);
                meta["protocol"] = json!(protocol);
                e.with_meta(meta)
            })
    }
}
fn redact(url: &Url) -> String {
    let mut url = url.clone();
    url.set_query(None);
    url.set_fragment(None);
    let _ = url.set_username("");
    let _ = url.set_password(None);
    url.into()
}
fn receive_failure(cause: ColibriError, timeout: Duration) -> ColibriError {
    let e = if cause.is(http::TIMEOUT) {
        WEBAUTH_TIMEOUT.data(json!({"timeout":timeout.as_millis()}))
    } else if cause.data().is_some_and(|d| d["phase"] == "body") {
        WEBAUTH_RESPONSE_BODY_FAILED.failure()
    } else {
        WEBAUTH_TRANSPORT.failure()
    };
    e.with_cause(cause)
}
fn rejected(response: Response) -> ColibriError {
    let body = String::from_utf8_lossy(&response.body)
        .chars()
        .take(2048)
        .collect::<String>();
    let details = if body.is_empty() {
        &response.status_text
    } else {
        &body
    };
    WEBAUTH_TRANSPORT
        .error("WebAuth endpoint rejected the request")
        .with_details(details)
        .with_data(json!({"status":response.status,"statusText":response.status_text,"body":body}))
}
fn parse(response: Response) -> Result<JsonResponse> {
    if !(200..300).contains(&response.status) {
        return Err(rejected(response));
    }
    let body: Value = serde_json::from_slice(&response.body)
        .map_err(|e| WEBAUTH_INVALID_RESPONSE.caused_by(e))?;
    if !body.is_object() {
        return Err(WEBAUTH_INVALID_RESPONSE.error("Expected a JSON object"));
    }
    Ok(JsonResponse {
        status: response.status,
        body,
    })
}
