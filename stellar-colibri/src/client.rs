//! Share a network identity and reusable RPC and HTTP transports between workflows.
use crate::{
    NetworkConfig, Result,
    http::HttpClient,
    rpc::{HttpRpc, RpcClient},
};

/// Cloneable network context shared by ledger readers, signers and pipelines.
#[derive(Clone)]
pub struct Client {
    network: NetworkConfig,
    rpc: RpcClient,
    http: HttpClient,
    pub(crate) observers: Vec<std::sync::Arc<dyn crate::pipelines::PipelineObserver>>,
}
impl Client {
    /// Validate the RPC URL and create one HTTP pool shared by RPC and service requests.
    pub fn new(network: impl Into<NetworkConfig>) -> Result<Self> {
        let network = network.into();
        let url = network.require_rpc_url()?;
        HttpClient::new().map(|http| {
            let rpc = RpcClient::with_transport(HttpRpc::new(url, http.clone()));
            Self::with_clients(network, rpc, http)
        })
    }
    /// Inject preconfigured transports. The caller is responsible for matching them to
    /// the network.
    pub fn with_clients(network: NetworkConfig, rpc: RpcClient, http: HttpClient) -> Self {
        Self {
            network,
            rpc,
            http,
            observers: Vec::new(),
        }
    }
    /// Borrow the network identity and endpoints selected at construction.
    pub fn network(&self) -> &NetworkConfig {
        &self.network
    }
    /// Reuse the RPC transport for typed calls or custom JSON-RPC methods.
    pub fn rpc(&self) -> &RpcClient {
        &self.rpc
    }
    /// Reuse the service transport for HTTP calls outside the RPC interface.
    pub fn http(&self) -> &HttpClient {
        &self.http
    }
    /// The exact network passphrase used when preparing signatures.
    pub fn passphrase(&self) -> &str {
        self.network.passphrase()
    }
}
