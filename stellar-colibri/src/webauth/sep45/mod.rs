//! SEP-45 contract-account authentication. Verification is local. An
//! authorized challenge must pass an enforcing simulation and a write-set
//! check before it can be exchanged. No transaction is submitted on chain.
use super::{
    Anchor, Protocol, ServerIdentity, WebAuthConfig, WebAuthOptions, WebAuthToken, context,
};
use crate::{
    AuthEntrySigner, ColibriError, LocalSigner, Result, RpcClient, auth, error::codes::*,
    rpc::HttpRpc, signer, wire, xdr::*,
};
use serde_json::json;
use std::{collections::BTreeMap, sync::Arc};

mod verify;
pub use verify::*;
mod authorize;
pub use authorize::*;
mod simulation;
pub use simulation::*;
mod client;

const METHOD: &str = "web_auth_verify";
const FIELD: &str = "authorization_entries";
/// Bounded XDR vector submitted as one encoded challenge.
pub type AuthorizationEntries = VecM<SorobanAuthorizationEntry>;

/// Contract account and optional domain identifying the authentication request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sep45Request {
    /// Contract address to authenticate.
    pub account: ContractId,
    /// Client domain to include in the challenge.
    pub client_domain: Option<String>,
}
impl Sep45Request {
    /// Request a contract challenge with no client domain.
    pub fn new(account: ContractId) -> Self {
        Self {
            account,
            client_domain: None,
        }
    }
}
/// Expected identity, invocation target and freshness for challenge validation.
#[derive(Debug, Clone)]
pub struct Sep45Verification {
    /// Known server public key, domains and network.
    pub server: ServerIdentity,
    /// Expected contract implementing WebAuth verification.
    pub web_auth_contract_id: ContractId,
    /// Original request to compare against invocation arguments.
    pub request: Sep45Request,
    /// Signing account obtained from the client domain.
    pub client_domain_account: Option<AccountId>,
    /// Ledger sequence for the expiration check.
    pub latest_ledger: u32,
}
/// Verified invocation, arguments and role locations within a server challenge.
#[derive(Debug, Clone)]
pub struct VerifiedSep45Challenge {
    /// Client contract requesting authentication.
    pub account: ContractId,
    /// Server identity bound by the verified challenge.
    pub server: ServerIdentity,
    /// Address of the expected WebAuth verification contract.
    pub web_auth_contract_id: ContractId,
    /// Original Soroban argument to preserve when simulating the challenge.
    pub invocation_argument: ScVal,
    /// Decoded invocation arguments.
    pub arguments: BTreeMap<String, String>,
    /// Additional arguments outside the standard required fields.
    pub extension_arguments: BTreeMap<String, String>,
    /// Position of the client’s authorization entry.
    pub client_entry_index: usize,
    /// Position of the signed server entry.
    pub server_entry_index: usize,
    /// Position of the optional domain entry.
    pub client_domain_entry_index: Option<usize>,
    /// Verified client domain.
    pub client_domain: Option<String>,
    /// Expected signer for the optional domain entry.
    pub client_domain_account: Option<AccountId>,
    /// Expiration ledger in the server’s credentials.
    pub server_expiration_ledger: u32,
}

/// Original encoded challenge and immutable verified interpretation.
#[derive(Debug, Clone)]
pub struct Sep45Challenge {
    verified: Arc<VerifiedSep45Challenge>,
    entries: Arc<AuthorizationEntries>,
    xdr: Arc<str>,
}
impl Sep45Challenge {
    /// Borrow the verified arguments and role assignments.
    pub fn verified(&self) -> &VerifiedSep45Challenge {
        &self.verified
    }
    /// Borrow the complete original set of server-provided entries.
    pub fn entries(&self) -> &AuthorizationEntries {
        &self.entries
    }
    /// Borrow the original authorization entries as base64 XDR.
    pub fn to_xdr(&self) -> &str {
        &self.xdr
    }
    /// Borrow the contract account requesting authentication.
    pub fn account(&self) -> &ContractId {
        &self.verified.account
    }
    /// Borrow the client domain when present.
    pub fn client_domain(&self) -> Option<&str> {
        self.verified.client_domain.as_deref()
    }
    /// Borrow the account expected to authorize the client domain.
    pub fn client_domain_account(&self) -> Option<&AccountId> {
        self.verified.client_domain_account.as_ref()
    }
    /// Read the server’s ledger expiration bound.
    pub fn server_expiration_ledger(&self) -> u32 {
        self.verified.server_expiration_ledger
    }
}
/// Challenge returned by the wallet, before enforcing simulation.
#[derive(Clone)]
pub struct Sep45AuthorizedChallenge {
    original: Sep45Challenge,
    entries: Arc<AuthorizationEntries>,
    xdr: Arc<str>,
    until: u32,
}
impl Sep45AuthorizedChallenge {
    /// Original verified server challenge.
    pub fn original(&self) -> &Sep45Challenge {
        &self.original
    }
    /// Expected identity and invocation from the server challenge.
    pub fn verified(&self) -> &VerifiedSep45Challenge {
        self.original.verified()
    }
    /// Borrow the collected server, wallet and optional client-domain authorizations.
    pub fn entries(&self) -> &AuthorizationEntries {
        &self.entries
    }
    /// Borrow the authorized entries as base64 XDR.
    pub fn to_xdr(&self) -> &str {
        &self.xdr
    }
    /// Last client ledger selected from the requested lifetime and server bound.
    pub fn valid_until_ledger_seq(&self) -> u32 {
        self.until
    }
}
/// Authorized challenge with a successful enforcing simulation and checked footprint.
#[derive(Clone)]
pub struct Sep45PreparedChallenge {
    authorized: Sep45AuthorizedChallenge,
    receipt: Arc<Sep45SimulationReceipt>,
}
impl Sep45PreparedChallenge {
    /// Borrow the challenge used for simulation.
    pub fn authorized(&self) -> &Sep45AuthorizedChallenge {
        &self.authorized
    }
    /// Inspect the entries prepared for submission.
    pub fn entries(&self) -> &AuthorizationEntries {
        self.authorized.entries()
    }
    /// Borrow the base64 XDR submitted to the server.
    pub fn to_xdr(&self) -> &str {
        self.authorized.to_xdr()
    }
    /// Borrow the simulation evidence, including observed read and write keys.
    pub fn receipt(&self) -> &Sep45SimulationReceipt {
        &self.receipt
    }
}

/// Contract WebAuth client with an RPC transport for enforcing simulation.
#[derive(Clone)]
pub struct Sep45Client {
    anchor: Anchor,
    contract: ContractId,
    rpc: RpcClient,
}
