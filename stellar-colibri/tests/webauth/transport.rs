use super::*;
use Protocol::*;
use http::{Method, header};

#[tokio::test]
async fn query_overrides_only_selected_keys() {
    let http = Http::new([response(json!({"foo":1}))]);
    let url = format!("{ENDPOINT}?retained=1&account=old")
        .parse()
        .unwrap();
    let data = transport(&http)
        .get(&url, &[("account", "current"), ("memo", "=? &")], Sep10)
        .await
        .unwrap();
    assert_eq!(data.status, 200);
    assert_eq!(data.body, json!({"foo":1}));
    let req = http.request(0);
    assert_eq!(req.method, Method::GET);
    assert_eq!(req.headers[header::ACCEPT], "application/json");
    assert_eq!(
        req.url.query(),
        Some("retained=1&account=current&memo=%3D%3F+%26")
    );
    assert!(req.body.is_empty());
    assert_eq!(req.timeout, Duration::from_secs(30))
}

#[tokio::test]
async fn json_submission() {
    let http = Http::new([response(json!({}))]);
    transport(&http)
        .post(
            &endpoint(),
            "transaction",
            "x+y=",
            SubmissionFormat::Json,
            Sep10,
        )
        .await
        .unwrap();
    let req = http.request(0);
    assert_eq!(req.method, Method::POST);
    assert_eq!(req.headers[header::ACCEPT], "application/json");
    assert_eq!(req.headers[header::CONTENT_TYPE], "application/json");
    assert_eq!(req.body, br#"{"transaction":"x+y="}"#)
}

#[tokio::test]
async fn form_submission() {
    let http = Http::new([response(json!({}))]);
    transport(&http)
        .post(
            &endpoint(),
            "authorization_entries",
            "a+b",
            SubmissionFormat::Form,
            Sep45,
        )
        .await
        .unwrap();
    let req = http.request(0);
    assert_eq!(req.method, Method::POST);
    assert_eq!(req.headers[header::ACCEPT], "application/json");
    assert_eq!(
        req.headers[header::CONTENT_TYPE],
        "application/x-www-form-urlencoded"
    );
    assert_eq!(req.body, b"authorization_entries=a%2Bb")
}

#[tokio::test]
async fn status_diagnostic_body_is_capped() {
    let http = Http::new([Response::new(429, "x".repeat(3000))]);
    let t = transport(&http);
    let e = t.get(&endpoint(), &[], Sep45).await.err().unwrap();
    assert!(e.is(WEBAUTH_TRANSPORT));
    let d = e.data().unwrap();
    assert_eq!(d["status"], 429);
    assert_eq!(d["body"].as_str().unwrap().len(), 2048);
    assert_eq!(e.to_json()["meta"]["protocol"], "sep45");
    assert_eq!(e.to_json()["meta"]["endpoint"], ENDPOINT)
}

#[tokio::test]
async fn empty_status_falls_back_to_reason() {
    let mut response = Response::new(503, []);
    response.status_text = "Unavailable".to_owned();
    let t = transport(&Http::new([response]));
    let e = t.get(&endpoint(), &[], Sep10).await.err().unwrap();
    assert_eq!(e.details.as_deref(), Some("Unavailable"))
}

#[tokio::test]
async fn invalid_json() {
    let t = transport(&Http::new([Response::new(200, "bad")]));
    let e = t.get(&endpoint(), &[], Sep10).await.err().unwrap();
    assert!(e.is(WEBAUTH_INVALID_RESPONSE));
    assert!(std::error::Error::source(&e).is_some())
}

#[tokio::test]
async fn invalid_shape() {
    let t = transport(&Http::new([response(json!([]))]));
    assert!(
        t.get(&endpoint(), &[], Sep45)
            .await
            .err()
            .unwrap()
            .is(WEBAUTH_INVALID_RESPONSE)
    )
}

#[tokio::test]
async fn offline() {
    let h = Http::default();
    h.push(Err(http::TRANSPORT.error("offline")));
    let url = "https://name:credential@auth.example.test/path?secret=rpc#private"
        .parse()
        .unwrap();
    let e = transport(&h)
        .get(&url, &[("account", "PII")], Sep45)
        .await
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_TRANSPORT));
    assert_eq!(
        e.to_json()["meta"]["endpoint"],
        "https://auth.example.test/path"
    );
    assert_eq!(
        std::error::Error::source(&e).unwrap().to_string(),
        "HTTP_001: offline"
    )
}
struct Stall;
#[async_trait]
impl Transport for Stall {
    async fn send(&self, _: Request) -> Result<Response> {
        std::future::pending().await
    }
}

#[tokio::test]
async fn timeout() {
    let t = WebAuthTransport {
        http: HttpClient::with_transport(Stall),
        timeout: Duration::from_millis(1),
    };
    let e = t.get(&endpoint(), &[], Sep10).await.err().unwrap();
    assert!(e.is(WEBAUTH_TIMEOUT));
    assert_eq!(e.data().unwrap()["timeout"], 1)
}

#[tokio::test]
async fn explicit_abort() {
    let h = Http::default();
    h.push(Err(http::TIMEOUT.failure()));
    let e = transport(&h)
        .get(&endpoint(), &[], Sep10)
        .await
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_TIMEOUT));
    assert!(std::error::Error::source(&e).is_some())
}

#[tokio::test]
async fn other_failure_not_timeout() {
    let h = Http::default();
    h.push(Err(http::TRANSPORT.data(json!({"phase":"connect"}))));
    let e = transport(&h)
        .get(&endpoint(), &[], Sep10)
        .await
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_TRANSPORT))
}

#[tokio::test]
async fn wrapped_response_body() {
    let h = Http::default();
    h.push(Err(http::TRANSPORT.data(json!({"phase":"body"}))));
    let e = transport(&h)
        .get(&endpoint(), &[], Sep45)
        .await
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_RESPONSE_BODY_FAILED));
    assert!(std::error::Error::source(&e).is_some())
}
