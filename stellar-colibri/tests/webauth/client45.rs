use super::*;

#[tokio::test]
async fn authenticates_with_bound_contract() -> Result<()> {
    let h = Http::new([offered45(), token45()]);
    let r = ready45();
    let c = client45(&h, &r);
    assert_eq!(c.endpoint(), "https://auth.example.test/sep45");
    assert_eq!(c.web_auth_contract_id(), &contract());
    assert_eq!(c.server(), &server_identity());
    let result = c.authenticate(&request45(), &empty_auth()).await?;
    assert_eq!(result.protocol(), Some(Protocol::Sep45));
    assert_eq!(result.subject().unwrap(), wallet().to_string());
    assert_eq!(
        h.request(0).url.query(),
        Some(format!("account={}&home_domain={HOME}", wallet()).as_str())
    );
    let body: Value = serde_json::from_slice(&h.request(1).body).unwrap();
    assert_eq!(body["authorization_entries"], authorized45().await.to_xdr());
    assert_eq!(
        r.called(),
        [
            "getLatestLedger",
            "getLatestLedger",
            "getLatestLedger",
            "simulateTransaction"
        ]
    );
    Ok(())
}

#[tokio::test]
async fn discovers_only_an_accepted_domain() -> Result<()> {
    let mut payload = claims(&wallet().to_string());
    payload["client_domain"] = json!(DOMAIN);
    let h = Http::new([
        offered_domain45(),
        toml_key(&domain_signer().public_key()),
        response(json!({"token":jwt(payload)})),
    ]);
    let result = client45(&h, &ready45())
        .authenticate(
            &joined45().request,
            &empty_auth().with_domain_signer(&domain_signer()),
        )
        .await?;
    assert_eq!(result.client_domain(), Some(DOMAIN));
    assert!(
        h.request(0)
            .url
            .query()
            .unwrap()
            .contains("client_domain=wallet.test")
    );
    assert_eq!(
        h.request(1).url.as_str(),
        "https://wallet.test/.well-known/stellar.toml"
    );
    let body: Value = serde_json::from_slice(&h.request(2).body).unwrap();
    let entries =
        decode_sep45_authorization_entries(body["authorization_entries"].as_str().unwrap())?;
    assert!(auth::inspect(&entries[2]).signed);
    Ok(())
}

#[tokio::test]
async fn requested_domain_may_be_declined() -> Result<()> {
    let h = Http::new([offered45(), token45()]);
    let result = client45(&h, &ready45())
        .authenticate(&joined45().request, &empty_auth())
        .await?;
    assert_eq!(result.client_domain(), None);
    assert_eq!(h.calls.lock().unwrap().len(), 2);
    Ok(())
}

#[tokio::test]
async fn missing_entries() {
    let h = Http::new([response(json!({}))]);
    let e = client45(&h, &Rpc::default())
        .authenticate(&request45(), &empty_auth())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_CLI_REQUEST_FAILED));
}

#[tokio::test]
async fn wrong_network() {
    let h = Http::new([response(
        json!({"authorization_entries":encoded(pair()),"network_passphrase":"other"}),
    )]);
    let e = client45(&h, &Rpc::default())
        .get_challenge(&request45())
        .await
        .unwrap_err();
    assert!(e.is(WEBAUTH_NETWORK_MISMATCH));
}

#[tokio::test]
async fn malformed_entries() {
    let h = Http::new([response(json!({"authorization_entries":"invalid"}))]);
    let e = client45(&h, &Rpc::default())
        .get_challenge(&request45())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_CHAL_INVALID_XDR));
}

#[tokio::test]
async fn no_discovery_for_unsolicited_domain() {
    let h = Http::new([offered_domain45()]);
    let e = client45(&h, &Rpc::default())
        .get_challenge(&request45())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_CHAL_CLIENT_DOMAIN_UNEXPECTED));
    assert_eq!(h.calls.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn malformed_domain_toml() {
    let h = Http::new([offered_domain45(), Response::new(200, "bad toml =")]);
    let e = client45(&h, &Rpc::default())
        .get_challenge(&joined45().request)
        .await
        .unwrap_err();
    assert!(e.is(SEP45_CHAL_CLIENT_DOMAIN_DISCOVERY));
}

#[tokio::test]
async fn missing_domain_toml_key() {
    let h = Http::new([offered_domain45(), Response::new(200, "VERSION='2.0.0'")]);
    let e = client45(&h, &Rpc::default())
        .get_challenge(&joined45().request)
        .await
        .unwrap_err();
    assert!(e.is(SEP45_CHAL_CLIENT_DOMAIN_SIGNING_KEY));
}

#[tokio::test]
async fn failed_verification_ledger_request() {
    let h = Http::new([offered45()]);
    let r = Rpc::default();
    r.push(Err(http::TIMEOUT.failure()));
    let e = client45(&h, &r)
        .get_challenge(&request45())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_SIM_RPC_FAILED));
}

#[tokio::test]
async fn failed_wallet_skips_simulation() {
    let h = Http::new([offered45()]);
    let r = Rpc::new([latest(100), latest(100)]);
    let key = ContractAuth::custom(|_, _| async { Err(WEBAUTH_OPTION_MISMATCH.failure()) });
    let e = client45(&h, &r)
        .authenticate(&request45(), &Sep45Credentials::new(key))
        .await
        .unwrap_err();
    assert!(e.is(SEP45_AUTH_HANDLER_FAILED));
    assert_eq!(h.calls.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn failed_simulation_skips_submission() {
    let h = Http::new([offered45()]);
    let r = Rpc::new([
        latest(100),
        latest(100),
        latest(101),
        json!({"error":"not authorized"}),
    ]);
    let e = client45(&h, &r)
        .authenticate(&request45(), &empty_auth())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_SIM_ENFORCEMENT_FAILED));
    assert_eq!(h.calls.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn missing_token() {
    let h = Http::new([offered45(), response(json!({"token":123}))]);
    let e = client45(&h, &ready45())
        .authenticate(&request45(), &empty_auth())
        .await
        .unwrap_err();
    assert!(e.is(SEP45_CLI_REQUEST_FAILED));
}

#[tokio::test]
async fn token_for_other_contract() {
    let h = Http::new([
        offered45(),
        response(json!({"token":jwt(claims(&contract().to_string()))})),
    ]);
    let e = client45(&h, &ready45())
        .authenticate(&request45(), &empty_auth())
        .await
        .unwrap_err();
    assert!(e.is(WEBAUTH_TOKEN_CONTEXT_MISMATCH));
}

#[tokio::test]
async fn prepare_checks_configured_contract() {
    let mut cfg = config();
    cfg.sep45.as_mut().unwrap().contract_id = wallet();
    let c = Sep45Client::new(&cfg, options45(&Http::default(), &Rpc::default())).unwrap();
    let e = c
        .prepare_challenge(&authorized45().await)
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP45_CLI_INVALID_STATE));
}

#[tokio::test]
async fn submit_checks_bound_server() {
    let challenge = via(&Rpc::new([latest(101), success()]))
        .prepare_challenge(&authorized45().await)
        .await
        .unwrap();
    let mut cfg = config();
    cfg.signing_key = user().public_key();
    let c = Sep45Client::new(&cfg, options45(&Http::default(), &Rpc::default())).unwrap();
    assert!(
        c.submit_challenge(&challenge)
            .await
            .unwrap_err()
            .is(SEP45_CLI_INVALID_STATE)
    );
}
