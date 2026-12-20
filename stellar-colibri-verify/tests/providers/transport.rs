use super::*;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};
fn pinned(url: Url) -> SourceHttpTransportInput {
    SourceHttpTransportInput {
        url,
        headers: SourceHeaders::from([
            ("Host".into(), "wrong.example".into()),
            ("accept".into(), "application/x-tar".into()),
        ]),
        approved_addresses: vec![IpAddr::from([127, 0, 0, 1])],
        timeout_ms: 2500,
        max_bytes: 64,
    }
}
async fn server(wire: &'static [u8]) -> (SourceHttpTransportInput, JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let task = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = vec![0; 4096];
        let size = stream.read(&mut request).await.unwrap();
        stream.write_all(wire).await.unwrap();
        stream.shutdown().await.unwrap();
        String::from_utf8_lossy(&request[..size]).to_string()
    });
    (
        pinned(Url::parse(&format!("http://pinned.invalid:{port}/ok?query=true")).unwrap()),
        task,
    )
}

#[tokio::test]
async fn original_host_is_used_for_tls_and_user_host_header_removed() {
    let input = pinned(Url::parse("https://example.org/source.tar").unwrap());
    let request = build_pinned_source_request(&input)
        .unwrap()
        .build()
        .unwrap();
    assert_eq!(request.url().host_str(), Some("example.org"));
    assert!(!request.headers().contains_key("host"));
    assert_eq!(request.headers()["accept"], "application/x-tar");
}

#[tokio::test]
async fn preserves_bracketed_ipv6_authority_and_query() {
    let mut input = pinned(Url::parse("https://[2001:db8::1]/source.tar?download=1").unwrap());
    input.approved_addresses = vec!["2001:db8::1".parse().unwrap()];
    let request = build_pinned_source_request(&input)
        .unwrap()
        .build()
        .unwrap();
    assert_eq!(request.url().host_str(), Some("[2001:db8::1]"));
    assert_eq!(request.url().query(), Some("download=1"));
}

#[tokio::test]
async fn real_pinned_request_uses_approved_address_with_original_authority() {
    let (input,task)=server(b"HTTP/1.1 200 OK\r\nSet-Cookie: a=1\r\nSet-Cookie: b=2\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc").await;
    let port = input.url.port().unwrap();
    let response = PinnedAddressHttpTransport.request(input).await.unwrap();
    let sent = task.await.unwrap().to_lowercase();
    assert!(sent.starts_with("get /ok?query=true http/1.1"));
    assert!(sent.contains(&format!("host: pinned.invalid:{port}")));
    assert!(!sent.contains("wrong.example"));
    assert_eq!(response.status, 200);
    assert_eq!(response.headers["set-cookie"], "a=1, b=2");
    assert_eq!(response.bytes, b"abc");
}

#[tokio::test]
async fn real_transport_returns_redirect_without_fetching_again() {
    let (input, task) =
        server(b"HTTP/1.1 302 Found\r\nLocation: /next\r\nContent-Length: 4\r\n\r\nskip").await;
    let response = PinnedAddressHttpTransport.request(input).await.unwrap();
    task.await.unwrap();
    assert_eq!(response.status, 302);
    assert!(response.bytes.is_empty());
    assert_eq!(response.headers["location"], "/next");
}

#[tokio::test]
async fn real_transport_tries_remaining_approved_addresses() {
    let (mut input, task) = server(b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\n\r\na").await;
    input
        .approved_addresses
        .insert(0, IpAddr::from(std::net::Ipv6Addr::LOCALHOST));
    let response = PinnedAddressHttpTransport.request(input).await.unwrap();
    task.await.unwrap();
    assert_eq!(response.bytes, b"a");
}

#[tokio::test]
async fn real_transport_rejects_empty_pins() {
    let mut input = pinned(Url::parse("https://example.org").unwrap());
    input.approved_addresses.clear();
    let err = PinnedAddressHttpTransport
        .request(input)
        .await
        .err()
        .unwrap();
    assert!(err.is(BLDV_009));
}

#[tokio::test]
async fn real_transport_rejects_input_without_host() {
    let input = pinned(Url::parse("file:///tmp/file").unwrap());
    let err = PinnedAddressHttpTransport
        .request(input)
        .await
        .err()
        .unwrap();
    assert!(err.is(BLDV_009));
}

#[tokio::test]
async fn real_transport_prevents_unapproved_literal_address() {
    let input = pinned(Url::parse("http://127.0.0.2/archive").unwrap());
    let err = PinnedAddressHttpTransport
        .request(input)
        .await
        .err()
        .unwrap();
    assert!(err.is(BLDV_055));
}

#[tokio::test]
async fn real_transport_fails_on_connection_refusal_without_reflecting_token() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let input = pinned(Url::parse(&format!("http://{addr}/src.zip?token=unprinted")).unwrap());
    let err = PinnedAddressHttpTransport
        .request(input)
        .await
        .err()
        .unwrap();
    assert!(err.is(BLDV_009));
    assert!(!format!("{err:?}").contains("unprinted"));
}

#[tokio::test]
async fn real_transport_rejects_non_http_response() {
    let (input, task) = server(b"invalid HTTP\r\n\r\n").await;
    let err = PinnedAddressHttpTransport
        .request(input)
        .await
        .err()
        .unwrap();
    task.await.unwrap();
    assert!(err.is(BLDV_009));
}

#[tokio::test]
async fn real_transport_caps_declared_length_even_when_body_absent() {
    let (input, task) = server(b"HTTP/1.1 200 OK\r\nContent-Length: 9000\r\n\r\n").await;
    let error = PinnedAddressHttpTransport
        .request(input)
        .await
        .err()
        .unwrap();
    task.await.unwrap();
    assert!(error.is(BLDV_014));
    assert_eq!(error.data().unwrap()["actual"], 9000);
}

#[tokio::test]
async fn real_transport_caps_chunked_body_mid_stream() {
    let (mut input, task) = server(
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n",
    )
    .await;
    input.max_bytes = 4;
    let error = PinnedAddressHttpTransport
        .request(input)
        .await
        .err()
        .unwrap();
    task.await.unwrap();
    assert!(error.is(BLDV_014));
}

#[tokio::test]
async fn real_transport_reports_early_eof_during_body() {
    let (input, task) = server(b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nabc").await;
    let error = PinnedAddressHttpTransport
        .request(input)
        .await
        .err()
        .unwrap();
    task.await.unwrap();
    assert!(error.is(BLDV_009));
}

#[tokio::test]
async fn real_transport_times_out_before_headers() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut input =
        pinned(Url::parse(&format!("http://{}/file", listener.local_addr().unwrap())).unwrap());
    input.timeout_ms = 25;
    let error = PinnedAddressHttpTransport
        .request(input)
        .await
        .err()
        .unwrap();
    assert!(error.is(BLDV_058));
    assert_eq!(error.data().unwrap()["timeoutMs"], 25);
}

#[tokio::test]
async fn invalid_client_configuration_is_a_download_failure() {
    let builder = reqwest::Client::builder().user_agent("invalid\nname");
    let input = pinned(Url::parse("https://example.org").unwrap());
    let err = build_pinned_source_request_with(builder, &input).unwrap_err();
    assert!(err.is(BLDV_009));
}
#[tokio::test]
async fn bounded_download_includes_the_last_byte_at_the_limit() {
    let stream = futures::stream::iter(vec![Ok(vec![1_u8, 2]), Ok(vec![]), Ok(vec![3])]);
    assert_eq!(
        collect_bounded_source_response(stream, 3).await.unwrap(),
        [1, 2, 3]
    );
}

#[tokio::test]
async fn bounded_download_stops_on_first_oversize_chunk() {
    let chunks = vec![Ok(vec![1_u8]), Ok(vec![2, 3]), Err(BLDV_058.failure())];
    let error = collect_bounded_source_response(futures::stream::iter(chunks), 2)
        .await
        .unwrap_err();
    assert!(error.is(BLDV_014));
}

#[tokio::test]
async fn bounded_download_preserves_transport_errors() {
    let chunks = vec![Ok(vec![1_u8]), Err(BLDV_058.failure())];
    let error = collect_bounded_source_response(futures::stream::iter(chunks), 5)
        .await
        .unwrap_err();
    assert!(error.is(BLDV_058));
}

#[tokio::test]
async fn zero_byte_budget_accepts_an_empty_input_stream() {
    let stream = futures::stream::empty::<Result<Vec<u8>>>();
    assert!(
        collect_bounded_source_response(stream, 0)
            .await
            .unwrap()
            .is_empty()
    );
}
