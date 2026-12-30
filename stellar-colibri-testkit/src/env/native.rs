use super::*;
use http_body_util::{BodyExt, Full, Limited};
use hyper::{
    Request, Response,
    body::{Bytes, Incoming},
    server::conn::http1,
    service::service_fn,
};
use hyper_util::rt::TokioIo;
use std::{convert::Infallible, time::Duration};
use stellar_colibri::{
    self as sdk, Client, NetworkConfig, RpcClient, async_trait, http, network::Endpoints,
};
use tokio::{
    net::TcpListener,
    sync::oneshot,
    task::{JoinHandle, JoinSet},
};

const IN_PROCESS: &str = "http://stellar-env.invalid";
fn network(env: &StellarEnv, base: &str) -> NetworkConfig {
    NetworkConfig::custom(env.config().passphrase).with_endpoints(Endpoints {
        rpc_url: Some(format!("{base}/rpc")),
        friendbot_url: Some(format!("{base}/friendbot")),
        allow_http: Some(true),
        ..Default::default()
    })
}
#[async_trait]
impl sdk::rpc::RpcTransport for StellarEnv {
    fn unix_seconds(&self) -> u64 {
        self.state().book.now()
    }
    async fn request(&self, method: &str, params: Value) -> sdk::Result<Value> {
        let mut v = self.rpc(method, params).map_err(|e| match e {
            EnvError::Io(_) => http::TRANSPORT.error(e.to_string()),
            _ => sdk::rpc::SERVER.error(e.to_string()),
        })?;
        if method == "getNetwork" {
            v["friendbotUrl"] = format!("{IN_PROCESS}/friendbot").into();
        }
        Ok(v)
    }
}
#[async_trait]
impl http::Transport for StellarEnv {
    async fn send(&self, r: http::Request) -> sdk::Result<http::Response> {
        if r.url.origin().ascii_serialization() != IN_PROCESS {
            return Err(http::TRANSPORT.error("external request in offline environment"));
        }
        let (status, v) = self.route(r.method.as_str(), &r.url, &r.body);
        let encoded = v.to_string().into_bytes();
        if encoded.len() > r.max_bytes {
            return Err(http::LIMIT.error("environment response too large"));
        }
        Ok(http::Response::new(status, encoded))
    }
}

impl StellarEnv {
    /// A normal Colibri client whose RPC and HTTP requests stay inside this environment.
    /// Its transaction builder observes ledger time. No listener or Docker process is needed.
    /// Pass the returned client directly to the application. Its placeholder URL cannot
    /// be used by an external HTTP client. Use [Self::serve] for a real loopback URL.
    pub fn client(&self) -> Client {
        Client::with_clients(
            network(self, IN_PROCESS),
            RpcClient::with_transport(self.clone()),
            http::HttpClient::with_transport(self.clone()),
        )
    }
    /// Listen on a system-assigned loopback port. Keep the returned guard alive.
    /// Requires a Tokio runtime with I/O enabled. The returned [Server] shares this ledger.
    /// A normal client built from [Server::network_config] uses its own system clock.
    ///
    /// ```rust
    /// use stellar_colibri::Client;
    /// use stellar_colibri_testkit::env::StellarEnv;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let env = StellarEnv::new();
    ///     let server = env.serve().await?;
    ///     let client = Client::new(server.network_config())?;
    ///     env.advance_ledgers(2)?;
    ///     assert_eq!(client.rpc().latest_ledger().await?.sequence, 3);
    ///     server.shutdown().await;
    ///     Ok(())
    /// }
    /// ```
    pub async fn serve(&self) -> EnvResult<Server> {
        self.serve_on(0).await
    }
    /// Bind the HTTP endpoints to 127.0.0.1 on a specific port. Pass zero to ask the OS.
    /// Returns an I/O error if the port is unavailable. Requires a Tokio runtime with I/O.
    pub async fn serve_on(&self, port: u16) -> EnvResult<Server> {
        let (socket, address) = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port))
            .await
            .and_then(|socket| socket.local_addr().map(|addr| (socket, addr)))?;
        let base = format!("http://{address}");
        let config = network(self, &base);
        let env = self.clone();
        let (stop, signal) = oneshot::channel();
        let task = tokio::spawn(listen(socket, env, base, signal));
        Ok(Server {
            config,
            task,
            stop: Some(stop),
        })
    }
    /// Enter manual mode and close ledgers on a wall-clock interval. A zero duration is rejected.
    /// Each tick advances simulated time by [EnvConfig::close_seconds]. The first close follows
    /// the first real-time period. Dropping the guard stops the task and keeps manual mode.
    /// Restore [CloseMode::Auto] explicitly to close on the next admission.
    pub fn interval(&self, period: Duration) -> EnvResult<LedgerTimer> {
        require(!period.is_zero(), "zero interval")?;
        self.set_mode(CloseMode::Manual);
        let env = self.clone();
        Ok(LedgerTimer(tokio::spawn(async move {
            loop {
                tokio::time::sleep(period).await;
                env.close_ledger()?;
            }
        })))
    }
}

/// Loopback HTTP server guard. Dropping it cancels the listener and active connection tasks.
#[must_use]
pub struct Server {
    config: NetworkConfig,
    task: JoinHandle<()>,
    stop: Option<oneshot::Sender<()>>,
}
impl Server {
    /// Pass this configuration to Colibri's Client::new. Includes RPC and Friendbot. The simulator does not provide Horizon.
    pub fn network_config(&self) -> NetworkConfig {
        self.config.clone()
    }
    /// HTTP JSON-RPC URL for other clients or processes.
    pub fn rpc_url(&self) -> &str {
        self.config.rpc_url().expect("server RPC endpoint")
    }
    /// Stop serving and wait for the listener to exit.
    pub async fn shutdown(mut self) {
        let _ = self.stop.take().expect("one shutdown").send(());
        let _ = (&mut self.task).await;
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}
/// Wall-clock ledger driver. Dropping it leaves the environment in manual mode.
#[must_use]
pub struct LedgerTimer(JoinHandle<EnvResult<()>>);
impl Drop for LedgerTimer {
    fn drop(&mut self) {
        self.0.abort();
    }
}

async fn listen(
    socket: TcpListener,
    env: StellarEnv,
    base: String,
    mut stop: oneshot::Receiver<()>,
) {
    let mut connections = JoinSet::new();
    loop {
        let Some((stream, _)) = (tokio::select! {
            accepted=socket.accept()=>accepted.ok(),
            _=&mut stop=>None,
        }) else {
            break;
        };
        while connections.try_join_next().is_some() {}
        let env = env.clone();
        let base = base.clone();
        connections.spawn(async move {
            let service = service_fn(move |r| handle(env.clone(), base.clone(), r));
            let connection = http1::Builder::new().serve_connection(TokioIo::new(stream), service);
            let _ = tokio::time::timeout(Duration::from_secs(30), connection).await;
        });
    }
}
async fn handle(
    env: StellarEnv,
    base: String,
    req: Request<Incoming>,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let (head, body) = req.into_parts();
    let url = http::Url::parse(&format!(
        "{}{}",
        base,
        head.uri.path_and_query().map_or("/", |v| v.as_str())
    ));
    let payload = Limited::new(body, 16 << 20).collect().await;
    let (status, json) = match (url, payload) {
        (Ok(u), Ok(b)) => env.route(head.method.as_str(), &u, &b.to_bytes()),
        _ => (413, json!({"error":"invalid or oversized request"})),
    };
    Ok(Response::builder()
        .status(status)
        .header("Content-Type", "application/json")
        .body(Full::new(Bytes::from(json.to_string())))
        .expect("fixed HTTP response"))
}
