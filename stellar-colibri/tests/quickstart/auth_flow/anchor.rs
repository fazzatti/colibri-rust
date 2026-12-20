//! Loopback SEP-1/10/45 counterpart for Quickstart. Challenges are issued
//! once, verified independently and atomically consumed before token issuance.
//! The synthetic tokens are for testing client context checks only.
use super::*;
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use http_body_util::{BodyExt, Full, Limited};
use hyper::{
    Method, Request, Response,
    body::{Bytes, Incoming},
    server::conn::http1,
    service::service_fn,
};
use hyper_util::rt::TokioIo;
use rand::RngCore;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    convert::Infallible,
    sync::{Arc, Mutex},
};
use stellar_colibri::{
    Result, auth,
    processes::{AuthMode, SimulationOptions},
    signer, values, wire,
};
use tokio::{net::TcpListener, task::JoinHandle};
use url::form_urlencoded;

type Output = Response<Full<Bytes>>;
type Query = HashMap<String, String>;
fn response(status: u16, kind: &str, body: String) -> Output {
    Response::builder()
        .status(status)
        .header("content-type", kind)
        .body(Full::new(body.into()))
        .unwrap()
}
fn json(value: Value) -> Output {
    response(200, "application/json", value.to_string())
}
fn conflict() -> Output {
    response(
        409,
        "application/json",
        json!({"error":"Challenge already used"}).to_string(),
    )
}
fn query(data: &[u8]) -> Query {
    form_urlencoded::parse(data).into_owned().collect()
}
fn data(name: &str, value: &str, source: AccountId) -> Operation {
    Operation {
        source_account: Some(source.into()),
        body: OperationBody::ManageData(ManageDataOp {
            data_name: String64(name.try_into().unwrap()),
            data_value: Some(DataValue(value.as_bytes().try_into().unwrap())),
        }),
    }
}
struct State {
    identity: ServerIdentity,
    server: LocalSigner,
    domain: String,
    domain_signer: LocalSigner,
    allowed: SubmissionFormat,
    contract: ContractId,
    client: Client,
    classic: Mutex<HashMap<[u8; 32], Sep10Verification>>,
    contracts: Mutex<HashMap<String, Sep45Verification>>,
}
impl State {
    fn token(&self, account: &str, domain: Option<&str>) -> Output {
        let now = tx::unix_seconds();
        let mut claims = json!({"iss":format!("http://{}",self.identity.home_domain),"sub":account,"iat":now,"exp":now+300});
        if let Some(d) = domain {
            claims["client_domain"] = json!(d);
        }
        let encoded = URL_SAFE_NO_PAD.encode(claims.to_string());
        json(json!({"token":format!("e30.{encoded}.test")}))
    }
    fn discovery(&self) -> Output {
        let host = &self.identity.home_domain;
        let body = format!(
            "SIGNING_KEY='{}'\nNETWORK_PASSPHRASE='{}'\nWEB_AUTH_ENDPOINT='http://{host}/sep10'\nWEB_AUTH_FOR_CONTRACTS_ENDPOINT='http://{host}/sep45'\nWEB_AUTH_CONTRACT_ID='{}'\n",
            self.server.public_key(),
            self.client.passphrase(),
            self.contract
        );
        response(200, "text/plain", body)
    }
    fn domain_key(&self, q: &Query) -> Option<AccountId> {
        q.get("client_domain")
            .filter(|v| **v == self.domain)
            .map(|_| self.domain_signer.public_key())
    }
    fn classic_challenge(&self, q: Query) -> Result<Output> {
        let home = &self.identity.home_domain;
        let account = q["account"].parse::<AccountId>()?;
        let domain_key = self.domain_key(&q);
        let mut nonce = [0u8; 48];
        rand::rngs::OsRng.fill_bytes(&mut nonce);
        let mut ops = vec![
            data(
                &format!("{home} auth"),
                &STANDARD.encode(nonce),
                account.clone(),
            ),
            data("web_auth_domain", home, self.server.public_key()),
        ];
        let mut request = Sep10Request::new(account);
        if let Some(key) = &domain_key {
            ops.push(data("client_domain", &self.domain, key.clone()));
            request.client_domain = Some(self.domain.clone());
        }
        let now = tx::unix_seconds();
        let tx = Transaction {
            source_account: self.server.public_key().into(),
            fee: 100 * ops.len() as u32,
            seq_num: SequenceNumber(0),
            cond: Preconditions::Time(TimeBounds {
                min_time: TimePoint(now - 1),
                max_time: TimePoint(now + 900),
            }),
            operations: ops.try_into()?,
            ..Default::default()
        };
        let envelope = TransactionEnvelope::Tx(TransactionV1Envelope {
            tx,
            signatures: Default::default(),
        });
        let pass = self.client.passphrase();
        let digest = signer::transaction_hash(&envelope, pass)?;
        let signed = self.server.sign_transaction_xdr(&envelope, pass)?;
        let input = Sep10Verification {
            server: self.identity.clone(),
            request,
            now,
            client_domain_account: domain_key,
        };
        self.classic.lock().unwrap().insert(digest, input);
        Ok(json(
            json!({"transaction":signed,"network_passphrase":pass}),
        ))
    }
    fn classic_submit(&self, raw: &str) -> Result<Output> {
        let tx: TransactionEnvelope = wire::from_base64(raw)?;
        let digest = signer::transaction_hash(&tx, self.client.passphrase())?;
        let Some(mut input) = self.classic.lock().unwrap().get(&digest).cloned() else {
            return Ok(conflict());
        };
        input.now = tx::unix_seconds();
        let challenge = verify_sep10_challenge(raw, &input)?;
        let account = challenge.account().to_string();
        let client = account.parse::<AccountId>()?;
        let signed = |key: &AccountId| {
            signer::signatures(&tx)
                .iter()
                .any(|sig| signer::verify_signature(key, &digest, &sig.signature.0))
        };
        if !signed(&client)
            || challenge
                .client_domain_account()
                .is_some_and(|key| !signed(key))
        {
            return Err(SEP10_SIGNING_FAILED.failure());
        }
        if self.classic.lock().unwrap().remove(&digest).is_none() {
            return Ok(conflict());
        }
        Ok(self.token(&account, challenge.client_domain()))
    }
    async fn contract_challenge(&self, q: Query) -> Result<Output> {
        let mut request = Sep45Request::new(q["account"].parse::<ContractId>()?);
        let home = &self.identity.home_domain;
        let domain_key = self.domain_key(&q);
        let expiration = self.client.rpc().latest_ledger().await?.sequence + 30;
        let mut args = vec![
            ("account", values::string(request.account.to_string())?),
            ("home_domain", values::string(home)?),
            ("web_auth_domain", values::string(home)?),
            (
                "web_auth_domain_account",
                values::string(self.server.public_key().to_string())?,
            ),
            (
                "nonce",
                values::string(hex::encode(stellar_colibri::generate_random_salt()))?,
            ),
        ];
        if let Some(account) = &domain_key {
            args.push(("client_domain", values::string(&self.domain)?));
            args.push((
                "client_domain_account",
                values::string(account.to_string())?,
            ));
            request.client_domain = Some(self.domain.clone());
        }
        let tx = sep45_simulation_transaction(
            self.contract.clone(),
            values::record(args)?,
            AuthorizationEntries::default(),
        );
        let record = self
            .client
            .rpc()
            .simulate(
                &tx,
                SimulationOptions {
                    auth_mode: Some(AuthMode::Record),
                    ..Default::default()
                },
            )
            .await?;
        let mut entries: AuthorizationEntries = record.auth().to_vec().try_into()?;
        let mut key = None;
        for entry in entries.iter_mut() {
            // Recording can emit V2, while the SEP-45 fixture uses the legacy arm.
            if let SorobanCredentials::AddressV2(c) = &entry.credentials {
                entry.credentials = SorobanCredentials::Address(c.clone())
            }
            if auth::address_signer(entry)? == &self.server.address() {
                *entry = self.server.authorize_entry(
                    entry,
                    expiration,
                    self.client.passphrase(),
                    None,
                )?;
                key = Some(wire::base64(entry)?);
            }
        }
        let input = Sep45Verification {
            server: self.identity.clone(),
            request,
            client_domain_account: domain_key,
            web_auth_contract_id: self.contract.clone(),
            latest_ledger: record.latest_ledger,
        };
        self.contracts
            .lock()
            .unwrap()
            .insert(key.ok_or_else(|| SEP45_CHAL_INVALID_ROLE.failure())?, input);
        let raw = encode_sep45_authorization_entries(&entries)?;
        Ok(json(
            json!({"authorization_entries":raw,"network_passphrase":self.client.passphrase()}),
        ))
    }
    async fn contract_submit(&self, raw: &str) -> Result<Output> {
        let entries = decode_sep45_authorization_entries(raw)?;
        let entry = entries
            .iter()
            .find(|entry| auth::address_signer(entry).ok() == Some(&self.server.address()))
            .ok_or_else(|| SEP45_CHAL_INVALID_ROLE.failure())?;
        let key = wire::base64(entry)?;
        let Some(mut input) = self.contracts.lock().unwrap().get(&key).cloned() else {
            return Ok(conflict());
        };
        input.latest_ledger = self.client.rpc().latest_ledger().await?.sequence;
        let signed = verify_sep45_submission(raw, &input)?;
        simulate_sep45_challenge(&signed, self.client.rpc()).await?;
        if self.contracts.lock().unwrap().remove(&key).is_none() {
            return Ok(conflict());
        }
        Ok(self.token(
            &signed.verified().account.to_string(),
            signed.verified().client_domain.as_deref(),
        ))
    }
    async fn parse(&self, req: Request<Incoming>) -> Result<Query> {
        let format = req.headers()["content-type"].to_str().unwrap().to_string();
        let bytes = Limited::new(req.into_body(), 1024 * 1024)
            .collect()
            .await
            .unwrap()
            .to_bytes();
        match self.allowed {
            SubmissionFormat::Json => {
                assert!(format.starts_with("application/json"));
                serde_json::from_slice(&bytes).map_err(|e| WEBAUTH_TRANSPORT.caused_by(e))
            }
            SubmissionFormat::Form => {
                assert_eq!(format, "application/x-www-form-urlencoded");
                Ok(query(&bytes))
            }
        }
    }
    async fn handle(&self, req: Request<Incoming>) -> Result<Output> {
        let params = query(req.uri().query().unwrap_or("").as_bytes());
        match (req.method(), req.uri().path()) {
            (&Method::GET, "/.well-known/stellar.toml") => Ok(self.discovery()),
            (&Method::GET, "/sep10") => self.classic_challenge(params),
            (&Method::POST, "/sep10") => {
                self.classic_submit(&self.parse(req).await?["transaction"])
            }
            (&Method::GET, "/sep45") => self.contract_challenge(params).await,
            (&Method::POST, "/sep45") => {
                self.contract_submit(&self.parse(req).await?["authorization_entries"])
                    .await
            }
            _ => Err(WEBAUTH_TRANSPORT.failure()),
        }
    }
}

pub(super) struct Server {
    pub home: String,
    pub domain: String,
    pub key: LocalSigner,
    tasks: [JoinHandle<()>; 2],
}
impl Drop for Server {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort()
        }
    }
}
fn listen(listener: TcpListener, state: Arc<State>, wallet: bool) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let state = state.clone();
            tokio::spawn(async move {
                let service = service_fn(move |req| {
                    let state = state.clone();
                    async move {
                        let out = if wallet {
                            response(
                                200,
                                "text/plain",
                                format!("SIGNING_KEY='{}'", state.domain_signer.public_key()),
                            )
                        } else {
                            state.handle(req).await.unwrap_or_else(|e| {
                                eprintln!("test anchor rejected the request: {e:?}");
                                response(
                                    400,
                                    "application/json",
                                    json!({"error":e.code}).to_string(),
                                )
                            })
                        };
                        Ok::<_, Infallible>(out)
                    }
                });
                let _ = http1::Builder::new()
                    .keep_alive(false)
                    .serve_connection(TokioIo::new(stream), service)
                    .await;
            });
        }
    })
}
impl Server {
    pub async fn start(
        client: &Client,
        contracts: &Contracts,
        allowed: SubmissionFormat,
    ) -> SetupResult<Self> {
        let wallet = TcpListener::bind("127.0.0.1:0").await?;
        let anchor = TcpListener::bind("127.0.0.1:0").await?;
        let home = anchor.local_addr()?.to_string();
        let domain = wallet.local_addr()?.to_string();
        let identity = ServerIdentity {
            server_account: contracts.server.public_key(),
            web_auth_domain: home.clone(),
            home_domain: home.clone(),
            network_passphrase: client.passphrase().into(),
        };
        let state = Arc::new(State {
            identity,
            server: contracts.server.clone(),
            domain: domain.clone(),
            domain_signer: contracts.domain.clone(),
            allowed,
            contract: contracts.verifier.clone(),
            client: client.clone(),
            classic: Default::default(),
            contracts: Default::default(),
        });
        Ok(Self {
            home,
            domain,
            key: contracts.domain.clone(),
            tasks: [
                listen(anchor, state.clone(), false),
                listen(wallet, state, true),
            ],
        })
    }
}
