use super::*;
use std::error::Error;
fn single(text: impl Into<Vec<u8>>) -> HttpClient {
    Http::new([Response::new(200, text)]).http()
}

#[tokio::test]
async fn standard_request() {
    let mock = server();
    let t = StellarToml::fetch(DOMAIN, &mock.http(), Default::default())
        .await
        .unwrap();
    let req = mock.request(0);
    assert_eq!(req.method, http::Method::GET);
    assert_eq!(
        req.url.as_str(),
        "https://example.org/.well-known/stellar.toml"
    );
    assert_eq!(req.headers[header::ACCEPT], "text/plain, application/toml");
    assert_eq!(req.timeout, Duration::from_secs(10));
    assert_eq!(req.max_bytes, 102400);
    assert_eq!(t.domain(), Some(DOMAIN));
    assert_eq!(t.version.as_deref(), Some("2.0.0"))
}

#[tokio::test]
async fn not_found() {
    let mut r = Response::new(404, "missing");
    r.status_text = "Not Found".into();
    let mock = Http::new([r]);
    let e = StellarToml::fetch(DOMAIN, &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_001));
    assert_eq!(e.data().unwrap()["statusCode"], 404);
    assert_eq!(e.data().unwrap()["statusText"], "Not Found")
}

#[tokio::test]
async fn no_reason_phrase() {
    let mock = Http::new([Response::new(500, "")]);
    let e = StellarToml::fetch(DOMAIN, &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert_eq!(e.data().unwrap()["statusCode"], 500);
    assert_eq!(e.data().unwrap()["statusText"], "");
    assert_eq!(e.details.as_deref(), Some("HTTP 500"))
}

#[tokio::test]
async fn oversized_content_length() {
    let mut r = Response::new(200, MINIMAL);
    r.headers.insert(
        header::CONTENT_LENGTH,
        header::HeaderValue::from_static("102401"),
    );
    let mock = Http::new([r]);
    let e = StellarToml::fetch(DOMAIN, &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_004));
    assert_eq!(e.data().unwrap()["size"], 102401)
}

#[tokio::test]
async fn allowed_content_length() {
    let mut r = Response::new(200, MINIMAL);
    r.headers.insert(
        header::CONTENT_LENGTH,
        header::HeaderValue::from_static("102400"),
    );
    let mock = Http::new([r]);
    let d = StellarToml::fetch(DOMAIN, &mock.http(), Default::default())
        .await
        .unwrap();
    assert_eq!(d.version.as_deref(), Some("2.0.0"))
}

#[tokio::test]
async fn body_at_limit() {
    let mut data = MINIMAL.to_string();
    data.push_str(&" ".repeat(MAX_FILE_SIZE - data.len()));
    let doc = StellarToml::fetch(DOMAIN, &single(data), Default::default())
        .await
        .unwrap();
    assert_eq!(doc.version.as_deref(), Some("2.0.0"))
}
struct Stalled;
#[async_trait]
impl Transport for Stalled {
    async fn send(&self, _: Request) -> stellar_colibri::Result<Response> {
        std::future::pending().await
    }
}

#[tokio::test]
async fn timeout() {
    let opts = StellarTomlOptions {
        timeout: Duration::from_millis(1),
        ..Default::default()
    };
    let e = StellarToml::fetch(DOMAIN, &HttpClient::with_transport(Stalled), opts)
        .await
        .unwrap_err();
    assert!(e.is(SEP1_007));
    assert_eq!(e.data().unwrap()["timeoutMs"], 1)
}

#[tokio::test]
async fn network_cause() {
    let mock = Http::default();
    mock.push(Err(http::TRANSPORT.error("Network error")));
    let e = StellarToml::fetch(DOMAIN, &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_001));
    assert_eq!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .message,
        "Network error"
    )
}

#[tokio::test]
async fn empty_message() {
    let mock = Http::default();
    mock.push(Err(http::TRANSPORT.error("")));
    let e = StellarToml::fetch(DOMAIN, &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_001));
    assert!(e.source().unwrap().is::<ColibriError>())
}

#[tokio::test]
async fn forwards_validation() {
    let d = StellarToml::fetch(DOMAIN, &single("SIGNING_KEY='bad'"), unvalidated())
        .await
        .unwrap();
    assert_eq!(d.signing_key.as_deref(), Some("bad"))
}

#[tokio::test]
async fn oversized_chunked_body() {
    let e = StellarToml::fetch(
        DOMAIN,
        &single(vec![b' '; MAX_FILE_SIZE + 1]),
        Default::default(),
    )
    .await
    .unwrap_err();
    assert!(e.is(SEP1_004));
    assert_eq!(e.data().unwrap()["size"], 102401)
}

#[tokio::test]
async fn foreign_error() {
    let mock = Http::default();
    mock.push(Err(ColibriError::from_value(json!("no route"))));
    let e = StellarToml::fetch(DOMAIN, &mock.http(), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_001));
    assert_eq!(
        e.source()
            .unwrap()
            .downcast_ref::<ColibriError>()
            .unwrap()
            .to_json()["meta"]["cause"],
        "no route"
    )
}

#[tokio::test]
async fn invalid_utf8() {
    let e = StellarToml::fetch(DOMAIN, &single([0xff]), Default::default())
        .await
        .unwrap_err();
    assert!(e.is(SEP1_003));
    assert!(e.source().unwrap().is::<std::str::Utf8Error>())
}

#[tokio::test]
async fn discovers_both() {
    let c = StellarToml::fetch(DOMAIN, &single(FULL), Default::default())
        .await
        .unwrap()
        .web_auth_config()
        .unwrap();
    assert_eq!(c.home_domain, DOMAIN);
    assert_eq!(c.signing_key.to_string(), KEY);
    assert_eq!(c.network_passphrase.as_deref(), Some(TESTNET));
    assert_eq!(c.sep10.unwrap().endpoint, "https://auth.example.com");
    assert_eq!(c.sep45.unwrap().contract_id.to_string(), ID)
}

#[tokio::test]
async fn only_complete_classic() {
    let text = format!(
        "{}\nWEB_AUTH_FOR_CONTRACTS_ENDPOINT='https://example.org'",
        sep10()
    );
    let c = StellarToml::fetch(DOMAIN, &single(text), Default::default())
        .await
        .unwrap()
        .web_auth_config()
        .unwrap();
    assert_eq!(c.sep10.unwrap().endpoint, "https://api.example.com/auth");
    assert!(c.sep45.is_none())
}

#[test]
fn no_home_domain() {
    let doc = StellarToml::from_string(&sep10()).unwrap();
    assert!(doc.web_auth_config().is_none())
}

#[tokio::test]
async fn no_auth_protocol() {
    let doc = StellarToml::fetch(DOMAIN, &single(MINIMAL), Default::default())
        .await
        .unwrap();
    assert!(doc.web_auth_config().is_none())
}

#[tokio::test]
async fn only_contract() {
    let c = StellarToml::fetch(DOMAIN, &single(sep45()), Default::default())
        .await
        .unwrap()
        .web_auth_config()
        .unwrap();
    assert!(c.sep10.is_none());
    assert_eq!(
        c.sep45.unwrap().endpoint,
        "https://api.example.com/contracts"
    )
}
