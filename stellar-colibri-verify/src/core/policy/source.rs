use super::*;
use std::net::{IpAddr, Ipv4Addr};
use url::Url;
/// Default source policy identifier used in retrieval evidence.
pub const DEFAULT_SOURCE_RETRIEVAL_POLICY_ID: &str = "colibri.https-public-source";

/// Per-request destination facts evaluated before downloading any bytes.
#[derive(Clone, Debug)]
pub struct SourceRetrievalFacts {
    /// Parsed destination, including any redirect target.
    pub url: String,
    /// Whether this request follows a redirect.
    pub redirect: usize,
    /// Address set obtained for this hostname.
    pub resolved_addresses: Vec<String>,
}
/// Decide which initial and redirected source destinations may be contacted.
#[async_trait]
pub trait SourceRetrievalPolicy: Send + Sync {
    /// Inspect the URL and resolved addresses and return a versioned decision.
    async fn evaluate(&self, facts: &SourceRetrievalFacts) -> Result<PolicyDecision>;
}

/// Configurable protocol, address and host restrictions for retrieving sources.
#[derive(Default, Clone, Debug)]
pub struct DefaultSourceRetrievalPolicy {
    /// Permit plaintext HTTP, disabled by default.
    pub allow_http: bool,
    /// Permit private and other restricted network destinations, disabled by default.
    pub allow_private_network: bool,
    /// Optional host allowlist. An empty list leaves the other checks in effect.
    pub allowed_hosts: Vec<String>,
}
/// Configuration type for the default source policy.
pub type DefaultSourceRetrievalPolicyOptions = DefaultSourceRetrievalPolicy;
fn public_ipv4(ip: Ipv4Addr) -> bool {
    let [first, second, ..] = ip.octets();
    !matches!(
        (first, second),
        (0 | 10 | 127 | 224..=255, _)
            | (100, 64..=127)
            | (169, 254)
            | (172, 16..=31)
            | (192, 0 | 168)
            | (198, 18 | 19)
    )
}
fn public_address(text: &str) -> bool {
    match text.parse::<IpAddr>().map(|ip| ip.to_canonical()) {
        Ok(IpAddr::V4(ip)) => public_ipv4(ip),
        Ok(IpAddr::V6(ip)) => {
            !ip.is_loopback()
                && !ip.is_unspecified()
                && !ip.is_unique_local()
                && !ip.is_unicast_link_local()
                && !ip.is_multicast()
                && ip.segments()[..2] != [0x2001, 0xdb8]
        }
        Err(_) => false,
    }
}
impl DefaultSourceRetrievalPolicy {
    fn destination(&self, url: &Url, facts: &SourceRetrievalFacts) -> bool {
        self.allow_private_network
            || self
                .allowed_hosts
                .iter()
                .any(|s| url.host_str().is_some_and(|h| h.eq_ignore_ascii_case(s)))
            || facts.resolved_addresses.iter().all(|s| public_address(s))
    }
}
#[async_trait]
impl SourceRetrievalPolicy for DefaultSourceRetrievalPolicy {
    async fn evaluate(&self, facts: &SourceRetrievalFacts) -> Result<PolicyDecision> {
        let parsed = Url::parse(&facts.url).ok();
        let url = parsed.as_ref();
        let scheme =
            url.is_some_and(|v| v.scheme() == "https" || (v.scheme() == "http" && self.allow_http));
        let credentials = url.is_some_and(|v| v.username().is_empty() && v.password().is_none());
        let checks = vec![
            PolicyCheck::new("absolute-url", url.is_some()),
            PolicyCheck::new("https-or-explicit-http", scheme),
            PolicyCheck::new("no-embedded-credentials", credentials),
            PolicyCheck::new(
                "resolved-addresses",
                url.is_some() && !facts.resolved_addresses.is_empty(),
            ),
            PolicyCheck::new(
                "public-or-explicit-destination",
                url.is_some_and(|v| self.destination(v, facts)),
            ),
        ];
        let mut out = PolicyDecision::new(
            DEFAULT_SOURCE_RETRIEVAL_POLICY_ID,
            checks,
            "The retrieval policy disallows this URL, its credentials, scheme or resolved address.",
        );
        if facts.redirect > 0 {
            out.warnings.push(format!(
                "Source retrieval followed redirect {}.",
                facts.redirect
            ));
        }
        Ok(out)
    }
}
