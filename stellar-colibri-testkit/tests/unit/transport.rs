use super::*;
use std::time::Duration as Period;
use stellar_colibri::{
    http::{HttpClient, Request, Transport, Url},
    rpc::RpcTransport,
};

fn url(path: &str) -> Url {
    format!("http://stellar-env.invalid{path}").parse().unwrap()
}
async fn get(e: &StellarEnv, path: &str, status: u16) -> Value {
    let res = e.send(Request::get(url(path))).await.unwrap();
    assert_eq!(res.status, status, "{path}");
    res.json().unwrap()
}

#[tokio::test]
async fn network_endpoints_and_error_paths_stay_local() {
    let e = env();
    let config = e.client().network().clone();
    assert_eq!(
        config.friendbot_url(),
        Some("http://stellar-env.invalid/friendbot")
    );
    assert_eq!(
        e.request("getNetwork", Value::Null).await.unwrap()["friendbotUrl"],
        config.friendbot_url().unwrap()
    );
    assert!(e.request("unknown", Value::Null).await.is_err());
    e.fail_next(RpcFault::Unavailable);
    assert!(e.request("getNetwork", Value::Null).await.is_err());
    assert!(
        e.send(Request::get("https://example.invalid/".parse().unwrap()))
            .await
            .is_err()
    );
    let mut limited = Request::get(url("/"));
    limited.max_bytes = 1;
    assert!(e.send(limited).await.is_err());
    get(&e, "/friendbot?addr=bad", 400).await;
    get(&e, "/accounts/not-an-account", 404).await;
    get(&e, "/wrong/path", 404).await;
    get(&e, "/unavailable", 404).await;
    get(&e, &format!("/friendbot?a=b&addr={}", id(7)), 200).await;
    assert_eq!(e.balance(&id(7)).unwrap(), e.config().funding);
    assert!(config.horizon_url().is_none());
    get(&e, "/", 404).await;
    get(&e, "/rpc", 405).await;
    let post = |path: &str, body: Value| Request::post_json(url(path), &body);
    assert_eq!(e.send(post("/other", json!({}))).await.unwrap().status, 404);
    let mut malformed = post("/rpc", json!({}));
    malformed.body.clear();
    assert_eq!(
        e.send(malformed).await.unwrap().json().unwrap()["error"]["code"],
        -32700
    );
    let check = post("/rpc", json!({"jsonrpc":"2.0","id":4,"method":"getHealth"}));
    assert_eq!(
        e.send(check).await.unwrap().json().unwrap()["result"]["status"],
        "healthy"
    );
    assert_eq!(
        e.request("getHealth", Value::Null).await.unwrap()["status"],
        "healthy"
    );
    let read = post(
        "/rpc",
        json!({"jsonrpc":"2.0","id":1,"method":"getNetwork"}),
    );
    assert_eq!(
        e.send(read).await.unwrap().json().unwrap()["result"]["friendbotUrl"],
        config.friendbot_url().unwrap()
    );
    let invalid = post("/rpc", json!({"method":"getNetwork"}));
    assert_eq!(
        e.send(invalid).await.unwrap().json().unwrap()["error"]["code"],
        -32600
    );
    e.fail_next(RpcFault::LostResponse);
    let req = post("/rpc", json!({"jsonrpc":"2.0","id":2,"method":"getHealth"}));
    assert_eq!(e.send(req).await.unwrap().status, 503);
}

#[tokio::test]
async fn only_rpc_and_friendbot_are_exposed() {
    let e = env();
    let http = e.serve().await.unwrap();
    let config = http.network_config();
    assert!(config.horizon_url().is_none());
    let origin = Url::parse(http.rpc_url()).unwrap();
    let client = HttpClient::new().unwrap();
    let before = e.snapshot().to_json();
    for path in [
        "/",
        "/accounts",
        "/accounts/G/data/x",
        "/ledgers",
        "/transactions",
        "/transactions_async",
    ] {
        let url = origin.join(path).unwrap();
        for request in [
            Request::get(url.clone()),
            Request::post_json(url, &json!({"tx":"invalid"})),
        ] {
            assert_eq!(client.send(request).await.unwrap().status, 404);
        }
    }
    assert_eq!(before, e.snapshot().to_json());
    http.shutdown().await;
}

#[tokio::test]
async fn timer_guard_drives_pending_work_and_can_stop() {
    let e = env();
    assert!(e.interval(Period::ZERO).is_err());
    let timer = e.interval(Period::from_millis(10)).unwrap();
    let h = e.submit(signed(&e, 1, xlm(2, 5))).unwrap().hash();
    tokio::time::timeout(Period::from_secs(5), async {
        while e.receipt(&h).is_none() {
            tokio::time::sleep(Period::from_millis(2)).await
        }
    })
    .await
    .unwrap();
    drop(timer);
    tokio::task::yield_now().await;
    let stopped = e.header();
    tokio::time::sleep(Period::from_millis(25)).await;
    assert_eq!(e.header(), stopped);
    assert!(e.receipt(&h).unwrap().is_success());
    let exhausted = with(EnvConfig {
        sequence: i32::MAX as u32,
        ..Default::default()
    });
    let _tick = exhausted.interval(Period::from_millis(1)).unwrap();
    tokio::time::sleep(Period::from_millis(15)).await;
    assert_eq!(exhausted.header().ledger_seq, i32::MAX as u32);
}

#[tokio::test]
async fn loopback_discovery_reconnect_and_request_size() {
    let e = env();
    let server = e.serve().await.unwrap();
    let endpoint: Url = server.rpc_url().parse().unwrap();
    let body = json!({"jsonrpc":"2.0","method":"getNetwork","id":4});
    for _ in 0..3 {
        let mut req = Request::post_json(endpoint.clone(), &body);
        req.headers.insert(
            stellar_colibri::http::header::CONNECTION,
            "close".parse().unwrap(),
        );
        let r = HttpClient::new().unwrap().send(req).await.unwrap();
        assert_eq!(
            r.json().unwrap()["result"]["friendbotUrl"],
            server.network_config().friendbot_url().unwrap()
        );
    }
    let mut big = Request::post_json(endpoint, &body);
    big.body = vec![0; (16 << 20) + 1];
    let r = HttpClient::new().unwrap().send(big).await.unwrap();
    assert_eq!(r.status, 413);
    server.shutdown().await;
}

#[tokio::test]
async fn bind_conflicts_and_friendbot_post() {
    let e = env();
    get(&e, &format!("/accounts/{}", id(88)), 404).await;
    let http = e.serve_on(0).await.unwrap();
    let port = Url::parse(http.rpc_url()).unwrap().port().unwrap();
    assert!(e.serve_on(port).await.is_err());
    let post = Request::post_json(url(&format!("/friendbot?addr={}", id(88))), &json!({}));
    assert_eq!(e.send(post).await.unwrap().status, 200);
    http.shutdown().await;
}
