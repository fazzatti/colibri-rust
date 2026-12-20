use super::*;
fn config10(raw: &str) -> WebAuthConfig {
    WebAuthConfig {
        sep10: Some(Sep10Endpoint {
            endpoint: raw.into(),
        }),
        sep45: None,
        ..config()
    }
}
fn config45() -> WebAuthConfig {
    WebAuthConfig {
        sep10: None,
        ..config()
    }
}
fn toml() -> String {
    format!(
        "SIGNING_KEY='{}'\nNETWORK_PASSPHRASE='{TESTNET}'\nWEB_AUTH_ENDPOINT='{ENDPOINT}'\nWEB_AUTH_FOR_CONTRACTS_ENDPOINT='https://{AUTH}/sep45'\nWEB_AUTH_CONTRACT_ID='{}'",
        server().public_key(),
        contract()
    )
}

#[test]
fn direct_configuration_and_protocol_access() -> Result<()> {
    let mut cfg = config();
    cfg.home_domain.push('/');
    let client = WebAuthClient::new(&cfg, WebAuthOptions::new(NetworkConfig::testnet())?)?;
    assert_eq!(client.home_domain(), HOME);
    assert_eq!(client.network().passphrase(), TESTNET);
    assert!(client.supports(Protocol::Sep10));
    assert!(client.supports(Protocol::Sep45));
    assert_eq!(client.sep10()?.endpoint(), ENDPOINT);
    assert_eq!(client.sep45()?.web_auth_contract_id(), &contract());
    assert_eq!(
        client.protocol_for(&user().public_key().to_string())?,
        Protocol::Sep10
    );
    assert_eq!(client.protocol_for(&wallet().to_string())?, Protocol::Sep45);
    Ok(())
}

#[test]
fn shares_existing_client_transport() -> Result<()> {
    let client = Rpc::default().client();
    let webauth = WebAuthClient::new(&config(), &client)?;
    assert_eq!(webauth.network().passphrase(), client.passphrase());
    Ok(())
}

#[test]
fn rejects_empty_domain() {
    let cfg = WebAuthConfig {
        home_domain: "/".into(),
        ..config()
    };
    let e = WebAuthClient::new(&cfg, options(&Http::default()))
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_INCOMPLETE_CONFIGURATION));
}

#[test]
fn rejects_empty_protocol_set() {
    let cfg = WebAuthConfig {
        sep10: None,
        sep45: None,
        ..config()
    };
    let e = WebAuthClient::new(&cfg, options(&Http::default()))
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_INCOMPLETE_CONFIGURATION));
}

#[test]
fn requires_sep10_endpoint_for_direct_sep10() {
    let e = Sep10Client::new(&config45(), options(&Http::default()))
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_PROTOCOL_NOT_ADVERTISED));
}

#[test]
fn requires_sep45_endpoint_for_direct_sep45() {
    let e = Sep45Client::new(&config10(ENDPOINT), options(&Http::default()))
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_PROTOCOL_NOT_ADVERTISED));
}

#[test]
fn rejects_invalid_url() {
    let e = WebAuthClient::new(&config10("not-a-url"), options(&Http::default()))
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_INCOMPLETE_CONFIGURATION));
}

#[test]
fn rejects_unsupported_scheme() {
    let mut opts = options(&Http::default());
    opts.allow_http = Some(true);
    let e = WebAuthClient::new(&config10("ftp://auth.test"), opts)
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_INCOMPLETE_CONFIGURATION));
}

#[test]
fn rejects_insecure_default() {
    let e = WebAuthClient::new(&config10("http://auth.test"), options(&Http::default()))
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_INCOMPLETE_CONFIGURATION));
}

#[test]
fn allows_explicit_local_http() -> Result<()> {
    let mut opts = options(&Http::default());
    opts.allow_http = Some(true);
    let c = WebAuthClient::new(&config10("http://localhost:8000/auth"), opts)?;
    assert_eq!(c.sep10()?.endpoint(), "http://localhost:8000/auth");
    assert!(!c.supports(Protocol::Sep45));
    Ok(())
}

#[test]
fn rejects_user_in_endpoint() {
    let e = WebAuthClient::new(
        &config10("https://user@auth.test"),
        options(&Http::default()),
    )
    .err()
    .unwrap();
    assert!(e.is(WEBAUTH_INCOMPLETE_CONFIGURATION));
}

#[test]
fn rejects_password_in_endpoint() {
    let e = WebAuthClient::new(
        &config10("https://:secret@auth.test"),
        options(&Http::default()),
    )
    .err()
    .unwrap();
    assert!(e.is(WEBAUTH_INCOMPLETE_CONFIGURATION));
}

#[test]
fn rejects_endpoint_fragment() {
    let e = WebAuthClient::new(
        &config10("https://auth.test/#fragment"),
        options(&Http::default()),
    )
    .err()
    .unwrap();
    assert!(e.is(WEBAUTH_INCOMPLETE_CONFIGURATION));
}

#[test]
fn validates_contract_endpoint() {
    let mut cfg = config45();
    cfg.sep45.as_mut().unwrap().endpoint = "http://auth.test/sep45".into();
    let e = WebAuthClient::new(&cfg, options(&Http::default()))
        .err()
        .unwrap();
    assert!(e.is(WEBAUTH_INCOMPLETE_CONFIGURATION));
}

#[test]
fn requires_rpc_for_contract_accounts() {
    let opts = WebAuthOptions::with_http(NetworkConfig::custom(TESTNET), Http::default().http());
    assert!(
        WebAuthClient::new(&config(), opts)
            .err()
            .unwrap()
            .is(WEBAUTH_MISSING_RPC)
    );
}

#[test]
fn configuration_from_toml() -> Result<()> {
    let doc = StellarToml::parse_with(&toml(), Some(HOME), Default::default())?;
    let c = WebAuthClient::from_toml(&doc, options(&Http::default()))?;
    assert_eq!(c.home_domain(), HOME);
    assert_eq!(c.sep10()?.endpoint(), ENDPOINT);
    assert_eq!(c.sep45()?.web_auth_contract_id(), &contract());
    Ok(())
}

#[test]
fn mismatched_toml_network() {
    let doc = StellarToml::parse_with(&toml(), Some(HOME), Default::default()).unwrap();
    let opts = WebAuthOptions::with_http(NetworkConfig::mainnet(), Http::default().http());
    assert!(
        WebAuthClient::from_toml(&doc, opts)
            .err()
            .unwrap()
            .is(WEBAUTH_NETWORK_MISMATCH)
    );
}

#[test]
fn incomplete_toml() {
    let doc = StellarToml::from_string("VERSION='2.0.0'").unwrap();
    assert!(
        WebAuthClient::from_toml(&doc, options(&Http::default()))
            .err()
            .unwrap()
            .is(WEBAUTH_INCOMPLETE_CONFIGURATION)
    );
}

#[tokio::test]
async fn discovery_over_custom_transport() -> Result<()> {
    let h = Http::new([Response::new(200, toml())]);
    let c = WebAuthClient::from_domain(HOME, options(&h)).await?;
    assert_eq!(c.home_domain(), HOME);
    assert!(c.supports(Protocol::Sep45));
    assert_eq!(
        h.request(0).url.as_str(),
        "https://example.test/.well-known/stellar.toml"
    );
    Ok(())
}

#[tokio::test]
async fn local_discovery_uses_opt_in_http() -> Result<()> {
    let h = Http::new([Response::new(
        200,
        format!(
            "SIGNING_KEY='{}'\nWEB_AUTH_ENDPOINT='http://localhost:3000/auth'",
            server().public_key()
        ),
    )]);
    let mut opts = options(&h);
    opts.allow_http = Some(true);
    let c = WebAuthClient::from_domain("localhost:3000", opts).await?;
    assert_eq!(
        h.request(0).url.as_str(),
        "http://localhost:3000/.well-known/stellar.toml"
    );
    assert_eq!(c.sep10()?.endpoint(), "http://localhost:3000/auth");
    Ok(())
}

#[tokio::test]
async fn invalid_discovery_host_precedes_transport() {
    let h = Http::default();
    let e = WebAuthClient::from_domain("anchor.example@other.example", options(&h))
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP1_002));
    assert!(h.calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn account_routes_only_to_sep10() -> Result<()> {
    let h = Http::new([offered10(), token10()]);
    let c = WebAuthClient::new(&config(), options45(&h, &Rpc::default()))?;
    let token = c
        .authenticate(
            &user().public_key().to_string(),
            Sep10Credentials::new(&user()),
            None,
        )
        .await?;
    assert_eq!(token.protocol(), Some(Protocol::Sep10));
    assert_eq!(h.request(0).url.path(), "/sep10");
    assert_eq!(h.request(1).url.path(), "/sep10");
    Ok(())
}

#[tokio::test]
async fn contract_routes_only_to_sep45() -> Result<()> {
    let h = Http::new([offered45(), token45()]);
    let c = WebAuthClient::new(&config(), options45(&h, &ready45()))?;
    let token = c
        .authenticate(&wallet().to_string(), empty_auth(), None)
        .await?;
    assert_eq!(token.protocol(), Some(Protocol::Sep45));
    assert_eq!(h.request(0).url.path(), "/sep45");
    assert_eq!(h.request(1).url.path(), "/sep45");
    Ok(())
}

#[tokio::test]
async fn missing_account_protocol_has_no_fallback() -> Result<()> {
    let c = WebAuthClient::new(&config45(), options(&Http::default()))?;
    assert!(!c.supports(Protocol::Sep10));
    let e = c
        .authenticate(
            &user().public_key().to_string(),
            Sep10Credentials::new(&user()),
            None,
        )
        .await
        .unwrap_err();
    assert!(e.is(WEBAUTH_PROTOCOL_NOT_ADVERTISED));
    Ok(())
}

#[tokio::test]
async fn missing_contract_protocol_has_no_fallback() -> Result<()> {
    let c = WebAuthClient::new(&config10(ENDPOINT), options(&Http::default()))?;
    let e = c
        .authenticate(&wallet().to_string(), empty_auth(), None)
        .await
        .unwrap_err();
    assert!(e.is(WEBAUTH_PROTOCOL_NOT_ADVERTISED));
    Ok(())
}

#[tokio::test]
async fn failure_does_not_downgrade() -> Result<()> {
    let h = Http::new([response(json!({"transaction":"bad"}))]);
    let c = WebAuthClient::new(&config(), options45(&h, &Rpc::default()))?;
    let e = c
        .authenticate(
            &user().public_key().to_string(),
            Sep10Credentials::new(&user()),
            None,
        )
        .await
        .unwrap_err();
    assert!(e.is(SEP10_CHAL_INVALID_XDR));
    assert_eq!(h.calls.lock().unwrap().len(), 1);
    Ok(())
}

#[tokio::test]
async fn cannot_route_bad_account() -> Result<()> {
    let c = WebAuthClient::new(&config(), options(&Http::default()))?;
    let e = c.authenticate("G", empty_auth(), None).await.unwrap_err();
    assert!(e.is(WEBAUTH_INVALID_ACCOUNT));
    Ok(())
}

#[tokio::test]
async fn handler_not_accepted_for_g_address() -> Result<()> {
    let c = WebAuthClient::new(&config(), options(&Http::default()))?;
    let e = c
        .authenticate(&user().public_key().to_string(), empty_auth(), None)
        .await
        .unwrap_err();
    assert!(e.is(WEBAUTH_OPTION_MISMATCH));
    Ok(())
}

#[tokio::test]
async fn signer_and_memo_not_accepted_for_c_address() -> Result<()> {
    let c = WebAuthClient::new(&config(), options(&Http::default()))?;
    let e = c
        .authenticate(
            &wallet().to_string(),
            WebAuthCredentials::with_memo(Sep10Credentials::new(&user()), 12),
            None,
        )
        .await
        .unwrap_err();
    assert!(e.is(WEBAUTH_OPTION_MISMATCH));
    Ok(())
}
struct CancelOnPost(CancellationToken);
#[async_trait]
impl Transport for CancelOnPost {
    async fn send(&self, req: Request) -> Result<Response> {
        if req.method == http::Method::GET {
            return Ok(offered10());
        }
        self.0.cancel();
        std::future::pending().await
    }
}

#[tokio::test]
async fn cancel_outstanding_exchange() -> Result<()> {
    let key = user();
    let credentials = Sep10Credentials::new(&key);
    let mut opts = options(&Http::default());
    opts.http = HttpClient::with_transport(CancelOnPost(credentials.signal.clone()));
    let c = Sep10Client::new(&config(), opts)?;
    let e = c
        .authenticate(&input().request, &credentials)
        .await
        .unwrap_err();
    assert_eq!(e.data().unwrap()["cancelled"], true);
    Ok(())
}
#[test]
fn direct_sep10_requires_valid_home_domain() {
    let cfg = WebAuthConfig {
        home_domain: "".into(),
        ..config()
    };
    assert!(
        Sep10Client::new(&cfg, options(&Http::default()))
            .err()
            .unwrap()
            .is(WEBAUTH_INCOMPLETE_CONFIGURATION)
    );
}
