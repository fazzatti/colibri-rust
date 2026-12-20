use super::*;
use stellar_colibri::{Friendbot, initialize_with_friendbot};
fn network() -> NetworkConfig {
    NetworkConfig::custom("local").with_endpoints(Endpoints {
        friendbot_url: Some("https://example.test/friendbot".into()),
        ..Default::default()
    })
}
fn key() -> String {
    account_id([3; 32]).to_string()
}

#[tokio::test]
async fn initializes_an_account() {
    let http = Http::new([Response::new(200, "ok")]);
    let bot = Friendbot::new(
        "https://example.test/friendbot?network=local"
            .parse()
            .unwrap(),
        http.http(),
    );
    bot.initialize(&key()).await.unwrap();
    let request = http.request(0);
    assert_eq!(request.method, http::Method::GET);
    assert_eq!(
        request.url.query().unwrap(),
        format!("network=local&addr={}", key())
    );
}

#[tokio::test]
async fn rejects_invalid_address_before_network() {
    let bot = Friendbot::new(url(), Http::default().http());
    assert!(
        bot.initialize("invalid")
            .await
            .unwrap_err()
            .is(TOOL_FRDBOT_001)
    );
}

#[tokio::test]
async fn rejects_non_200() {
    let bot = Friendbot::new(url(), Http::new([Response::new(400, "bad account")]).http());
    let failure = bot.initialize(&key()).await.unwrap_err();
    assert!(failure.is(TOOL_FRDBOT_000));
    assert_eq!(failure.meta.as_ref().unwrap()["data"]["status"], 400);
}

#[tokio::test]
async fn transport_error_keeps_cause() {
    let http = Http::default();
    http.push(Err(http::TRANSPORT.failure()));
    let err = Friendbot::new(url(), http.http())
        .initialize(&key())
        .await
        .unwrap_err();
    assert!(err.is(TOOL_FRDBOT_000));
    assert!(std::error::Error::source(&err).is_some());
}

#[tokio::test]
async fn already_funded_still_checks_rpc() {
    let http = Http::new([Response::new(
        400,
        "account already funded to starting balance",
    )]);
    let rpc = Rpc::new([batch([account(account_id([3; 32]), 21)])]);
    let client = Client::with_clients(network(), rpc.rpc(), http.http());
    client.fund(&account_id([3; 32])).await.unwrap();
    assert_eq!(rpc.called(), ["getLedgerEntries"]);
}

#[tokio::test]
async fn retries_rpc_for_visibility() {
    let http = Http::new([Response::new(200, "ok")]);
    let rpc = Rpc::new([batch([]), batch([account(account_id([3; 32]), 1)])]);
    let mut bot = Friendbot::new(url(), http.http()).with_rpc(rpc.rpc());
    bot.propagation.poll_interval = Duration::from_millis(2);
    bot.initialize(&key()).await.unwrap();
    assert_eq!(rpc.called(), ["getLedgerEntries", "getLedgerEntries"]);
}

#[tokio::test]
async fn propagation_timeout_retains_last_error() {
    let http = Http::new([Response::new(200, "ok")]);
    let rpc = Rpc::new([batch([])]);
    let mut bot = Friendbot::new(url(), http.http()).with_rpc(rpc.rpc());
    bot.propagation.timeout = Duration::from_millis(1);
    let err = bot.initialize(&key()).await.unwrap_err();
    assert!(err.is(TOOL_FRDBOT_002));
    let cause = std::error::Error::source(&err).unwrap();
    assert!(cause.to_string().contains("LDE_009"));
}
struct Stalled;
#[async_trait]
impl RpcTransport for Stalled {
    async fn request(&self, _: &str, _: Value) -> Result<Value> {
        std::future::pending().await
    }
}

#[tokio::test]
async fn timeout_includes_first_rpc() {
    let mut bot = Friendbot::new(url(), Http::new([Response::new(200, "")]).http())
        .with_rpc(RpcClient::with_transport(Stalled));
    bot.propagation.timeout = Duration::from_millis(2);
    let error = bot.initialize(&key()).await.unwrap_err();
    assert!(error.is(TOOL_FRDBOT_002));
    assert!(std::error::Error::source(&error).is_none());
}

#[tokio::test]
async fn refuses_missing_friendbot_configuration() {
    let client = Client::new(NetworkConfig::mainnet()).unwrap();
    assert!(
        client
            .fund(&account_id([0; 32]))
            .await
            .unwrap_err()
            .is(TOOL_FRDBOT_000)
    );
    assert!(
        initialize_with_friendbot(client.network(), &key())
            .await
            .unwrap_err()
            .is(TOOL_FRDBOT_000)
    );
}

#[tokio::test]
async fn invalid_rpc_rejected_before_funding() {
    let config = network().with_endpoints(Endpoints {
        rpc_url: Some("http://unsafe.invalid".into()),
        ..Default::default()
    });
    assert!(
        initialize_with_friendbot(&config, &key())
            .await
            .unwrap_err()
            .is(NET_001)
    );
}

#[tokio::test]
async fn tests_network_only_constructor() {
    let endpoint = server(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok").await;
    let config = network().with_endpoints(Endpoints {
        friendbot_url: Some(endpoint.into()),
        allow_http: Some(true),
        ..Default::default()
    });
    initialize_with_friendbot(&config, &key()).await.unwrap();
}

#[tokio::test]
async fn config_with_rpc_and_friendbot() {
    let bot = Friendbot::from_network(&NetworkConfig::testnet()).unwrap();
    assert_eq!(bot.propagation.timeout, Duration::from_secs(15));
    assert!(bot.initialize("").await.unwrap_err().is(TOOL_FRDBOT_001));
}
