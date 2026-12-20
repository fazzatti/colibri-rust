#[path = "../support/mod.rs"]
mod support;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};
use stellar_colibri::{
    ColibriError, LocalSigner, NetworkConfig, Result, async_trait,
    error::codes::*,
    http::{self, HttpClient, Request, Response, Transport, Url},
    strkey::muxed_account,
    webauth::*,
    xdr::*,
};
use support::{Http, Rpc};

fn server() -> LocalSigner {
    LocalSigner::from_seed([1; 32])
}
fn user() -> LocalSigner {
    LocalSigner::from_seed([2; 32])
}
fn domain_signer() -> LocalSigner {
    LocalSigner::from_seed([3; 32])
}
fn wallet() -> ContractId {
    ContractId(Hash([8; 32]))
}
fn contract() -> ContractId {
    ContractId(Hash([9; 32]))
}
const HOME: &str = "example.test";
const ENDPOINT: &str = "https://auth.example.test/sep10";
const AUTH: &str = "auth.example.test";
const DOMAIN: &str = "wallet.test";
fn endpoint() -> Url {
    ENDPOINT.parse().unwrap()
}
fn jwt(value: Value) -> String {
    format!("e30.{}.x", URL_SAFE_NO_PAD.encode(value.to_string()))
}
fn claims(subject: &str) -> Value {
    json!({"iss":"https://auth.example.test","sub":subject,"iat":90,"exp":110})
}
fn response(value: Value) -> Response {
    Response::new(200, value.to_string())
}
fn transport(h: &Http) -> WebAuthTransport {
    WebAuthTransport::new(h.http())
}
mod token;
mod transport;
use stellar_colibri::{
    EnvelopeSigner,
    network::TESTNET,
    signer::{self, Targeted},
    wire,
};

fn server_identity() -> ServerIdentity {
    ServerIdentity {
        server_account: server().public_key(),
        home_domain: HOME.into(),
        web_auth_domain: AUTH.into(),
        network_passphrase: TESTNET.into(),
    }
}
fn config() -> WebAuthConfig {
    WebAuthConfig {
        signing_key: server().public_key(),
        home_domain: HOME.into(),
        network_passphrase: None,
        sep10: Some(Sep10Endpoint {
            endpoint: ENDPOINT.into(),
        }),
        sep45: Some(Sep45Endpoint {
            endpoint: format!("https://{AUTH}/sep45"),
            contract_id: contract(),
        }),
    }
}
fn options(h: &Http) -> WebAuthOptions {
    WebAuthOptions {
        clock: Arc::new(|| 100),
        ..WebAuthOptions::with_http(NetworkConfig::testnet(), h.http())
    }
}
fn toml_key(key: &AccountId) -> Response {
    Response::new(200, format!("SIGNING_KEY=\"{key}\""))
}

fn manage(name: &str, value: &[u8], source: Option<MuxedAccount>) -> Operation {
    Operation {
        source_account: source,
        body: OperationBody::ManageData(ManageDataOp {
            data_name: String64(name.try_into().unwrap()),
            data_value: Some(DataValue(value.try_into().unwrap())),
        }),
    }
}
fn lead() -> Operation {
    manage(
        "example.test auth",
        base64::engine::general_purpose::STANDARD
            .encode([7; 48])
            .as_bytes(),
        Some(user().public_key().into()),
    )
}
fn web() -> Operation {
    manage(
        "web_auth_domain",
        AUTH.as_bytes(),
        Some(server().public_key().into()),
    )
}
fn domain_op() -> Operation {
    manage(
        "client_domain",
        DOMAIN.as_bytes(),
        Some(domain_signer().public_key().into()),
    )
}
fn time_bounds() -> TimeBounds {
    TimeBounds {
        min_time: TimePoint(90),
        max_time: TimePoint(110),
    }
}
fn tx(ops: Vec<Operation>) -> Transaction {
    Transaction {
        source_account: server().public_key().into(),
        fee: ops.len() as u32 * 100,
        seq_num: SequenceNumber(0),
        cond: Preconditions::Time(time_bounds()),
        operations: ops.try_into().unwrap(),
        ..Default::default()
    }
}
fn ordinary() -> Transaction {
    tx(vec![lead(), web()])
}
fn envelope(body: Transaction) -> TransactionEnvelope {
    TransactionEnvelope::Tx(TransactionV1Envelope {
        tx: body,
        signatures: Default::default(),
    })
}
fn challenge(body: Transaction) -> String {
    server()
        .sign_transaction_xdr(&envelope(body), TESTNET)
        .unwrap()
}
fn wire10() -> String {
    challenge(ordinary())
}
fn domain10() -> String {
    challenge(tx(vec![lead(), web(), domain_op()]))
}
fn input() -> Sep10Verification {
    Sep10Verification {
        server: server_identity(),
        request: Sep10Request::new(user().public_key()),
        client_domain_account: None,
        now: 100,
    }
}
fn joined() -> Sep10Verification {
    let mut opts = input();
    opts.request.client_domain = Some(DOMAIN.into());
    opts.client_domain_account = Some(domain_signer().public_key());
    opts
}
fn client10(h: &Http) -> Sep10Client {
    Sep10Client::new(&config(), options(h)).unwrap()
}
fn pending10() -> Sep10Challenge {
    verify_sep10_challenge(&wire10(), &input()).unwrap()
}
fn domain_challenge() -> Sep10Challenge {
    verify_sep10_challenge(&domain10(), &joined()).unwrap()
}
fn offered10() -> Response {
    response(json!({"transaction":wire10(),"network_passphrase":TESTNET}))
}
fn token10() -> Response {
    response(json!({"token":jwt(claims(&user().public_key().to_string()))}))
}
mod client10;
mod sign10;
mod verify10;
use std::collections::BTreeMap;
use stellar_colibri::{AuthEntrySigner, StellarToml, auth, values};
fn request45() -> Sep45Request {
    Sep45Request::new(wallet())
}
fn input45() -> Sep45Verification {
    Sep45Verification {
        server: server_identity(),
        web_auth_contract_id: contract(),
        request: request45(),
        client_domain_account: None,
        latest_ledger: 100,
    }
}
fn joined45() -> Sep45Verification {
    let mut inp = input45();
    inp.request.client_domain = Some(DOMAIN.into());
    inp.client_domain_account = Some(domain_signer().public_key());
    inp
}
fn fields() -> BTreeMap<&'static str, String> {
    BTreeMap::from([
        ("account", wallet().to_string()),
        ("nonce", "fixture-nonce".into()),
        ("home_domain", HOME.into()),
        ("web_auth_domain", AUTH.into()),
        ("web_auth_domain_account", server().public_key().to_string()),
    ])
}
fn joined_fields() -> BTreeMap<&'static str, String> {
    let mut m = fields();
    m.insert("client_domain", DOMAIN.into());
    m.insert(
        "client_domain_account",
        domain_signer().public_key().to_string(),
    );
    m
}
fn arg(m: BTreeMap<&str, String>) -> ScVal {
    values::record(
        m.into_iter()
            .map(|(key, val)| (key, values::string(val).unwrap())),
    )
    .unwrap()
}
fn wallet_address() -> ScAddress {
    ScAddress::Contract(wallet())
}
fn entry45(address: ScAddress, argument: ScVal) -> SorobanAuthorizationEntry {
    let f = InvokeContractArgs {
        contract_address: ScAddress::Contract(contract()),
        function_name: ScSymbol("web_auth_verify".try_into().unwrap()),
        args: vec![argument].try_into().unwrap(),
    };
    SorobanAuthorizationEntry {
        credentials: SorobanCredentials::Address(SorobanAddressCredentials {
            address,
            nonce: 42,
            signature_expiration_ledger: 0,
            signature: ScVal::Void,
        }),
        root_invocation: SorobanAuthorizedInvocation {
            function: SorobanAuthorizedFunction::ContractFn(f),
            sub_invocations: Default::default(),
        },
    }
}
fn pair45(argument: ScVal) -> Vec<SorobanAuthorizationEntry> {
    let server = server()
        .authorize_entry(
            &entry45(server().address(), argument.clone()),
            200,
            TESTNET,
            None,
        )
        .unwrap();
    vec![entry45(wallet_address(), argument), server]
}
fn pair() -> Vec<SorobanAuthorizationEntry> {
    pair45(arg(fields()))
}
fn triple() -> Vec<SorobanAuthorizationEntry> {
    let v = arg(joined_fields());
    let mut entries = pair45(v.clone());
    entries.push(entry45(domain_signer().address(), v));
    entries
}
fn encoded(entries: Vec<SorobanAuthorizationEntry>) -> String {
    encode_sep45_authorization_entries(&entries.try_into().unwrap()).unwrap()
}
fn pending45() -> Sep45Challenge {
    verify_sep45_challenge(&encoded(pair()), &input45()).unwrap()
}
fn pending_domain45() -> Sep45Challenge {
    verify_sep45_challenge(&encoded(triple()), &joined45()).unwrap()
}
fn creds(entry: &mut SorobanAuthorizationEntry) -> &mut SorobanAddressCredentials {
    let SorobanCredentials::Address(creds) = &mut entry.credentials else {
        unreachable!()
    };
    creds
}
fn call(entry: &mut SorobanAuthorizationEntry) -> &mut InvokeContractArgs {
    let SorobanAuthorizedFunction::ContractFn(c) = &mut entry.root_invocation.function else {
        unreachable!()
    };
    c
}
fn nested() -> ScVal {
    let mut v = ScVal::Void;
    for _ in 0..120 {
        v = values::vector(vec![v]).unwrap();
    }
    v
}
fn options45(h: &Http, r: &Rpc) -> WebAuthOptions {
    WebAuthOptions {
        rpc: Some(r.rpc()),
        ..options(h)
    }
}
fn client45(h: &Http, r: &Rpc) -> Sep45Client {
    Sep45Client::new(&config(), options45(h, r)).unwrap()
}
fn via(r: &Rpc) -> Sep45Client {
    client45(&Http::default(), r)
}
fn offered45() -> Response {
    response(json!({"authorization_entries":encoded(pair())}))
}
fn offered_domain45() -> Response {
    response(json!({"authorization_entries":encoded(triple()),"network_passphrase":TESTNET}))
}
fn token45() -> Response {
    response(json!({"token":jwt(claims(&wallet().to_string()))}))
}
fn latest(ledger: u32) -> Value {
    json!({"sequence":ledger})
}
fn footprint(read_only: Vec<LedgerKey>, read_write: Vec<LedgerKey>) -> String {
    let mut data = SorobanTransactionData::default();
    data.resources.footprint.read_only = read_only.try_into().unwrap();
    data.resources.footprint.read_write = read_write.try_into().unwrap();
    wire::base64(&data).unwrap()
}
fn success() -> Value {
    json!({"transactionData":footprint(vec![],vec![]),"minResourceFee":"100","latestLedger":101})
}
fn ready45() -> Rpc {
    Rpc::new([latest(100), latest(100), latest(100), success()])
}
fn empty_auth() -> Sep45Credentials<'static> {
    Sep45Credentials::new(ContractAuth::none())
}
async fn authorized45() -> Sep45AuthorizedChallenge {
    via(&Rpc::new([latest(100)]))
        .authorize_challenge(&pending45(), &empty_auth())
        .await
        .unwrap()
}
mod assertions;
mod authorize45;
mod client;
mod client45;
#[path = "../support/passkey.rs"]
mod passkey;
mod simulation45;
mod verify45;
