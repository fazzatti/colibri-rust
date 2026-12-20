use super::*;
use std::io;
/// Look up candidate destinations before applying retrieval policy.
#[async_trait]
pub trait SourceAddressResolver: Send + Sync {
    /// List the IP addresses associated with the supplied host.
    async fn resolve(&self, hostname: &str) -> Result<Vec<IpAddr>>;
}
/// Preserve lookup order and every failure when neither address family works.
pub fn collect_source_dns_addresses(
    hostname: &str,
    results: impl IntoIterator<Item = io::Result<Vec<IpAddr>>>,
) -> Result<Vec<IpAddr>> {
    let mut addresses = Vec::new();
    let mut causes = Vec::new();
    for result in results {
        match result {
            Ok(values) => {
                for ip in values {
                    if !addresses.contains(&ip) {
                        addresses.push(ip);
                    }
                }
            }
            Err(error) => causes.push(error.to_string()),
        }
    }
    if !addresses.is_empty() {
        return Ok(addresses);
    }
    let code = if causes.is_empty() {
        BLDV_138
    } else {
        BLDV_057
    };
    Err(code.data(json!({"hostname":hostname,"causes":causes})))
}
/// Resolves hostnames through the operating system.
#[derive(Default, Clone, Copy)]
pub struct SystemSourceAddressResolver;
fn host_name(hostname: &str) -> &str {
    hostname
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(hostname)
}
#[async_trait]
impl SourceAddressResolver for SystemSourceAddressResolver {
    async fn resolve(&self, hostname: &str) -> Result<Vec<IpAddr>> {
        let host = host_name(hostname);
        if let Ok(ip) = host.parse() {
            return Ok(vec![ip]);
        }
        let result = tokio::net::lookup_host((host, 0))
            .await
            .map(|rows| rows.map(|a| a.ip()).collect());
        collect_source_dns_addresses(host, [result])
    }
}
