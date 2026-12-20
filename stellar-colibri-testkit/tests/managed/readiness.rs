use serde_json::json;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};
use stellar_colibri::{
    Result,
    http::{self, HttpClient, Request, Response, Transport},
};
use stellar_colibri_testkit::{QuickstartService::*, *};
#[derive(Clone, Default)]
struct Services {
    calls: Arc<Mutex<Vec<Request>>>,
    data: Arc<Mutex<VecDeque<Result<Response>>>>,
}
impl Services {
    fn replies(data: impl IntoIterator<Item = Result<Response>>) -> Self {
        Self {
            data: Arc::new(Mutex::new(data.into_iter().collect())),
            ..Default::default()
        }
    }
    fn http(&self) -> HttpClient {
        HttpClient::with_transport(self.clone())
    }
    fn urls(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .map(|r| r.url.to_string())
            .collect()
    }
}
#[async_trait::async_trait]
impl Transport for Services {
    async fn send(&self, req: Request) -> Result<Response> {
        self.calls.lock().unwrap().push(req);
        let reply = self.data.lock().unwrap().pop_front();
        if let Some(reply) = reply {
            return reply;
        }
        std::future::pending().await
    }
}
struct Engine {
    host: &'static str,
    slow: bool,
    ports: bool,
}
impl Default for Engine {
    fn default() -> Self {
        Self {
            host: "127.0.0.1",
            slow: false,
            ports: true,
        }
    }
}
#[async_trait::async_trait]
impl Docker for Engine {
    fn published_host(&self) -> &str {
        self.host
    }
    async fn execute(&self, args: &[&str]) -> QuickstartResult<String> {
        match args[1] {
            "create" | "start" | "rm" => Ok("id".into()),
            "ls" => Ok("".into()),
            "inspect" if self.slow => std::future::pending().await,
            "inspect" => {
                let ports = if self.ports {
                    json!({"8000/tcp":[{"HostPort":"7777"}]})
                } else {
                    json!({})
                };
                Ok(json!({"Id":"id","Name":"colibri","Config":{"Image":"test"},"State":{"Running":true,"Status":"running"},"NetworkSettings":{"Ports":ports}}).to_string())
            }
            _ => panic!("unexpected command {args:?}"),
        }
    }
}
fn response(status: u16) -> Result<Response> {
    Ok(Response::new(status, ""))
}
fn healthy() -> Result<Response> {
    Ok(Response::new(
        200,
        json!({"result":{"status":"healthy"}}).to_string(),
    ))
}
fn offline() -> Result<Response> {
    Err(http::TRANSPORT.failure())
}
fn opts(services: Vec<QuickstartService>) -> QuickstartOptions {
    QuickstartOptions {
        enabled_services: services,
        timeout: Duration::from_secs(2),
        ..Default::default()
    }
}
fn manager(options: QuickstartOptions, http: &Services) -> StellarQuickstart {
    StellarQuickstart::with_docker(options, Arc::new(Engine::default()))
        .unwrap()
        .with_readiness_http(http.http())
}
fn details() -> NetworkDetails {
    opts(vec![Lab]).network_details("http://local")
}

#[tokio::test(start_paused = true)]
async fn retries_transient_horizon_failure() {
    let s = Services::replies([offline(), response(200), response(400)]);
    let mut h = manager(opts(vec![Horizon]), &s);
    h.start_without_pull().await.unwrap();
    assert_eq!(
        s.urls(),
        [
            "http://127.0.0.1:7777/",
            "http://127.0.0.1:7777/",
            "http://127.0.0.1:7777/friendbot"
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn retries_bad_horizon_status() {
    let s = Services::replies([response(400), response(200), response(200)]);
    let mut h = manager(opts(vec![Horizon]), &s);
    h.start_without_pull().await.unwrap();
    assert_eq!(s.urls().len(), 3);
}

#[tokio::test(start_paused = true)]
async fn retries_transient_rpc_transport_failure() {
    let s = Services::replies([
        response(200),
        offline(),
        response(200),
        healthy(),
        response(200),
    ]);
    let mut h = manager(opts(vec![Rpc]), &s);
    h.start_without_pull().await.unwrap();
    assert_eq!(s.urls().len(), 5);
    let calls = s.calls.lock().unwrap();
    assert_eq!(calls[1].method, http::Method::POST);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&calls[1].body).unwrap()["method"],
        "getHealth"
    );
}

#[tokio::test(start_paused = true)]
async fn probes_docker_daemon_host() {
    let s = Services::replies([response(200), healthy(), response(400)]);
    let d = Engine {
        host: "daemon.example",
        ..Default::default()
    };
    let mut h = StellarQuickstart::with_docker(opts(vec![Rpc]), Arc::new(d))
        .unwrap()
        .with_readiness_http(s.http());
    h.start_without_pull().await.unwrap();
    assert_eq!(
        s.urls(),
        [
            "http://daemon.example:7777/",
            "http://daemon.example:7777/rpc",
            "http://daemon.example:7777/friendbot"
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn no_implicit_health_checks_for_absent_urls() {
    let mut info = details();
    info.lab_url = None;
    let s = Services::default();
    info.check_readiness(&s.http()).await.unwrap();
    assert!(s.urls().is_empty());
}

#[tokio::test(start_paused = true)]
async fn friendbot_accepts_bad_request_for_missing_account() {
    let s = Services::replies([response(200), response(400)]);
    manager(opts(vec![Horizon]), &s)
        .start_without_pull()
        .await
        .unwrap();
    assert_eq!(s.urls().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn friendbot_accepts_ready_status() {
    let s = Services::replies([response(200), response(200)]);
    manager(opts(vec![Horizon]), &s)
        .start_without_pull()
        .await
        .unwrap();
    assert_eq!(s.urls().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn retries_unexpected_friendbot_client_error() {
    let s = Services::replies([response(200), response(404), response(200), response(400)]);
    manager(opts(vec![Horizon]), &s)
        .start_without_pull()
        .await
        .unwrap();
    assert_eq!(s.urls().len(), 4);
    assert!(s.urls()[3].ends_with("/friendbot"));
}

#[tokio::test(start_paused = true)]
async fn waits_for_lab() {
    let s = Services::replies([response(503), response(200)]);
    manager(opts(vec![Lab]), &s)
        .start_without_pull()
        .await
        .unwrap();
    assert_eq!(
        s.urls(),
        ["http://127.0.0.1:7777/lab", "http://127.0.0.1:7777/lab"]
    );
}

#[tokio::test(start_paused = true)]
async fn waits_for_ledger_meta_config() {
    let s = Services::replies([
        response(200),
        healthy(),
        response(400),
        response(404),
        response(200),
        healthy(),
        response(400),
        response(200),
    ]);
    manager(opts(vec![Galexie, Rpc]), &s)
        .start_without_pull()
        .await
        .unwrap();
    assert_eq!(s.urls().len(), 8);
    assert!(s.urls()[7].ends_with("/ledger-meta/.config.json"));
}

#[tokio::test(start_paused = true)]
async fn rejects_oversized_deadline() {
    let mut options = opts(vec![Lab]);
    options.timeout = Duration::MAX;
    let e = manager(options, &Services::default())
        .start_without_pull()
        .await
        .unwrap_err();
    assert_eq!(e.code(), "TTO_QKS_005");
}

#[tokio::test(start_paused = true)]
async fn deadline_bounds_a_pending_service_call() {
    let s = Services::default();
    let e = manager(opts(vec![Lab]), &s)
        .start_without_pull()
        .await
        .unwrap_err();
    assert!(e.to_string().contains("no response"));
    assert_eq!(s.urls().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn deadline_bounds_a_pending_inspection() {
    let d = Engine {
        slow: true,
        ..Default::default()
    };
    let mut h = StellarQuickstart::with_docker(opts(vec![Lab]), Arc::new(d)).unwrap();
    let e = h.start_without_pull().await.unwrap_err();
    assert_eq!(e.code(), "TTO_QKS_005");
}

#[tokio::test(start_paused = true)]
async fn missing_port_retained_until_deadline() {
    let d = Engine {
        ports: false,
        ..Default::default()
    };
    let mut h = StellarQuickstart::with_docker(opts(vec![Lab]), Arc::new(d)).unwrap();
    let e = h.start_without_pull().await.unwrap_err();
    assert!(e.to_string().contains("no mapped Quickstart HTTP port"));
}

#[tokio::test(start_paused = true)]
async fn times_out_on_unhealthy_rpc() {
    let unhealthy = Ok(Response::new(
        200,
        json!({"result":{"status":"unhealthy"}}).to_string(),
    ));
    let mut options = opts(vec![Rpc]);
    options.timeout = Duration::from_millis(250);
    let e = manager(options, &Services::replies([response(200), unhealthy]))
        .start_without_pull()
        .await
        .unwrap_err();
    assert!(e.to_string().contains("RPC is not healthy"));
}

#[tokio::test(start_paused = true)]
async fn rejects_rpc_http_error() {
    let s = Services::replies([response(200), response(503)]);
    let e = opts(vec![Rpc])
        .network_details("http://node")
        .check_readiness(&s.http())
        .await
        .unwrap_err();
    assert_eq!(e.code(), "TTO_QKS_005");
}

#[tokio::test(start_paused = true)]
async fn times_out_on_friendbot_failure() {
    let s = Services::replies([response(200), response(503), response(200), response(503)]);
    let e = manager(opts(vec![Horizon]), &s)
        .start_without_pull()
        .await
        .unwrap_err();
    assert!(e.to_string().contains("friendbot returned HTTP 503"));
    assert_eq!(s.urls().len(), 4);
}

#[tokio::test(start_paused = true)]
async fn malformed_rpc_health_json_is_not_ready() {
    let s = Services::replies([response(200), Ok(Response::new(200, "{"))]);
    let e = opts(vec![Rpc])
        .network_details("http://node")
        .check_readiness(&s.http())
        .await
        .unwrap_err();
    assert_eq!(e.code(), "TTO_QKS_005");
}

#[tokio::test(start_paused = true)]
async fn invalid_probe_get_url() {
    let mut info = details();
    info.lab_url = Some("::".into());
    let e = info
        .check_readiness(&Services::default().http())
        .await
        .unwrap_err();
    assert_eq!(e.code(), "TTO_QKS_005");
}

#[tokio::test(start_paused = true)]
async fn invalid_probe_rpc_url() {
    let mut info = details();
    info.rpc_url = Some("::".into());
    let e = info
        .check_readiness(&Services::default().http())
        .await
        .unwrap_err();
    assert_eq!(e.code(), "TTO_QKS_005");
}
