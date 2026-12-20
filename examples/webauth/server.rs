//! A small loopback anchor for the examples. It handles one authentication
//! at a time and keeps the challenge and JWT signing key only in memory.
//! A deployed anchor also needs durable replay protection, TLS, rate limits,
//! service authentication, signing-key rotation and token verification.
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, Mac};
use http_body_util::{BodyExt, Full, Limited};
use hyper::{
    Method, Request, Response,
    body::{Bytes, Incoming},
    server::conn::http1,
    service::service_fn,
};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use sha2::Sha256;
use std::{
    collections::HashMap,
    convert::Infallible,
    sync::{Arc, Mutex},
    time::Duration,
};
use stellar_colibri::{
    Client, ContractId, LocalSigner, generate_random_salt,
    transaction::unix_seconds,
    webauth::{Sep10Verification, Sep45Verification, ServerIdentity},
};
use tokio::{net::TcpListener, task::JoinHandle};
use zeroize::Zeroizing;

#[path = "server/classic.rs"]
mod classic;
#[path = "server/contract.rs"]
mod contract;

type ServerResult<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
type Output = Response<Full<Bytes>>;
type Fields = HashMap<String, String>;

pub struct LocalAnchor {
    pub home: String,
    task: JoinHandle<()>,
}
impl Drop for LocalAnchor {
    fn drop(&mut self) {
        self.task.abort();
    }
}
struct Contracts {
    verifier: ContractId,
    account: ContractId,
}
struct State {
    client: Client,
    server: LocalSigner,
    identity: ServerIdentity,
    contracts: Option<Contracts>,
    classic: Mutex<Option<([u8; 32], Sep10Verification)>>,
    smart: Mutex<Option<(String, Sep45Verification)>>,
    token_key: Zeroizing<[u8; 32]>,
}

impl LocalAnchor {
    pub async fn classic(client: Client) -> std::io::Result<Self> {
        Self::start(client, LocalSigner::generate_random(), None).await
    }

    pub async fn contract(
        client: Client,
        server: LocalSigner,
        verifier: ContractId,
        account: ContractId,
    ) -> std::io::Result<Self> {
        Self::start(client, server, Some(Contracts { verifier, account })).await
    }

    async fn start(
        client: Client,
        server: LocalSigner,
        contracts: Option<Contracts>,
    ) -> std::io::Result<Self> {
        // Bind an ephemeral port and use the exact host and port in each challenge.
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let home = listener.local_addr()?.to_string();
        let identity = ServerIdentity {
            server_account: server.public_key(),
            home_domain: home.clone(),
            web_auth_domain: home.clone(),
            network_passphrase: client.passphrase().into(),
        };
        let state = Arc::new(State {
            client,
            server,
            identity,
            contracts,
            classic: Mutex::new(None),
            smart: Mutex::new(None),
            token_key: Zeroizing::new(generate_random_salt()),
        });

        // Serialize connections so the listener and active request share one owned task.
        let task = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let state = state.clone();
                let service = service_fn(move |request| {
                    let state = state.clone();
                    async move {
                        let output = state.handle(request).await.unwrap_or_else(|_| {
                            json_response(
                                400,
                                json!({"error":"Challenge request or verification failed"}),
                            )
                        });
                        Ok::<_, Infallible>(output)
                    }
                });
                let connection = http1::Builder::new()
                    .keep_alive(false)
                    .serve_connection(TokioIo::new(stream), service);
                let _ = tokio::time::timeout(Duration::from_secs(60), connection).await;
            }
        });
        Ok(Self { home, task })
    }

    pub async fn close(mut self) {
        self.task.abort();
        let _ = (&mut self.task).await;
    }
}

fn respond(status: u16, kind: &str, body: String) -> Output {
    Response::builder()
        .status(status)
        .header("content-type", kind)
        .body(Full::new(body.into()))
        .expect("constant HTTP headers")
}
fn json_response(status: u16, value: Value) -> Output {
    respond(status, "application/json", value.to_string())
}
fn replay() -> Output {
    json_response(409, json!({"error":"Unknown or already used challenge"}))
}
fn form(bytes: &[u8]) -> Fields {
    url::form_urlencoded::parse(bytes).into_owned().collect()
}
async fn post(req: Request<Incoming>, name: &str) -> ServerResult<String> {
    let json = req
        .headers()
        .get("content-type")
        .and_then(|h| h.to_str().ok())
        .is_some_and(|h| h.starts_with("application/json"));
    let bytes = Limited::new(req.into_body(), 1024 * 1024)
        .collect()
        .await?
        .to_bytes();
    let mut fields: Fields = if json {
        serde_json::from_slice(&bytes)?
    } else {
        form(&bytes)
    };
    fields
        .remove(name)
        .ok_or_else(|| "Missing submission field".into())
}

impl State {
    fn discovery(&self) -> Output {
        // Advertise only the protocol selected for this lesson.
        let home = &self.identity.home_domain;
        let mut body = format!(
            "SIGNING_KEY = \"{}\"\nNETWORK_PASSPHRASE = \"{}\"\n",
            self.server.public_key(),
            self.client.passphrase()
        );
        if let Some(config) = &self.contracts {
            body.push_str(&format!("WEB_AUTH_FOR_CONTRACTS_ENDPOINT = \"http://{home}/sep45\"\nWEB_AUTH_CONTRACT_ID = \"{}\"\n",config.verifier));
        } else {
            body.push_str(&format!("WEB_AUTH_ENDPOINT = \"http://{home}/sep10\"\n"));
        }
        respond(200, "text/plain", body)
    }

    fn token(&self, subject: &str) -> ServerResult<Output> {
        // Sign a short-lived demonstration token only after consuming a valid challenge.
        let now = unix_seconds();
        let header = URL_SAFE_NO_PAD.encode(json!({"alg":"HS256","typ":"JWT"}).to_string());
        let claims = URL_SAFE_NO_PAD.encode(
            json!({"iss":"https://colibri.test/webauth","sub":subject,"iat":now,"exp":now+300})
                .to_string(),
        );
        let input = format!("{header}.{claims}");
        let mut mac = Hmac::<Sha256>::new_from_slice(&*self.token_key)?;
        mac.update(input.as_bytes());
        let signature = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
        Ok(json_response(
            200,
            json!({"token":format!("{input}.{signature}")}),
        ))
    }

    async fn handle(&self, req: Request<Incoming>) -> ServerResult<Output> {
        let params = form(req.uri().query().unwrap_or("").as_bytes());
        let account = || params.get("account").ok_or("Expected an account");
        match (req.method(), req.uri().path(), &self.contracts) {
            (&Method::GET, "/.well-known/stellar.toml", _) => Ok(self.discovery()),
            (&Method::GET, "/sep10", None) => self.issue_classic(account()?),
            (&Method::POST, "/sep10", None) => self.check_classic(&post(req, "transaction").await?),
            (&Method::GET, "/sep45", Some(config)) => self.issue_contract(config, account()?).await,
            (&Method::POST, "/sep45", Some(_)) => {
                self.check_contract(&post(req, "authorization_entries").await?)
                    .await
            }
            _ => Ok(json_response(404, json!({"error":"Unknown route"}))),
        }
    }
}
