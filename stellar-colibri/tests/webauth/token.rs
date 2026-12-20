use super::*;
fn context() -> TokenContext {
    TokenContext {
        account: user().public_key().to_string(),
        protocol: Protocol::Sep10,
        memo: None,
        home_domain: HOME.into(),
        web_auth_domain: AUTH.into(),
        client_domain: None,
    }
}
fn valid() -> Value {
    claims(&context().account)
}

#[test]
fn ed25519() {
    assert_eq!(
        protocol_for_account(&user().public_key().to_string()).unwrap(),
        Protocol::Sep10
    )
}

#[test]
fn muxed() {
    assert_eq!(
        protocol_for_account(&muxed_account(&user().public_key(), 33).to_string()).unwrap(),
        Protocol::Sep10
    )
}

#[test]
fn contract_routing() {
    assert_eq!(
        protocol_for_account(&wallet().to_string()).unwrap(),
        Protocol::Sep45
    )
}

#[test]
fn bad_checksum() {
    let mut g = user().public_key().to_string();
    g.replace_range(16..17, "0");
    let e = protocol_for_account(&g).unwrap_err();
    assert!(e.is(WEBAUTH_INVALID_ACCOUNT));
    assert_eq!(e.data().unwrap()["prefix"], "G")
}

#[test]
fn bad_contract() {
    assert!(
        protocol_for_account("C-not-valid")
            .unwrap_err()
            .is(WEBAUTH_INVALID_ACCOUNT)
    )
}

#[test]
fn bad_muxed() {
    assert!(
        protocol_for_account("M-not-valid")
            .unwrap_err()
            .is(WEBAUTH_INVALID_ACCOUNT)
    )
}

#[test]
fn no_secret_echo() {
    let e = protocol_for_account("SSECRET").unwrap_err();
    assert!(e.is(WEBAUTH_UNSUPPORTED_ACCOUNT));
    assert!(!e.to_string().contains("SECRET"));
    assert!(!e.to_json().to_string().contains("SECRET"))
}

#[test]
fn missing_account() {
    assert!(
        protocol_for_account("")
            .unwrap_err()
            .is(WEBAUTH_UNSUPPORTED_ACCOUNT)
    )
}

#[test]
fn auth_error_catalog() {
    let codes = ALL
        .iter()
        .filter(|c| c.source == "@colibri/webauth")
        .collect::<Vec<_>>();
    let unique = codes
        .iter()
        .map(|c| c.code)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(unique.len(), codes.len());
    assert!(
        codes
            .iter()
            .all(|c| c.data(json!("context")).data() == Some(&json!("context")))
    );
    assert!(unique.len() > 60)
}

#[test]
fn shared_error() {
    let d = stellar_colibri::error::Diagnostic {
        root_cause: "network".into(),
        suggestion: "retry".into(),
        materials: vec![],
    };
    let e = WEBAUTH_TRANSPORT
        .error("shared")
        .with_diagnostic(d.clone())
        .with_cause(std::io::Error::other("refused"));
    assert_eq!(e.domain, "auth");
    assert_eq!(e.name, "WebAuthError WEBAUTH_TRANSPORT");
    assert_eq!(e.diagnostic, Some(d));
    assert!(e.to_json()["meta"]["protocol"].is_null());
    assert!(std::error::Error::source(&e).is_some())
}

#[test]
fn sep10_diagnostic() {
    let e = SEP10_CHAL_INVALID_XDR.error("sep10");
    assert_eq!(e.name, "Sep10Error SEP10_CHAL_INVALID_XDR");
    assert_eq!(e.to_json()["meta"]["protocol"], "sep10")
}

#[test]
fn sep45_diagnostic() {
    let e = SEP45_CHAL_INVALID_XDR.error("sep45");
    assert_eq!(e.name, "Sep45Error SEP45_CHAL_INVALID_XDR");
    assert_eq!(e.to_json()["meta"]["protocol"], "sep45")
}

#[test]
fn data_replaces_non_object() {
    let err = WEBAUTH_INVALID_ACCOUNT
        .failure()
        .with_meta(Value::Null)
        .with_data(json!({"kind":"replaced"}));
    assert_eq!(err.data().unwrap()["kind"], "replaced")
}

#[test]
fn data_replaces_empty_metadata() {
    let err =
        ColibriError::new("auth", "@colibri/webauth", "custom", "custom").with_data(json!(10));
    assert_eq!(err.data().unwrap(), 10)
}

#[test]
fn decode_only() {
    let raw = jwt(
        json!({"iss":"https://issuer.test","sub":"subject-ç","iat":100,"exp":200,"jti":"id","client_domain":"wallet.test","custom":{"enabled":true}}),
    );
    let t = WebAuthToken::decode(&raw).unwrap();
    assert_eq!(t.token(), raw);
    assert_eq!(t.protocol(), None);
    assert!(t.account().is_none());
    assert!(t.home_domain().is_none());
    assert!(t.web_auth_domain().is_none());
    assert_eq!(t.subject(), Some("subject-ç"));
    assert_eq!(t.issuer(), Some("https://issuer.test"));
    assert_eq!(t.issued_at().unwrap().unix_timestamp(), 100);
    assert_eq!(t.expires_at().unwrap().unix_timestamp(), 200);
    assert_eq!(t.jti(), Some("id"));
    assert_eq!(t.client_domain(), Some(DOMAIN));
    let mut copy = t.claims().clone();
    copy["sub"] = json!("modified");
    assert_ne!(copy["sub"], t.claims()["sub"]);
    assert_eq!(t.claims()["custom"]["enabled"], true);
    assert_eq!(format!("{t:?}"), "WebAuthToken([REDACTED])")
}

#[test]
fn absent_optional_fields() {
    let t = WebAuthToken::decode(&jwt(json!({}))).unwrap();
    assert_eq!(t.subject(), None);
    assert_eq!(t.issuer(), None);
    assert_eq!(t.issued_at(), None);
    assert_eq!(t.expires_at(), None);
    assert_eq!(t.jti(), None);
    assert_eq!(t.client_domain(), None)
}

#[test]
fn verified_context_and_memo() {
    let ctx = TokenContext {
        memo: Some(42),
        client_domain: Some(DOMAIN.into()),
        ..context()
    };
    let mut data = claims(&format!("{}:42", ctx.account));
    data["client_domain"] = json!(DOMAIN);
    let t = WebAuthToken::authenticated_at(&jwt(data), ctx, 100).unwrap();
    assert_eq!(t.protocol(), Some(Protocol::Sep10));
    assert_eq!(t.account().unwrap(), user().public_key().to_string());
    assert_eq!(t.web_auth_domain(), Some(AUTH));
    assert_eq!(t.home_domain(), Some(HOME));
    assert_eq!(t.client_domain(), Some(DOMAIN));
}

#[test]
fn contract_subject() {
    let ctx = TokenContext {
        protocol: Protocol::Sep45,
        account: wallet().to_string(),
        ..context()
    };
    let mut data = claims(&ctx.account);
    data["iss"] = json!("urn:colibri:test");
    data["exp"] = json!(stellar_colibri::transaction::unix_seconds() + 300);
    let t = WebAuthToken::authenticated(&jwt(data), ctx).unwrap();
    assert_eq!(t.protocol(), Some(Protocol::Sep45));
    assert_eq!(t.client_domain(), None)
}

#[test]
fn missing_part() {
    assert!(
        WebAuthToken::decode("one.two")
            .unwrap_err()
            .is(WEBAUTH_INVALID_TOKEN)
    )
}

#[test]
fn empty_part() {
    assert!(
        WebAuthToken::decode("one..three")
            .unwrap_err()
            .is(WEBAUTH_INVALID_TOKEN)
    )
}

#[test]
fn invalid_encoding() {
    assert!(
        WebAuthToken::decode("one.%%%25.three")
            .unwrap_err()
            .is(WEBAUTH_INVALID_TOKEN)
    )
}

#[test]
fn invalid_json() {
    assert!(
        WebAuthToken::authenticated_at("a.YQ.b", context(), 100)
            .unwrap_err()
            .is(WEBAUTH_INVALID_TOKEN)
    )
}

#[test]
fn array_payload() {
    let e = WebAuthToken::decode("e30=.W10=.x").unwrap_err();
    assert!(e.is(WEBAUTH_INVALID_TOKEN_PAYLOAD_TYPE));
    assert_eq!(
        e.details.as_deref(),
        Some("The token payload must be a JSON object.")
    )
}

#[test]
fn missing_issuer() {
    let mut v = valid();
    v.as_object_mut().unwrap().remove("iss");
    let e = WebAuthToken::authenticated_at(&jwt(v), context(), 100).unwrap_err();
    assert!(e.is(WEBAUTH_INVALID_TOKEN));
    assert_eq!(e.data().unwrap()["claim"], "iss")
}

#[test]
fn invalid_issuer_uri() {
    let mut v = valid();
    v["iss"] = json!("::not-uri");
    let e = WebAuthToken::authenticated_at(&jwt(v), context(), 100).unwrap_err();
    assert!(e.is(WEBAUTH_INVALID_TOKEN));
    assert_eq!(e.data().unwrap()["claim"], "iss")
}

#[test]
fn missing_subject() {
    let mut v = valid();
    v["sub"] = Value::Null;
    assert!(
        WebAuthToken::authenticated_at(&jwt(v), context(), 100)
            .unwrap_err()
            .is(WEBAUTH_INVALID_TOKEN)
    )
}

#[test]
fn bad_iat() {
    let mut v = valid();
    v["iat"] = json!("90");
    assert!(
        WebAuthToken::authenticated_at(&jwt(v), context(), 100)
            .unwrap_err()
            .is(WEBAUTH_INVALID_TOKEN)
    )
}

#[test]
fn bad_exp() {
    let mut v = valid();
    v["exp"] = Value::Null;
    assert!(
        WebAuthToken::authenticated_at(&jwt(v), context(), 100)
            .unwrap_err()
            .is(WEBAUTH_INVALID_TOKEN)
    )
}

#[test]
fn expired_boundary() {
    assert!(
        WebAuthToken::authenticated_at(&jwt(valid()), context(), 110)
            .unwrap_err()
            .is(WEBAUTH_TOKEN_EXPIRED)
    )
}

#[test]
fn different_subject() {
    assert!(
        WebAuthToken::authenticated_at(&jwt(claims("GOTHER")), context(), 100)
            .unwrap_err()
            .is(WEBAUTH_TOKEN_CONTEXT_MISMATCH)
    )
}

#[test]
fn unexpected_domain() {
    let mut v = valid();
    v["client_domain"] = json!("unexpected.test");
    assert!(
        WebAuthToken::authenticated_at(&jwt(v), context(), 100)
            .unwrap_err()
            .is(WEBAUTH_TOKEN_CONTEXT_MISMATCH)
    )
}

#[test]
fn required_domain() {
    let ctx = TokenContext {
        client_domain: Some(DOMAIN.into()),
        ..context()
    };
    assert!(
        WebAuthToken::authenticated_at(&jwt(valid()), ctx, 100)
            .unwrap_err()
            .is(WEBAUTH_TOKEN_CONTEXT_MISMATCH)
    )
}

#[test]
fn explicit_null_client_domain_rejected() {
    let mut v = valid();
    v["client_domain"] = Value::Null;
    assert!(
        WebAuthToken::authenticated_at(&jwt(v), context(), 100)
            .unwrap_err()
            .is(WEBAUTH_TOKEN_CONTEXT_MISMATCH)
    )
}
