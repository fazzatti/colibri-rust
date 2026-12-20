use super::*;
use http::Method;

#[tokio::test]
async fn immutable_lifecycle() -> Result<()> {
    let h = Http::new([offered10(), token10()]);
    let c = client10(&h);
    let proof = c.get_challenge(&input().request).await?;
    let mut copy = proof.transaction().clone();
    if let TransactionEnvelope::Tx(t) = &mut copy {
        t.signatures = Default::default()
    }
    assert_eq!(signer::signatures(proof.transaction()).len(), 1);
    let signed = c
        .sign_challenge(&proof, &Sep10Credentials::new(&user()))
        .await?;
    assert_eq!(signer::signatures(signed.transaction()).len(), 2);
    let token = c.submit_challenge(&signed).await?;
    assert_eq!(token.subject().unwrap(), user().public_key().to_string());
    assert_eq!(token.protocol(), Some(Protocol::Sep10));
    assert_eq!(h.request(0).method, Method::GET);
    assert_eq!(
        h.request(0).url.query(),
        Some(format!("account={}&home_domain={HOME}", user().public_key()).as_str())
    );
    assert_eq!(
        h.request(1).body,
        json!({"transaction":signed.to_xdr()})
            .to_string()
            .as_bytes()
    );
    assert_eq!(c.endpoint(), ENDPOINT);
    Ok(())
}

#[tokio::test]
async fn account_only() -> Result<()> {
    let h = Http::new([offered10(), token10()]);
    let result = client10(&h)
        .authenticate(&input().request, &Sep10Credentials::new(&user()))
        .await?;
    assert_eq!(result.account().unwrap(), user().public_key().to_string());
    assert_eq!(h.calls.lock().unwrap().len(), 2);
    Ok(())
}

#[tokio::test]
async fn domain_requested_but_omitted() -> Result<()> {
    let h = Http::new([offered10(), token10()]);
    let token = client10(&h)
        .authenticate(&joined().request, &Sep10Credentials::new(&user()))
        .await?;
    assert_eq!(token.client_domain(), None);
    assert_eq!(h.calls.lock().unwrap().len(), 2);
    assert!(
        h.request(0)
            .url
            .query()
            .unwrap()
            .contains("client_domain=wallet.test")
    );
    Ok(())
}

#[tokio::test]
async fn domain_discovered_after_offer() -> Result<()> {
    let mut claims = claims(&user().public_key().to_string());
    claims["client_domain"] = json!(DOMAIN);
    let h = Http::new([
        response(json!({"transaction":domain10()})),
        toml_key(&domain_signer().public_key()),
        response(json!({"token":jwt(claims)})),
    ]);
    let token = client10(&h)
        .authenticate(
            &joined().request,
            &Sep10Credentials::new(&user()).with_domain_signer(&domain_signer()),
        )
        .await?;
    assert_eq!(token.client_domain(), Some(DOMAIN));
    assert_eq!(h.calls.lock().unwrap().len(), 3);
    assert_eq!(
        h.request(1).url.as_str(),
        "https://wallet.test/.well-known/stellar.toml"
    );
    let body: Value = serde_json::from_slice(&h.request(2).body).unwrap();
    let envelope = wire::from_base64(body["transaction"].as_str().unwrap())?;
    assert_eq!(signer::signatures(&envelope).len(), 3);
    Ok(())
}

#[tokio::test]
async fn muxed_memo_rejected_before_transport() {
    let req = Sep10Request {
        account: muxed_account(&user().public_key(), 6),
        memo: Some(1),
        client_domain: None,
    };
    let e = client10(&Http::default())
        .get_challenge(&req)
        .await
        .unwrap_err();
    assert!(e.is(WEBAUTH_OPTION_MISMATCH))
}

#[tokio::test]
async fn missing_transaction() {
    let h = Http::new([response(json!({}))]);
    let e = client10(&h)
        .get_challenge(&input().request)
        .await
        .unwrap_err();
    assert!(e.is(SEP10_CLIENT_REQUEST_FAILED))
}

#[tokio::test]
async fn wrong_response_network() {
    let h = Http::new([response(
        json!({"transaction":wire10(),"network_passphrase":"another"}),
    )]);
    let e = client10(&h)
        .get_challenge(&input().request)
        .await
        .unwrap_err();
    assert!(e.is(WEBAUTH_NETWORK_MISMATCH));
    assert_eq!(e.data().unwrap()["expected"], TESTNET)
}

#[tokio::test]
async fn bad_response_xdr() {
    let h = Http::new([response(json!({"transaction":"malformed"}))]);
    let e = client10(&h)
        .get_challenge(&input().request)
        .await
        .unwrap_err();
    assert!(e.is(SEP10_CHAL_INVALID_XDR))
}

#[tokio::test]
async fn domain_not_requested() {
    let h = Http::new([response(json!({"transaction":domain10()}))]);
    let e = client10(&h)
        .get_challenge(&input().request)
        .await
        .unwrap_err();
    assert!(e.is(SEP10_CHAL_CLIENT_DOMAIN_UNEXPECTED));
    assert_eq!(h.calls.lock().unwrap().len(), 1)
}

#[tokio::test]
async fn domain_not_reachable() {
    let h = Http::new([
        response(json!({"transaction":domain10()})),
        Response::new(404, []),
    ]);
    let e = client10(&h)
        .get_challenge(&joined().request)
        .await
        .unwrap_err();
    assert!(e.is(SEP10_CHAL_CLIENT_DOMAIN_DISCOVERY));
    assert!(std::error::Error::source(&e).is_some())
}

#[tokio::test]
async fn domain_missing_key() {
    let h = Http::new([
        response(json!({"transaction":domain10()})),
        Response::new(200, "VERSION=\"2.0.0\""),
    ]);
    let e = client10(&h)
        .get_challenge(&joined().request)
        .await
        .unwrap_err();
    assert!(e.is(SEP10_CHAL_CLIENT_DOMAIN_SIGNING_KEY))
}

#[tokio::test]
async fn no_signers() {
    let signer = user();
    let mut options = Sep10Credentials::new(&signer);
    options.signers.clear();
    let e = client10(&Http::default())
        .sign_challenge(&pending10(), &options)
        .await
        .err()
        .unwrap();
    assert!(e.is(SEP10_SIGNING_FAILED))
}

#[tokio::test]
async fn signed_for_another_origin() {
    let c = client10(&Http::default());
    let signed = c
        .sign_challenge(&pending10(), &Sep10Credentials::new(&user()))
        .await
        .unwrap();
    let cfg = WebAuthConfig {
        home_domain: "elsewhere.test".into(),
        ..config()
    };
    let other = Sep10Client::new(&cfg, options(&Http::default())).unwrap();
    assert!(
        other
            .submit_challenge(&signed)
            .await
            .unwrap_err()
            .is(SEP10_INVALID_STATE)
    )
}

#[tokio::test]
async fn no_token() {
    let h = Http::new([offered10(), response(json!({"token":false}))]);
    let e = client10(&h)
        .authenticate(&input().request, &Sep10Credentials::new(&user()))
        .await
        .unwrap_err();
    assert!(e.is(SEP10_CLIENT_REQUEST_FAILED))
}

#[tokio::test]
async fn retrieval_denied() {
    let h = Http::new([Response::new(400, "unrecognized")]);
    let e = client10(&h)
        .get_challenge(&input().request)
        .await
        .unwrap_err();
    assert!(e.is(WEBAUTH_TRANSPORT))
}

#[tokio::test]
async fn exchange_denied() {
    let h = Http::new([offered10(), Response::new(403, "rejected")]);
    let e = client10(&h)
        .authenticate(&input().request, &Sep10Credentials::new(&user()))
        .await
        .unwrap_err();
    assert!(e.is(WEBAUTH_TRANSPORT))
}

#[tokio::test]
async fn subject_mismatch() {
    let h = Http::new([offered10(), response(json!({"token":jwt(claims("other"))}))]);
    let e = client10(&h)
        .authenticate(&input().request, &Sep10Credentials::new(&user()))
        .await
        .unwrap_err();
    assert!(e.is(WEBAUTH_TOKEN_CONTEXT_MISMATCH))
}

#[tokio::test]
async fn no_domain_signer_when_required() {
    let h = Http::new([
        response(json!({"transaction":domain10()})),
        toml_key(&domain_signer().public_key()),
    ]);
    let e = client10(&h)
        .authenticate(&joined().request, &Sep10Credentials::new(&user()))
        .await
        .unwrap_err();
    assert!(e.is(SEP10_CLIENT_DOMAIN_SIGNER_MISSING));
    assert_eq!(h.calls.lock().unwrap().len(), 2)
}

#[tokio::test]
async fn memo_bound_token() -> Result<()> {
    let raw = challenge(Transaction {
        memo: Memo::Id(u64::MAX),
        ..ordinary()
    });
    let subject = format!("{}:{}", user().public_key(), u64::MAX);
    let h = Http::new([
        response(json!({"transaction":raw})),
        response(json!({"token":jwt(claims(&subject))})),
    ]);
    let mut request = input().request;
    request.memo = Some(u64::MAX);
    let token = client10(&h)
        .authenticate(&request, &Sep10Credentials::new(&user()))
        .await?;
    assert_eq!(token.subject(), Some(subject.as_str()));
    assert!(
        h.request(0)
            .url
            .query()
            .unwrap()
            .contains("memo=18446744073709551615")
    );
    Ok(())
}

#[tokio::test]
async fn unexpected_domain_key_is_ignored_when_unadvertised() -> Result<()> {
    let proof = pending10();
    let c = client10(&Http::default());
    let signed = c
        .sign_challenge(
            &proof,
            &Sep10Credentials::new(&user()).with_domain_signer(&domain_signer()),
        )
        .await?;
    assert_eq!(signer::signatures(signed.transaction()).len(), 2);
    Ok(())
}
