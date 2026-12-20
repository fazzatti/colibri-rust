//! Fund a test account and optionally wait until RPC can read it.
use crate::{
    Client, LedgerEntries, NetworkConfig, Result, RpcClient,
    error::codes::*,
    http::{HttpClient, Request, Url},
    xdr::AccountId,
};
use serde_json::json;
use std::time::Duration;
use tokio::time::{sleep, timeout};

/// Limit how long to wait for RPC to observe an account after funding.
#[derive(Clone, Copy, Debug)]
pub struct Propagation {
    /// Maximum time to wait for account visibility.
    pub timeout: Duration,
    /// Delay between ledger lookups.
    pub poll_interval: Duration,
}
impl Default for Propagation {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(15),
            poll_interval: Duration::from_secs(1),
        }
    }
}
/// Fund test accounts and optionally wait for their ledger entries.
#[derive(Clone)]
pub struct Friendbot {
    endpoint: Url,
    http: HttpClient,
    ledger: Option<LedgerEntries>,
    /// Polling limits used when an RPC client is configured.
    pub propagation: Propagation,
}
impl Friendbot {
    /// Configure funding and optional RPC confirmation from the network endpoints.
    pub fn from_network(network: &NetworkConfig) -> Result<Self> {
        let url = endpoint(network)?;
        let rpc = network
            .rpc_url()
            .map(|_| network.require_rpc_url())
            .transpose()?;
        HttpClient::new().map(|http| {
            let mut bot = Self::new(url, http.clone());
            if let Some(endpoint) = rpc {
                bot = bot.with_rpc(RpcClient::with_transport(crate::rpc::HttpRpc::new(
                    endpoint, http,
                )));
            }
            bot
        })
    }
    /// Use a specific Friendbot service and HTTP transport without RPC confirmation.
    pub fn new(endpoint: Url, http: HttpClient) -> Self {
        Self {
            endpoint,
            http,
            ledger: None,
            propagation: Propagation::default(),
        }
    }
    /// Wait for the account’s ledger entry after a successful Friendbot response.
    #[must_use]
    pub fn with_rpc(mut self, rpc: RpcClient) -> Self {
        self.ledger = Some(LedgerEntries::from_rpc(rpc));
        self
    }
    /// Parse a G address before requesting test funds.
    pub async fn initialize(&self, key: &str) -> Result<()> {
        let id = key.parse().map_err(|e| TOOL_FRDBOT_001.caused_by(e))?;
        self.fund(&id).await
    }
    /// Request test funds. An account already funded to the starting balance counts as
    /// success.
    pub async fn fund(&self, id: &AccountId) -> Result<()> {
        let mut url = self.endpoint.clone();
        url.query_pairs_mut().append_pair("addr", &id.to_string());
        let response = self
            .http
            .send(Request::get(url))
            .await
            .map_err(|e| TOOL_FRDBOT_000.caused_by(e))?;
        let funded = response.status == 400
            && String::from_utf8_lossy(&response.body)
                .contains("account already funded to starting balance");
        if response.status != 200 && !funded {
            return Err(TOOL_FRDBOT_000.data(json!({"status":response.status})));
        }
        if let Some(ledger) = &self.ledger {
            return self.wait(ledger, id).await;
        }
        Ok(())
    }
    async fn wait(&self, ledger: &LedgerEntries, id: &AccountId) -> Result<()> {
        let mut last = None;
        let delay = self.propagation.poll_interval.max(Duration::from_millis(1));
        let poll = async {
            loop {
                match ledger.account(id).await {
                    Ok(_) => return,
                    Err(e) => last = Some(e),
                }
                sleep(delay).await;
            }
        };
        if timeout(self.propagation.timeout, poll).await.is_ok() {
            return Ok(());
        }
        let error = TOOL_FRDBOT_002.data(
            json!({"account":id.to_string(),"timeoutInMs":self.propagation.timeout.as_millis()}),
        );
        Err(match last {
            Some(cause) => error.with_cause(cause),
            None => error,
        })
    }
}
fn endpoint(network: &NetworkConfig) -> Result<Url> {
    network
        .friendbot_url()
        .ok_or_else(|| TOOL_FRDBOT_000.error("No Friendbot URL configured"))
        .and_then(|url| network.validate_endpoint(url))
}
impl Client {
    /// Reuse the client’s HTTP and RPC transports for Friendbot.
    pub fn friendbot(&self) -> Result<Friendbot> {
        endpoint(self.network())
            .map(|url| Friendbot::new(url, self.http().clone()).with_rpc(self.rpc().clone()))
    }
    /// Fund an account and wait until this client can read it through RPC.
    pub async fn fund(&self, id: &AccountId) -> Result<()> {
        self.friendbot()?.fund(id).await
    }
}
/// Fund using an explicit network. Without an RPC URL, return immediately
/// after Friendbot acknowledges the request.
pub async fn initialize_with_friendbot(network: &NetworkConfig, key: &str) -> Result<()> {
    Friendbot::from_network(network)?.initialize(key).await
}
