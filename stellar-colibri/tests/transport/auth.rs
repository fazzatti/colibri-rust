use super::*;
use stellar_colibri::webauth::{Protocol, WebAuthTransport};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

async fn stalled_body() -> (Url, tokio::task::JoinHandle<bool>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    let task = tokio::spawn(async move {
        let (mut s, _) = listener.accept().await.unwrap();
        let mut buf = [0; 4096];
        let n = s.read(&mut buf).await.unwrap();
        assert!(n > 0);
        s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 40\r\n\r\n{")
            .await
            .unwrap();
        tokio::time::timeout(Duration::from_secs(4), s.read(&mut buf))
            .await
            .is_ok_and(|v| v.unwrap_or(0) == 0)
    });
    (url, task)
}

#[tokio::test]
async fn timeout_after_headers_sep10() {
    let (url, server) = stalled_body().await;
    let t = WebAuthTransport {
        http: HttpClient::new().unwrap(),
        timeout: Duration::from_millis(300),
    };
    let e = t.get(&url, &[], Protocol::Sep10).await.err().unwrap();
    assert!(e.is(WEBAUTH_TIMEOUT));
    assert_eq!(e.to_json()["meta"]["protocol"], "sep10");
    assert!(server.await.unwrap())
}

#[tokio::test]
async fn timeout_after_headers_sep45() {
    let (url, server) = stalled_body().await;
    let t = WebAuthTransport {
        http: HttpClient::new().unwrap(),
        timeout: Duration::from_millis(300),
    };
    let e = t.get(&url, &[], Protocol::Sep45).await.err().unwrap();
    assert!(e.is(WEBAUTH_TIMEOUT));
    assert_eq!(e.to_json()["meta"]["protocol"], "sep45");
    assert!(server.await.unwrap())
}

#[tokio::test]
async fn disconnect_after_headers() {
    let url = server(b"HTTP/1.1 200 OK\r\nContent-Length: 20\r\n\r\n{").await;
    let t = WebAuthTransport::new(HttpClient::new().unwrap());
    let e = t.get(&url, &[], Protocol::Sep10).await.err().unwrap();
    assert!(e.is(WEBAUTH_RESPONSE_BODY_FAILED));
    assert!(std::error::Error::source(&e).is_some())
}
