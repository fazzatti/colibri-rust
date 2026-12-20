use url::{Url, form_urlencoded};

/// Identify recognized credential-bearing parameter names before retaining a locator.
pub fn is_credential_bearing_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let compact = [
        "sig",
        "jwt",
        "apikey",
        "accesstoken",
        "authtoken",
        "bearertoken",
        "cookie2",
    ];
    let words = [
        "token",
        "key",
        "auth",
        "authorization",
        "signature",
        "secret",
        "credential",
        "cookie",
        "password",
        "passphrase",
        "session",
        "csrf",
    ];
    compact.contains(&name.as_str()) || name.split(['_', '-']).any(|s| words.contains(&s))
}
fn redacted_pairs(raw: &str) -> Option<String> {
    let mut replaced = false;
    let mut out = form_urlencoded::Serializer::new(String::new());
    for (key, value) in form_urlencoded::parse(raw.as_bytes()) {
        if is_credential_bearing_name(&key) {
            out.append_pair(&key, "<redacted>");
            replaced = true;
        } else {
            out.append_pair(&key, &value);
        }
    }
    replaced.then(|| out.finish())
}
/// Remove userinfo and redact credential-bearing query and fragment names.
/// Leave the original URL entirely out of errors for malformed inputs.
pub fn redact_url_credentials(value: &str) -> Option<String> {
    let mut url = Url::parse(value).ok()?;
    let _ = url.set_username("");
    let _ = url.set_password(None);
    if let Some(query) = url.query().and_then(redacted_pairs) {
        url.set_query(Some(&query));
    }
    if let Some(hash) = url.fragment().and_then(redacted_pairs) {
        url.set_fragment(Some(&hash));
    }
    Some(url.into())
}
pub(crate) fn locator(value: &str) -> String {
    redact_url_credentials(value).unwrap_or_else(|| "<invalid-url>".into())
}
