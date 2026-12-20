use super::*;

#[tokio::test]
async fn real_http_transport() {
    let url = server(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nX-Request-ID: 7\r\n\r\nok").await;
    let response = HttpClient::new()
        .unwrap()
        .send(Request::get(url))
        .await
        .unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.headers["x-request-id"], "7");
    assert_eq!(response.body, b"ok");
}

#[tokio::test]
async fn failed_transport_redacts_provider_url() {
    let endpoint = "http://127.0.0.1:0/sensitive-token".parse().unwrap();
    let err = HttpClient::new()
        .unwrap()
        .send(Request::get(endpoint))
        .await
        .err()
        .unwrap();
    assert!(err.is(http::TRANSPORT));
    assert!(!format!("{err:?}").contains("sensitive-token"));
}

#[tokio::test]
async fn truncated_response_is_rejected() {
    let url = server(b"HTTP/1.1 200 OK\r\nContent-Length: 30\r\n\r\nx").await;
    let result = HttpClient::new().unwrap().send(Request::get(url)).await;
    assert!(result.err().unwrap().is(http::TRANSPORT));
}

#[tokio::test]
async fn streamed_byte_limit() {
    let url =
        server(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\n\r\n").await;
    let mut request = Request::get(url);
    request.max_bytes = 1;
    let result = HttpClient::new().unwrap().send(request).await;
    assert!(result.err().unwrap().is(http::LIMIT));
}

#[tokio::test]
async fn rejects_redirect_without_following() {
    let url = server(b"HTTP/1.1 302 Found\r\nLocation: /other\r\nContent-Length: 0\r\n\r\n").await;
    let response = HttpClient::new()
        .unwrap()
        .send(Request::get(url))
        .await
        .unwrap();
    assert_eq!(response.status, 302);
}

#[tokio::test]
async fn custom_transport_enforces_limit() {
    let http = Http::new([Response::new(200, "long")]);
    let mut request = Request::get(url());
    request.max_bytes = 3;
    assert!(
        http.http()
            .send(request)
            .await
            .err()
            .unwrap()
            .is(http::LIMIT)
    );
}

#[tokio::test]
async fn real_rpc_with_custom_endpoint() {
    let url=server(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sequence\":193}}").await;
    let network = NetworkConfig::custom("standalone").with_endpoints(Endpoints {
        rpc_url: Some(url.to_string()),
        allow_http: Some(true),
        ..Default::default()
    });
    let client = Client::new(network).unwrap();
    assert_eq!(client.passphrase(), "standalone");
    assert_eq!(client.rpc().latest_ledger().await.unwrap().sequence, 193);
}

#[tokio::test]
async fn rejects_missing_endpoint() {
    assert!(
        Client::new(NetworkConfig::custom("test"))
            .err()
            .unwrap()
            .is(NET_001)
    );
    assert!(
        RpcClient::new(&NetworkConfig::custom("test"))
            .err()
            .unwrap()
            .is(NET_001)
    );
}

#[tokio::test]
async fn request_metadata_and_incrementing_ids() {
    let http = Http::new([
        Response::new(
            200,
            r#"{"jsonrpc":"2.0","id":1,"result":{"status":"healthy"}}"#,
        ),
        Response::new(200, r#"{"jsonrpc":"2.0","id":2,"result":null}"#),
    ]);
    let mut transport = HttpRpc::new(url(), http.http());
    transport.timeout = Duration::from_secs(2);
    transport
        .headers
        .insert("x-project", "testing".parse().unwrap());
    let rpc = RpcClient::with_transport(transport);
    assert_eq!(rpc.health().await.unwrap().status, "healthy");
    assert_eq!(
        rpc.clone().request("custom", Value::Null).await.unwrap(),
        Value::Null
    );
    let first = http.request(0);
    assert_eq!(first.headers["x-project"], "testing");
    assert_eq!(first.headers["content-type"], "application/json");
    assert_eq!(first.method, http::Method::POST);
    assert_eq!(first.timeout, Duration::from_secs(2));
    assert_eq!(first.url, url());
    assert_eq!(
        serde_json::from_slice::<Value>(&first.body).unwrap(),
        json!({"jsonrpc":"2.0","id":1,"method":"getHealth","params":{}})
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&http.request(1).body).unwrap(),
        json!({"jsonrpc":"2.0","id":2,"method":"custom"})
    );
}

#[tokio::test]
async fn read_network_info() {
    let rpc = Rpc::new([
        json!({"passphrase":"test","protocolVersion":26,"friendbotUrl":"https://example.org"}),
    ]);
    assert_eq!(rpc.rpc().network().await.unwrap().protocol_version, 26);
    assert_eq!(rpc.called(), ["getNetwork"]);
}

#[tokio::test]
async fn injected_transport_failure() {
    let http = Http::default();
    http.push(Err(http::TRANSPORT.failure()));
    let transport = HttpRpc::new(url(), http.http());
    assert!(
        transport
            .request("x", json!({}))
            .await
            .unwrap_err()
            .is(http::TRANSPORT)
    );
}

#[tokio::test]
async fn rpc_http_error() {
    let rpc = rpc_with([Response::new(503, "unavailable")]);
    assert!(rpc.health().await.unwrap_err().is(http::STATUS));
}

#[tokio::test]
async fn rpc_json_error() {
    let rpc = rpc_with([Response::new(200, "not JSON")]);
    assert!(rpc.health().await.unwrap_err().is(http::JSON));
}

#[tokio::test]
async fn mismatched_response_id() {
    let rpc = rpc_with([Response::new(
        200,
        r#"{"jsonrpc":"2.0","id":2,"result":{"status":"healthy"}}"#,
    )]);
    assert!(rpc.health().await.unwrap_err().is(rpc::PROTOCOL));
}

#[tokio::test]
async fn wrong_json_rpc_version() {
    let rpc = rpc_with([Response::new(
        200,
        r#"{"jsonrpc":"1.0","id":1,"result":{"status":"healthy"}}"#,
    )]);
    assert!(rpc.health().await.unwrap_err().is(rpc::PROTOCOL));
}

#[tokio::test]
async fn ambiguous_error_response() {
    let rpc = rpc_with([Response::new(
        200,
        r#"{"jsonrpc":"2.0","id":1,"result":{"status":"healthy"},"error":{}}"#,
    )]);
    assert!(rpc.health().await.unwrap_err().is(rpc::PROTOCOL));
}

#[tokio::test]
async fn retains_server_error() {
    let rpc = rpc_with([Response::new(
        200,
        r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32600,"message":"invalid"}}"#,
    )]);
    let err = rpc.health().await.unwrap_err();
    assert!(err.is(rpc::SERVER));
    assert_eq!(err.meta.as_ref().unwrap()["data"]["code"], -32600);
}

#[tokio::test]
async fn rejects_missing_typed_fields() {
    assert!(
        Rpc::new([json!({})])
            .rpc()
            .latest_ledger()
            .await
            .unwrap_err()
            .is(rpc::PROTOCOL)
    );
}

#[tokio::test]
async fn archive_http_status_then_recovery() {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    let worker = tokio::spawn(async move {
        let (mut first, _) = listener.accept().await.unwrap();
        let mut buf = [0; 4096];
        let n = first.read(&mut buf).await.unwrap();
        assert!(String::from_utf8_lossy(&buf[..n]).contains("getLedgers"));
        first.write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await.unwrap();
        first.shutdown().await.unwrap();
        let (mut next, _) = listener.accept().await.unwrap();
        let n = next.read(&mut buf).await.unwrap();
        assert!(String::from_utf8_lossy(&buf[..n]).contains("getLedgers"));
        let reply = r#"{"jsonrpc":"2.0","id":2,"result":{"ledgers":[]}}"#;
        next.write_all(
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            )
            .as_bytes(),
        )
        .await
        .unwrap();
    });
    let rpc = rpc::with_archive_read_retries(RpcClient::with_transport(HttpRpc::new(
        url,
        HttpClient::new().unwrap(),
    )));
    let started = std::time::Instant::now();
    let result = rpc
        .request("getLedgers", json!({"startLedger":1}))
        .await
        .unwrap();
    assert_eq!(result, json!({"ledgers":[]}));
    assert!(started.elapsed() >= Duration::from_secs(1));
    worker.await.unwrap()
}
