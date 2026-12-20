use super::*;
use serde_json::json;
use stellar_colibri::{DeployOptions, webauth::*};
use tokio::sync::OnceCell;
#[path = "../support/passkey.rs"]
mod passkey;
use passkey::Passkey;
mod anchor;
use anchor::Server;
const WEB_AUTH: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/web_auth_contract.wasm");
const PASSKEY: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/passkey_account_contract.wasm");
const SIGNATURELESS: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/signatureless_account_contract.wasm");

struct Contracts {
    server: LocalSigner,
    domain: LocalSigner,
    verifier: ContractId,
    passkey: Passkey,
    account: ContractId,
    signatureless: ContractId,
}
impl Contracts {
    fn credentials(&self) -> Sep45Credentials<'_> {
        Sep45Credentials::new(ContractAuth::custom(move |entry, ctx| async move {
            self.passkey.authorize(&entry, &ctx)
        }))
    }
    fn request(&self) -> Sep45Request {
        Sep45Request::new(self.account.clone())
    }
}
async fn contracts(c: &Client) -> SetupResult<&'static Contracts> {
    static ENV: OnceCell<Contracts> = OnceCell::const_new();
    ENV.get_or_try_init(|| async {
        let server = funded(c).await?;
        let domain = funded(c).await?;
        let passkey = Passkey::generate();
        let verifier = deploy(c, &server, WEB_AUTH, DeployOptions::default())
            .await?
            .id()?
            .clone();
        let init = DeployOptions::default().constructor(json!({"public_key":passkey.public_key()}));
        let account = deploy(c, &server, PASSKEY, init).await?.id()?.clone();
        let signatureless = deploy(c, &server, SIGNATURELESS, DeployOptions::default())
            .await?
            .id()?
            .clone();
        Ok(Contracts {
            server,
            domain,
            passkey,
            verifier,
            account,
            signatureless,
        })
    })
    .await
}
struct Environment {
    sdk: Client,
    web: WebAuthClient,
    contracts: &'static Contracts,
    anchor: Server,
}
async fn setup(format: SubmissionFormat) -> SetupResult<Environment> {
    let sdk = client();
    let contracts = contracts(&sdk).await?;
    let anchor = Server::start(&sdk, contracts, format).await?;
    let options = WebAuthOptions {
        allow_http: Some(true),
        submission_format: format,
        ..(&sdk).into()
    };
    let web = WebAuthClient::from_domain(&anchor.home, options).await?;
    Ok(Environment {
        web,
        contracts,
        anchor,
        sdk,
    })
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn discovery_routes_classic_accounts() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    assert!(env.web.supports(Protocol::Sep10));
    assert!(env.web.supports(Protocol::Sep45));
    let wallet = LocalSigner::generate_random();
    let id = wallet.public_key().to_string();
    let token = env
        .web
        .authenticate(&id, Sep10Credentials::new(&wallet), None)
        .await?;
    assert_eq!(token.protocol(), Some(Protocol::Sep10));
    assert_eq!(token.account(), Some(id.as_str()));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn discovery_routes_smart_accounts() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let id = env.contracts.account.to_string();
    let token = env
        .web
        .authenticate(&id, env.contracts.credentials(), None)
        .await?;
    assert_eq!(token.protocol(), Some(Protocol::Sep45));
    assert_eq!(token.account(), Some(id.as_str()));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn classic_challenge_lifecycle() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let wallet = LocalSigner::generate_random();
    let c = env.web.sep10()?;
    let pending = c
        .get_challenge(&Sep10Request::new(wallet.public_key()))
        .await?;
    let proof = c
        .sign_challenge(&pending, &Sep10Credentials::new(&wallet))
        .await?;
    assert_ne!(pending.to_xdr(), proof.to_xdr());
    let token = c.submit_challenge(&proof).await?;
    assert_eq!(token.protocol(), Some(Protocol::Sep10));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn contract_challenge_lifecycle() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let c = env.web.sep45()?;
    let pending = c.get_challenge(&env.contracts.request()).await?;
    let signed = c
        .authorize_challenge(&pending, &env.contracts.credentials())
        .await?;
    assert!(signed.valid_until_ledger_seq() > pending.server_expiration_ledger() - 30);
    assert_ne!(signed.to_xdr(), pending.to_xdr());
    let proof = c.prepare_challenge(&signed).await?;
    assert!(!proof.receipt().transaction_xdr.is_empty());
    let token = c.submit_challenge(&proof).await?;
    assert_eq!(token.protocol(), Some(Protocol::Sep45));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn signatureless_contract_account() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let request = Sep45Request::new(env.contracts.signatureless.clone());
    let token = env
        .web
        .sep45()?
        .authenticate(&request, &Sep45Credentials::new(ContractAuth::none()))
        .await?;
    assert_eq!(token.account().unwrap(), request.account.to_string());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn sep10_client_domain() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let s = LocalSigner::generate_random();
    let key = &env.anchor.key;
    let creds = Sep10Credentials::new(&s).with_domain_signer(key);
    let token = env
        .web
        .authenticate(&s.public_key().to_string(), creds, Some(&env.anchor.domain))
        .await?;
    assert_eq!(token.client_domain(), Some(env.anchor.domain.as_str()));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn sep45_client_domain() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let credentials = env
        .contracts
        .credentials()
        .with_domain_signer(&env.anchor.key);
    let token = env
        .web
        .authenticate(
            &env.contracts.account.to_string(),
            credentials,
            Some(&env.anchor.domain),
        )
        .await?;
    assert_eq!(token.client_domain(), Some(env.anchor.domain.as_str()));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn sep10_submits_as_form() -> TestResult {
    let env = setup(SubmissionFormat::Form).await?;
    let s = LocalSigner::generate_random();
    let token = env
        .web
        .sep10()?
        .authenticate(
            &Sep10Request::new(s.public_key()),
            &Sep10Credentials::new(&s),
        )
        .await?;
    assert_eq!(token.protocol(), Some(Protocol::Sep10));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn sep45_submits_as_form() -> TestResult {
    let env = setup(SubmissionFormat::Form).await?;
    let token = env
        .web
        .sep45()?
        .authenticate(&env.contracts.request(), &env.contracts.credentials())
        .await?;
    assert_eq!(token.protocol(), Some(Protocol::Sep45));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn sequential_replay_is_rejected() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let c = env.web.sep45()?;
    let pending = c.get_challenge(&env.contracts.request()).await?;
    let signed = c
        .authorize_challenge(&pending, &env.contracts.credentials())
        .await?;
    let proof = c.prepare_challenge(&signed).await?;
    c.submit_challenge(&proof).await?;
    let e = c.submit_challenge(&proof).await.unwrap_err();
    assert!(e.is(WEBAUTH_TRANSPORT));
    assert_eq!(e.data().unwrap()["status"], 409);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn concurrent_replay_succeeds_once() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let c = env.web.sep45()?;
    let pending = c.get_challenge(&env.contracts.request()).await?;
    let signed = c
        .authorize_challenge(&pending, &env.contracts.credentials())
        .await?;
    let proof = c.prepare_challenge(&signed).await?;
    let (a, b) = tokio::join!(c.submit_challenge(&proof), c.submit_challenge(&proof));
    assert_ne!(a.is_ok(), b.is_ok());
    let error = a.err().or(b.err()).unwrap();
    assert_eq!(error.data().unwrap()["status"], 409);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn expired_user_authorization_precedes_simulation() -> TestResult {
    use tokio::time::{Duration, sleep, timeout};
    let env = setup(SubmissionFormat::Json).await?;
    let c = env.web.sep45()?;
    let pending = c.get_challenge(&env.contracts.request()).await?;
    let signed = c
        .authorize_challenge(&pending, &env.contracts.credentials().with_validity(1))
        .await?;
    timeout(Duration::from_secs(20), async {
        while env.sdk.rpc().latest_ledger().await?.sequence < signed.valid_until_ledger_seq() {
            sleep(Duration::from_millis(250)).await;
        }
        Ok::<_, stellar_colibri::ColibriError>(())
    })
    .await??;
    let e = c.prepare_challenge(&signed).await.err().unwrap();
    assert!(e.is(SEP45_AUTH_EXPIRED));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn rejects_wrong_challenge() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let c = env.web.sep45()?;
    let key = &env.contracts.passkey;
    let challenge = c.get_challenge(&env.contracts.request()).await?;
    let handler = ContractAuth::custom(move |entry, ctx| async move {
        let mut assertion = key.assertion(&entry, &ctx)?;
        let field = std::str::from_utf8(&assertion.client)
            .unwrap()
            .replace("challenge\":\"", "challenge\":\"changed");
        assertion.client = field.into_bytes();
        assertion.attach(&entry, &ctx)
    });
    let signed = c
        .authorize_challenge(&challenge, &Sep45Credentials::new(handler))
        .await?;
    let e = c.prepare_challenge(&signed).await.err().unwrap();
    assert!(e.is(SEP45_SIM_ENFORCEMENT_FAILED));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn rejects_missing_verification_flag() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let c = env.web.sep45()?;
    let key = &env.contracts.passkey;
    let challenge = c.get_challenge(&env.contracts.request()).await?;
    let handler = ContractAuth::custom(move |entry, ctx| async move {
        let mut assertion = key.assertion(&entry, &ctx)?;
        assertion.authenticator[32] &= !4;
        assertion.attach(&entry, &ctx)
    });
    let signed = c
        .authorize_challenge(&challenge, &Sep45Credentials::new(handler))
        .await?;
    let e = c.prepare_challenge(&signed).await.err().unwrap();
    assert!(e.is(SEP45_SIM_ENFORCEMENT_FAILED));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn rejects_wrong_origin() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let c = env.web.sep45()?;
    let key = &env.contracts.passkey;
    let challenge = c.get_challenge(&env.contracts.request()).await?;
    let handler = ContractAuth::custom(move |entry, ctx| async move {
        let mut assertion = key.assertion(&entry, &ctx)?;
        let wrong = std::str::from_utf8(&assertion.client)
            .unwrap()
            .replace("https://colibri.test", "https://wrong.test");
        assertion.client = wrong.into_bytes();
        assertion.attach(&entry, &ctx)
    });
    let signed = c
        .authorize_challenge(&challenge, &Sep45Credentials::new(handler))
        .await?;
    assert!(
        c.prepare_challenge(&signed)
            .await
            .err()
            .unwrap()
            .is(SEP45_SIM_ENFORCEMENT_FAILED)
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn rejects_wrong_relying_party() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let c = env.web.sep45()?;
    let key = &env.contracts.passkey;
    let challenge = c.get_challenge(&env.contracts.request()).await?;
    let handler = ContractAuth::custom(move |entry, ctx| async move {
        let mut assertion = key.assertion(&entry, &ctx)?;
        assertion.authenticator[0] ^= 255;
        assertion.attach(&entry, &ctx)
    });
    let signed = c
        .authorize_challenge(&challenge, &Sep45Credentials::new(handler))
        .await?;
    let e = c.prepare_challenge(&signed).await.err().unwrap();
    assert!(e.is(SEP45_SIM_ENFORCEMENT_FAILED));
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn rejects_corrupted_passkey_signature() -> TestResult {
    let env = setup(SubmissionFormat::Json).await?;
    let c = env.web.sep45()?;
    let key = &env.contracts.passkey;
    let challenge = c.get_challenge(&env.contracts.request()).await?;
    let handler = ContractAuth::custom(move |entry, ctx| async move {
        let mut assertion = key.assertion(&entry, &ctx)?;
        assertion.signature[0] ^= 255;
        assertion.attach(&entry, &ctx)
    });
    let signed = c
        .authorize_challenge(&challenge, &Sep45Credentials::new(handler))
        .await?;
    let e = c.prepare_challenge(&signed).await.err().unwrap();
    assert!(e.is(SEP45_SIM_ENFORCEMENT_FAILED));
    Ok(())
}
