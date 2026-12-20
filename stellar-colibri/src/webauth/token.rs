use super::*;
use base64::{
    Engine, alphabet,
    engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig},
};
use time::OffsetDateTime;
use zeroize::Zeroizing;

/// Expected exchange identity used when checking a token from a trusted service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenContext {
    /// Protocol used to obtain the token.
    pub protocol: Protocol,
    /// Account address used in the challenge.
    pub account: String,
    /// Optional SEP-10 ID memo contributing to the expected subject.
    pub memo: Option<u64>,
    /// Home domain authenticated against.
    pub home_domain: String,
    /// Domain serving the challenge.
    pub web_auth_domain: String,
    /// Optional client domain that must match the corresponding claim.
    pub client_domain: Option<String>,
}
/// A bearer token with read-only claims. Neither decoding nor checking the
/// challenge context verifies the issuer's JWT signature. Servers must verify
/// tokens separately. Debug never formats the token or its claims.
#[derive(Clone)]
pub struct WebAuthToken {
    raw: Zeroizing<String>,
    claims: Value,
    context: Option<TokenContext>,
}
impl std::fmt::Debug for WebAuthToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("WebAuthToken([REDACTED])")
    }
}
fn decode(token: &str) -> Result<Value> {
    let invalid = || WEBAUTH_INVALID_TOKEN.failure();
    let mut parts = token.split('.');
    let (Some(header), Some(payload), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(invalid());
    };
    if [header, payload, signature].contains(&"") {
        return Err(invalid());
    }
    const DECODER: GeneralPurpose = GeneralPurpose::new(
        &alphabet::STANDARD,
        GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
    );
    let bytes = DECODER
        .decode(payload.replace('-', "+").replace('_', "/"))
        .map_err(|e| invalid().with_cause(e))?;
    let claims: Value = serde_json::from_slice(&bytes).map_err(|e| invalid().with_cause(e))?;
    if !claims.is_object() {
        return Err(WEBAUTH_INVALID_TOKEN_PAYLOAD_TYPE
            .failure()
            .with_details("The token payload must be a JSON object."));
    }
    Ok(claims)
}
fn date(raw: &Value) -> Option<OffsetDateTime> {
    let s = raw.as_f64()?;
    OffsetDateTime::from_unix_timestamp_nanos((s * 1e9).round() as i128).ok()
}
fn invalid(name: &str) -> ColibriError {
    WEBAUTH_INVALID_TOKEN.data(json!({"claim":name}))
}
fn verify(claims: &Value, binding: &TokenContext, now: u64) -> Result<()> {
    let required = |name: &str| {
        claims[name]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid(name))
    };
    Url::parse(required("iss")?).map_err(|e| invalid("iss").with_cause(e))?;
    let subject = required("sub")?;
    date(&claims["iat"]).ok_or_else(|| invalid("iat"))?;
    let expiration = date(&claims["exp"]).ok_or_else(|| invalid("exp"))?;
    if expiration.unix_timestamp_nanos() <= i128::from(now) * 1_000_000_000 {
        return Err(WEBAUTH_TOKEN_EXPIRED.data(json!({"expiresAt":claims["exp"],"now":now})));
    }
    let expected = match (binding.protocol, binding.memo) {
        (Protocol::Sep10, Some(id)) => format!("{}:{id}", binding.account),
        _ => binding.account.clone(),
    };
    if subject != expected {
        return Err(
            WEBAUTH_TOKEN_CONTEXT_MISMATCH.data(json!({"actual":subject,"expected":expected}))
        );
    }
    let domain = claims.get("client_domain");
    if domain != binding.client_domain.as_ref().map(|s| json!(s)).as_ref() {
        return Err(WEBAUTH_TOKEN_CONTEXT_MISMATCH
            .data(json!({"expected":binding.client_domain,"actual":domain})));
    }
    Ok(())
}
impl WebAuthToken {
    /// Decode a bearer token for inspection only. This does not verify the JWT signature
    /// or bind an exchange.
    pub fn decode(token: &str) -> Result<Self> {
        decode(token).map(|claims| Self {
            claims,
            raw: Zeroizing::new(token.into()),
            context: None,
        })
    }
    /// Validate token claims against a completed exchange from a trusted endpoint.
    pub fn authenticated(token: &str, binding: TokenContext) -> Result<Self> {
        Self::authenticated_at(token, binding, unix_seconds())
    }
    /// Check required claims and exchange context at a supplied Unix time. JWT signature
    /// verification remains separate.
    pub fn authenticated_at(token: &str, binding: TokenContext, now: u64) -> Result<Self> {
        let mut token = Self::decode(token)?;
        verify(&token.claims, &binding, now).map_err(|e| context(e, binding.protocol))?;
        token.context = Some(binding);
        Ok(token)
    }
    /// Borrow the raw bearer credential. Keep it out of logs and error messages.
    pub fn token(&self) -> &str {
        &self.raw
    }
    /// Inspect decoded claims without treating them as proof of issuer identity.
    pub fn claims(&self) -> &Value {
        &self.claims
    }
    /// Protocol bound during context validation, absent for decode-only tokens.
    pub fn protocol(&self) -> Option<Protocol> {
        self.context.as_ref().map(|c| c.protocol)
    }
    /// Bound account address, separate from the subject claim.
    pub fn account(&self) -> Option<&str> {
        self.context.as_ref().map(|c| c.account.as_str())
    }
    /// Home domain from the validated exchange.
    pub fn home_domain(&self) -> Option<&str> {
        self.context.as_ref().map(|c| c.home_domain.as_str())
    }
    /// WebAuth service domain from the validated exchange.
    pub fn web_auth_domain(&self) -> Option<&str> {
        self.context.as_ref().map(|c| c.web_auth_domain.as_str())
    }
    /// Read the token’s `sub` claim.
    pub fn subject(&self) -> Option<&str> {
        self.claims["sub"].as_str()
    }
    /// Read the token’s `iss` claim.
    pub fn issuer(&self) -> Option<&str> {
        self.claims["iss"].as_str()
    }
    /// Read the token’s `jti` identifier.
    pub fn jti(&self) -> Option<&str> {
        self.claims["jti"].as_str()
    }
    /// Read the token’s optional `client_domain` claim.
    pub fn client_domain(&self) -> Option<&str> {
        self.claims["client_domain"].as_str()
    }
    /// Parse the issuance time as a UTC instant.
    pub fn issued_at(&self) -> Option<OffsetDateTime> {
        date(&self.claims["iat"])
    }
    /// Parse the expiration time as a UTC instant.
    pub fn expires_at(&self) -> Option<OffsetDateTime> {
        date(&self.claims["exp"])
    }
}
