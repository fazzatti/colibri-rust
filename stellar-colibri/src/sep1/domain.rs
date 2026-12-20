use super::*;
use url::Host;

fn valid_port(s: &str) -> bool {
    (1..=5).contains(&s.len())
        && s.bytes().all(|ch| ch.is_ascii_digit())
        && s.parse::<u16>().is_ok()
}
fn hostname(text: &str) -> Option<&str> {
    if text.is_empty() || text.contains(|c: char| c.is_whitespace() || "\\/@?#%".contains(c)) {
        return None;
    }
    if text.starts_with('[') {
        let (addr, rest) = text.split_once(']')?;
        if rest.is_empty() || rest.strip_prefix(':').is_some_and(valid_port) {
            return Some(addr);
        }
        return None;
    }
    match text.split_once(':') {
        None => Some(text),
        Some((name, port)) => valid_port(port).then_some(name),
    }
}
fn label(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 63
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}
fn dns(name: &str) -> bool {
    let s = name.strip_suffix('.').unwrap_or(name);
    s.len() <= 253 && (s == "localhost" || s.contains('.')) && s.split('.').all(label)
}
fn valid_host(text: &str, url: &Url) -> bool {
    url.host().is_some_and(|host| match host {
        Host::Domain(s) => dns(s),
        Host::Ipv4(v) => v.to_string() == text,
        Host::Ipv6(_) => true,
    })
}
/// Return the requested domain (without trailing slashes) and the normalized
/// URL. Schemes, paths, credentials and non-canonical numeric hosts are rejected.
pub fn stellar_toml_url(domain: &str, allow_http: bool) -> Result<(&str, Url)> {
    let invalid = || {
        SEP1_002
            .error(format!("Invalid domain '{domain}'"))
            .with_data(json!({"domain":domain}))
    };
    let host = domain.trim_end_matches('/');
    let name = hostname(host).ok_or_else(invalid)?;
    let scheme = if allow_http { "http" } else { "https" };
    let url = Url::parse(&format!("{scheme}://{host}/.well-known/stellar.toml"))
        .map_err(|_| invalid())?;
    if !valid_host(name, &url) {
        return Err(invalid());
    }
    Ok((host, url))
}
