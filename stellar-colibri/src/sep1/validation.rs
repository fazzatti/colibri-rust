use super::*;
fn key(field: &str, value: &str, domain: Option<&str>) -> Result<()> {
    if value.is_empty() || value.parse::<AccountId>().is_ok() {
        return Ok(());
    }
    Err(SEP1_005
        .error(format!("Invalid signing key in field '{field}'"))
        .with_data(json!({"domain":domain,"field":field,"value":value})))
}
fn endpoint(field: &str, value: &str, domain: Option<&str>, allow_http: bool) -> Result<()> {
    if value.is_empty() {
        return Ok(());
    }
    if Url::parse(value)
        .is_ok_and(|url| url.scheme() == "https" || allow_http && url.scheme() == "http")
    {
        return Ok(());
    }
    let details = if allow_http {
        "The provided value is not a valid URL"
    } else {
        "The field requires a valid HTTPS URL"
    };
    Err(SEP1_006
        .error(format!("Invalid URL in field '{field}'"))
        .with_details(details)
        .with_data(json!({"domain":domain,"field":field,"value":value})))
}
fn invalid_account(
    domain: Option<&str>,
    field: &str,
    value: &str,
    index: Option<usize>,
) -> ColibriError {
    SEP1_008
        .error(format!("Invalid account in field '{field}'"))
        .with_data(json!({"domain":domain,"field":field,"value":value,"index":index}))
}
const URLS: &[&str] = &[
    "FEDERATION_SERVER",
    "AUTH_SERVER",
    "TRANSFER_SERVER",
    "TRANSFER_SERVER_SEP0024",
    "KYC_SERVER",
    "WEB_AUTH_ENDPOINT",
    "WEB_AUTH_FOR_CONTRACTS_ENDPOINT",
    "HORIZON_URL",
    "DIRECT_PAYMENT_SERVER",
    "ANCHOR_QUOTE_SERVER",
    "ORG_URL",
];

impl StellarToml {
    /// Validate service URLs and documented field constraints under an explicit HTTP
    /// policy.
    pub fn validate(&self, allow_http: bool) -> Result<()> {
        let domain = self.domain();
        for field in ["SIGNING_KEY", "URI_REQUEST_SIGNING_KEY"] {
            if let Some(value) = self.raw.get(field).and_then(toml::Value::as_str) {
                key(field, value, domain)?
            }
        }
        for &field in URLS {
            if let Some(value) = self.raw.get(field).and_then(toml::Value::as_str) {
                endpoint(field, value, domain, allow_http)?
            }
        }
        if let Some(url) = self
            .documentation
            .as_ref()
            .and_then(|d| d.org_url.as_deref())
        {
            endpoint("DOCUMENTATION.ORG_URL", url, domain, allow_http)?
        }
        self.validate_accounts()
    }
    fn validate_accounts(&self) -> Result<()> {
        for (i, account) in self.accounts.iter().enumerate() {
            if account.parse::<AccountId>().is_err() {
                return Err(invalid_account(self.domain(), "ACCOUNTS", account, Some(i)));
            }
        }
        for (i, validator) in self.validators.iter().enumerate() {
            if let Some(value) = &validator.public_key {
                key(&format!("VALIDATORS[{i}].PUBLIC_KEY"), value, self.domain())?
            }
        }
        for (i, c) in self.currencies.iter().enumerate() {
            if let Some(v) = nonempty(&c.issuer)
                && v.parse::<AccountId>().is_err()
            {
                return Err(invalid_account(
                    self.domain(),
                    &format!("CURRENCIES[{i}].issuer"),
                    v,
                    None,
                ));
            }
            if let Some(v) = nonempty(&c.contract)
                && v.parse::<ContractId>().is_err()
            {
                return Err(invalid_account(
                    self.domain(),
                    &format!("CURRENCIES[{i}].contract"),
                    v,
                    None,
                ));
            }
        }
        Ok(())
    }
}
