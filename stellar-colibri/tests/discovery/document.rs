use super::*;

#[test]
fn parse_valid() {
    let doc: StellarToml = FULL.parse().unwrap();
    assert_eq!(doc.version.as_deref(), Some("2.0.0"));
    assert_eq!(doc.network_passphrase.as_deref(), Some(TESTNET));
    assert_eq!(
        doc.federation_server.as_deref(),
        Some("https://api.example.com/federation")
    );
    assert_eq!(doc.signing_key.as_deref(), Some(KEY));
    assert_eq!(
        doc.horizon_url.as_deref(),
        Some("https://horizon.example.com")
    )
}

#[test]
fn parse_minimal() {
    let doc = minimal();
    assert_eq!(doc.version.as_deref(), Some("2.0.0"));
    assert_eq!(doc.domain(), None);
    assert_eq!(doc.signing_key, None)
}

#[test]
fn invalid_toml() {
    let e = StellarToml::from_string("VERSION = [").unwrap_err();
    assert!(e.is(SEP1_003));
    assert!(std::error::Error::source(&e).is_some())
}

#[test]
fn parse_domain() {
    let e = StellarToml::parse_with("VERSION = [", Some(DOMAIN), Default::default()).unwrap_err();
    assert_eq!(e.data().unwrap()["domain"], DOMAIN)
}

#[test]
fn wrong_type() {
    let e = StellarToml::from_string("ACCOUNTS = 7").unwrap_err();
    assert!(e.is(SEP1_003))
}

#[test]
fn bad_signing_key() {
    let e = StellarToml::from_string("SIGNING_KEY='bad'").unwrap_err();
    assert!(e.is(SEP1_005));
    assert_eq!(e.data().unwrap()["field"], "SIGNING_KEY")
}

#[test]
fn skip_validation() {
    let doc = StellarToml::parse_with("SIGNING_KEY='bad'", None, unvalidated()).unwrap();
    assert_eq!(doc.signing_key.as_deref(), Some("bad"))
}

#[test]
fn https_required() {
    assert!(
        StellarToml::from_string("WEB_AUTH_ENDPOINT='http://example.com'")
            .unwrap_err()
            .is(SEP1_006)
    )
}

#[test]
fn http_allowed() {
    let doc =
        StellarToml::parse_with("WEB_AUTH_ENDPOINT='http://example.com'", None, plain()).unwrap();
    assert_eq!(doc.web_auth_endpoint.as_deref(), Some("http://example.com"))
}

#[test]
fn malformed_federation() {
    assert!(
        StellarToml::from_string("FEDERATION_SERVER='bad'")
            .unwrap_err()
            .is(SEP1_006)
    )
}

#[test]
fn insecure_org_url() {
    let e = StellarToml::from_string("[DOCUMENTATION]\nORG_URL='http://example.com'").unwrap_err();
    assert!(e.is(SEP1_006));
    assert_eq!(e.data().unwrap()["field"], "DOCUMENTATION.ORG_URL")
}

#[test]
fn plain_org_url() {
    let doc = StellarToml::parse_with(
        "[DOCUMENTATION]\nORG_URL='http://example.com'",
        None,
        plain(),
    )
    .unwrap();
    assert_eq!(
        doc.documentation.as_ref().unwrap().org_url.as_deref(),
        Some("http://example.com")
    )
}

#[test]
fn malformed_when_plain_allowed() {
    assert!(
        StellarToml::parse_with("KYC_SERVER='bad'", None, plain())
            .unwrap_err()
            .is(SEP1_006)
    )
}

#[test]
fn malformed_org_url() {
    assert!(
        StellarToml::from_string("[DOCUMENTATION]\nORG_URL='??'")
            .unwrap_err()
            .is(SEP1_006)
    )
}

#[test]
fn http_exception_does_not_allow_non_web_urls() {
    assert!(
        StellarToml::parse_with("TRANSFER_SERVER='file:///tmp/example'", None, plain())
            .unwrap_err()
            .is(SEP1_006)
    )
}

#[test]
fn invalid_account() {
    let e = StellarToml::from_string("ACCOUNTS=['bad']").unwrap_err();
    assert!(e.is(SEP1_008));
    assert_eq!(e.data().unwrap()["field"], "ACCOUNTS");
    assert_eq!(e.data().unwrap()["index"], 0)
}

#[test]
fn third_account_invalid() {
    let e =
        StellarToml::from_string(&format!("ACCOUNTS=['{KEY}','{KEY2}','invalid']")).unwrap_err();
    assert_eq!(e.data().unwrap()["index"], 2)
}

#[test]
fn invalid_issuer() {
    let e = StellarToml::from_string("[[CURRENCIES]]\nissuer='bad'").unwrap_err();
    assert!(e.is(SEP1_008));
    assert_eq!(e.data().unwrap()["field"], "CURRENCIES[0].issuer")
}

#[test]
fn invalid_contract() {
    let e = StellarToml::from_string("[[CURRENCIES]]\ncontract='bad'").unwrap_err();
    assert!(e.is(SEP1_008));
    assert_eq!(e.data().unwrap()["field"], "CURRENCIES[0].contract")
}

#[test]
fn valid_contract() {
    let doc = StellarToml::from_string(&format!("[[CURRENCIES]]\ncontract='{ID}'")).unwrap();
    assert_eq!(doc.currencies[0].contract.as_deref(), Some(ID))
}

#[test]
fn invalid_validator_key() {
    let e = StellarToml::from_string("[[VALIDATORS]]\nPUBLIC_KEY='invalid'").unwrap_err();
    assert!(e.is(SEP1_005));
    assert_eq!(e.data().unwrap()["field"], "VALIDATORS[0].PUBLIC_KEY")
}

#[test]
fn invalid_uri_request_key() {
    let e = StellarToml::from_string("URI_REQUEST_SIGNING_KEY='bad'").unwrap_err();
    assert!(e.is(SEP1_005));
    assert_eq!(e.data().unwrap()["field"], "URI_REQUEST_SIGNING_KEY")
}

#[test]
fn omitted_validator_key() {
    let doc = StellarToml::from_string("[[VALIDATORS]]\nALIAS='alias'").unwrap();
    assert!(doc.validators[0].public_key.is_none())
}

#[test]
fn documentation() {
    let doc = full();
    let org = doc.documentation.as_ref().unwrap();
    assert_eq!(org.org_name.as_deref(), Some("Test Organization"));
    assert_eq!(org.org_twitter.as_deref(), Some("testorg"))
}

#[test]
fn principals() {
    let doc = full();
    assert_eq!(doc.principals[0].email.as_deref(), Some("jane@example.com"))
}

#[test]
fn currencies() {
    let doc = full();
    assert_eq!(doc.currencies.len(), 2);
    assert_eq!(
        doc.currencies[0].anchor_asset_type,
        Some(AnchorAssetType::Fiat)
    );
    assert_eq!(doc.currencies[1].display_decimals, Some(7))
}

#[test]
fn validators() {
    let doc = full();
    assert_eq!(
        doc.validators[0].host.as_deref(),
        Some("core.example.com:11625")
    );
    assert_eq!(doc.validators[0].public_key.as_deref(), Some(KEY))
}

#[test]
fn accounts() {
    assert_eq!(full().accounts, [KEY, KEY2])
}

#[test]
fn absent_sections_are_empty() {
    let doc = minimal();
    assert!(doc.accounts.is_empty());
    assert!(doc.principals.is_empty());
    assert!(doc.currencies.is_empty());
    assert!(doc.validators.is_empty());
    assert!(doc.documentation.is_none())
}

#[test]
fn raw_data_retains_extensions() {
    let doc = full();
    assert_eq!(doc.raw()["FUTURE_FIELD"].as_integer(), Some(42));
    assert_eq!(doc.raw()["VERSION"].as_str(), Some("2.0.0"))
}

#[test]
fn sep10_advertised() {
    assert!(full().has_web_auth())
}

#[test]
fn missing_endpoint() {
    assert!(!minimal().has_web_auth())
}

#[test]
fn missing_key() {
    assert!(
        !StellarToml::from_string("WEB_AUTH_ENDPOINT='https://example.org'")
            .unwrap()
            .has_web_auth()
    )
}

#[test]
fn contract_auth() {
    assert!(full().has_web_auth_for_contracts());
    assert!(!minimal().has_web_auth_for_contracts())
}

#[test]
fn federation() {
    assert!(full().has_federation());
    assert!(!minimal().has_federation())
}

#[test]
fn transfer() {
    assert!(full().has_transfer_server());
    assert!(!minimal().has_transfer_server())
}

#[test]
fn transfer_sep24() {
    assert!(full().has_transfer_server_sep24());
    assert!(!minimal().has_transfer_server_sep24())
}

#[test]
fn sep10_fields() {
    let c = full().sep10_config().unwrap();
    assert_eq!(c.web_auth_endpoint, "https://auth.example.com");
    assert_eq!(c.network_passphrase.as_deref(), Some(TESTNET));
    assert_eq!(c.signing_key, KEY.parse::<AccountId>().unwrap())
}

#[test]
fn no_sep10() {
    assert_eq!(minimal().sep10_config(), None)
}

#[test]
fn no_sep10_signer() {
    let doc = StellarToml::from_string("WEB_AUTH_ENDPOINT='https://example.org'").unwrap();
    assert!(doc.sep10_config().is_none())
}

#[test]
fn sep45_fields() {
    let c = full().sep45_config().unwrap();
    assert_eq!(c.web_auth_endpoint, "https://auth.example.com/sep45");
    assert_eq!(c.contract_id, ID.parse::<ContractId>().unwrap());
    assert_eq!(c.network_passphrase.as_deref(), Some(TESTNET));
    assert_eq!(c.signing_key, KEY.parse::<AccountId>().unwrap())
}

#[test]
fn no_sep45() {
    assert_eq!(minimal().sep45_config(), None)
}

#[test]
fn find_by_code() {
    let doc = full();
    let c = doc.find_currency("USD", None).unwrap();
    assert_eq!(c.issuer.as_deref(), Some(KEY));
    assert_eq!(c.display_decimals, Some(2))
}

#[test]
fn find_by_code_and_issuer() {
    let doc = full();
    assert_eq!(
        doc.find_currency("BTC", Some(KEY2)),
        Some(&doc.currencies[1])
    )
}

#[test]
fn absent_code() {
    assert!(full().find_currency("ACME", None).is_none())
}

#[test]
fn absent_issuer() {
    assert!(full().find_currency("USD", Some(KEY2)).is_none())
}

#[test]
fn live() {
    assert_eq!(full().currencies_by_status(CurrencyStatus::Live).count(), 2)
}

#[test]
fn dead() {
    assert_eq!(full().currencies_by_status(CurrencyStatus::Dead).count(), 0)
}

#[test]
fn web_auth_for_contracts_endpoint() {
    assert_eq!(
        full().web_auth_for_contracts_endpoint.as_deref(),
        Some("https://auth.example.com/sep45")
    )
}

#[test]
fn auth_contract_id() {
    assert_eq!(full().web_auth_contract_id.as_deref(), Some(ID))
}

#[test]
fn uri_request_key() {
    assert_eq!(full().uri_request_signing_key.as_deref(), Some(KEY2))
}

#[test]
fn direct_payment() {
    assert_eq!(
        full().direct_payment_server.as_deref(),
        Some("https://api.example.com/pay")
    )
}

#[test]
fn quote() {
    assert_eq!(
        full().anchor_quote_server.as_deref(),
        Some("https://api.example.com/quote")
    )
}

#[test]
fn sep6_server() {
    assert_eq!(
        full().transfer_server.as_deref(),
        Some("https://api.example.com/sep6")
    )
}

#[test]
fn sep24_server() {
    assert_eq!(
        full().transfer_server_sep24.as_deref(),
        Some("https://api.example.com/sep24")
    )
}

#[test]
fn kyc() {
    assert_eq!(
        full().kyc_server.as_deref(),
        Some("https://api.example.com/kyc")
    )
}

#[test]
fn literal_template() {
    let t=StellarToml::from_string("[[CURRENCIES]]\ncode_template='CORN????????'\n[[CURRENCIES]]\ncode_template='CORN????????'").unwrap();
    assert_eq!(t.find_currencies_by_template("CORN????????").count(), 2)
}

#[test]
fn absent_template() {
    assert_eq!(
        full().find_currencies_by_template("CORN????????").count(),
        0
    )
}

#[test]
fn no_contract_id() {
    let doc = StellarToml::from_string(&format!(
        "SIGNING_KEY='{KEY}'\nWEB_AUTH_FOR_CONTRACTS_ENDPOINT='https://example.org'"
    ))
    .unwrap();
    assert!(!doc.has_web_auth_for_contracts());
    assert!(doc.sep45_config().is_none())
}

#[test]
fn no_signer() {
    let doc = StellarToml::from_string(&format!(
        "WEB_AUTH_CONTRACT_ID='{ID}'\nWEB_AUTH_FOR_CONTRACTS_ENDPOINT='https://example.org'"
    ))
    .unwrap();
    assert!(!doc.has_web_auth_for_contracts());
    assert!(doc.sep45_config().is_none())
}

#[test]
fn parser_fallback() {
    assert_eq!(
        parse_error(Some(DOMAIN), "")
            .diagnostic
            .as_ref()
            .unwrap()
            .root_cause,
        "Invalid TOML syntax"
    )
}

#[test]
fn parser_with_reason() {
    assert_eq!(
        parse_error(Some(DOMAIN), "Unexpected token")
            .diagnostic
            .as_ref()
            .unwrap()
            .root_cause,
        "Unexpected token"
    )
}

#[test]
fn plain_details() {
    let e = StellarToml::parse_with("WEB_AUTH_ENDPOINT='bad'", None, plain()).unwrap_err();
    let details = e.details.as_ref().unwrap();
    assert!(details.contains("is not a valid URL"));
    assert!(!details.contains("HTTPS"))
}

#[test]
fn secure_details() {
    let e = StellarToml::from_string("WEB_AUTH_ENDPOINT='http://example.com'").unwrap_err();
    assert!(e.details.as_ref().unwrap().contains("HTTPS"))
}

#[test]
fn foreign_parse_failure() {
    let e = parse_error(None, "string error")
        .with_cause(ColibriError::from_value(json!("string error")));
    assert_eq!(e.diagnostic.as_ref().unwrap().root_cause, "string error");
    assert!(std::error::Error::source(&e).is_some())
}

#[test]
fn explicitly_blank_endpoint_and_key() {
    let d = StellarToml::from_string("WEB_AUTH_ENDPOINT=''\nSIGNING_KEY=''").unwrap();
    assert!(!d.has_web_auth())
}

#[test]
fn future_currency_kinds_remain_inspectable() {
    let doc =
        StellarToml::from_string("[[CURRENCIES]]\nstatus='future'\nanchor_asset_type='metal'")
            .unwrap();
    assert_eq!(doc.currencies[0].status, Some(CurrencyStatus::Unknown));
    assert_eq!(
        doc.currencies[0].anchor_asset_type,
        Some(AnchorAssetType::Unknown)
    );
    assert_eq!(
        doc.raw()["CURRENCIES"][0]["status"].as_str(),
        Some("future")
    )
}

#[test]
fn unchecked_invalid_discovery_keys() {
    let doc=StellarToml::parse_with("SIGNING_KEY='bad'\nWEB_AUTH_ENDPOINT='https://a.example'\nWEB_AUTH_FOR_CONTRACTS_ENDPOINT='https://b.example'",Some(DOMAIN),unvalidated()).unwrap();
    assert!(doc.web_auth_config().is_none());
    assert!(doc.sep10_config().is_none());
    assert!(doc.sep45_config().is_none())
}

#[test]
fn invalid_discovery_contract() {
    let d = StellarToml::parse_with(
        &sep45().replace(ID, "invalid"),
        Some(DOMAIN),
        Default::default(),
    )
    .unwrap();
    assert!(d.sep45_config().is_none());
    assert!(d.web_auth_config().is_none())
}
