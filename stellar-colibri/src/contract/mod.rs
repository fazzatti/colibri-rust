//! Deploy, load and call Soroban contracts. A client can start with an ID,
//! bytecode, an uploaded hash, or an external executable reference. Explicit
//! refreshes replace the last verified snapshot only after every read and
//! ABI decoding step succeeds.
use crate::{
    Client, ColibriError, NetworkConfig, Result, SorobanValue, Spec, Submission, Symbol,
    TransactionConfig,
    error::codes::*,
    ledger::{Entry, Observation, ResolvedContractExecutable, keys},
    pipelines::{InvokeContractPipeline, ReadFromContractPipeline},
    plugins::{self, ContractErrorMap, ContractErrorMatcher, ErrorMatcher, MatchStrategy},
    spec::{ContractMetadata, SepClaimAnalysis},
    values,
    xdr::*,
};
use serde_json::{Value, json};
use std::sync::Arc;

mod calls;
pub mod events;
pub use events::{
    ContractEventDefinition, ContractEventOptions, ContractEventRegistry, DecodedEvent,
};
mod deploy;
mod load;
pub use calls::*;
pub use deploy::*;
pub use load::*;

/// Exactly one initial source. Additional observations can be obtained by
/// explicitly loading or deploying.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractSource {
    /// A deployed instance. Reads resolve its current executable when loading the spec.
    Id(ContractId),
    /// Local Wasm bytes ready for inspection or upload.
    Wasm(Arc<[u8]>),
    /// An existing network code entry identified by content hash.
    WasmHash(Hash),
    /// An owner and tag whose current value resolves to a code hash.
    ExternalRef(ContractExecutableExternalRef),
}
/// Optional fields for adapters receiving an untyped configuration. Prefer
/// `ContractSource` in native Rust.
#[derive(Debug, Clone, Default)]
pub struct ContractSources {
    /// Textual C address of a deployed contract.
    pub contract_id: Option<String>,
    /// Original unencoded Wasm bytes.
    pub wasm: Option<Vec<u8>>,
    /// Hexadecimal content hash.
    pub wasm_hash: Option<String>,
    /// External executable owner and opaque tag.
    pub external_ref: Option<ContractExecutableExternalRef>,
}
impl TryFrom<ContractSources> for ContractSource {
    type Error = ColibriError;
    fn try_from(s: ContractSources) -> Result<Self> {
        match (s.contract_id, s.wasm, s.wasm_hash, s.external_ref) {
            (Some(id), None, None, None) => {
                id.parse().map(Self::Id).map_err(|e| CONTR_011.caused_by(e))
            }
            (None, Some(bytes), None, None) => Ok(Self::Wasm(bytes.into())),
            (None, None, Some(hash), None) => keys::parse_hash(&hash).map(Self::WasmHash),
            (None, None, None, Some(r)) => Ok(Self::ExternalRef(r)),
            (None, None, None, None) => Err(CONTR_003.failure()),
            _ => Err(CONTR_013.failure()),
        }
    }
}

/// Contract handle with independently configurable simulation and submission pipelines.
#[derive(Clone)]
pub struct Contract {
    client: Client,
    /// Simulation path for read calls.
    pub read_pipe: ReadFromContractPipeline,
    /// Signed path for writes, code upload and deployment.
    pub invoke_pipe: InvokeContractPipeline,
    id: Option<ContractId>,
    hash: Option<Hash>,
    reference: Option<ContractExecutableExternalRef>,
    wasm: Option<Arc<[u8]>>,
    spec: Option<Spec>,
    snapshot: Option<LoadedContractSnapshot>,
    registry: std::sync::OnceLock<Result<Arc<ContractEventRegistry>>>,
}
impl Client {
    /// Create an address-bound handle without fetching code.
    pub fn contract(&self, id: ContractId) -> Contract {
        Contract::new(self.clone(), ContractSource::Id(id))
    }
    /// Create a local Wasm handle sharing the client’s network.
    pub fn wasm(&self, bytes: impl AsRef<[u8]>) -> Contract {
        Contract::from_wasm(self.clone(), bytes)
    }
}
fn missing(field: &str) -> ColibriError {
    CONTR_005
        .error(format!("Missing required contract property: {field}"))
        .with_details(format!(
            "The contract property '{field}' is required but was not set."
        ))
        .with_data(json!({"property":field,"propertyName":field}))
}
fn already_set(field: &str) -> ColibriError {
    CONTR_006
        .error(format!("Property already set: {field}"))
        .with_details(format!(
            "The contract property '{field}' has already been set and cannot be modified."
        ))
        .with_data(json!({"property":field,"propertyName":field}))
}

impl Contract {
    /// Bind a client to one source. Construction performs no network I/O.
    pub fn new(client: Client, source: ContractSource) -> Self {
        let mut this = Self {
            read_pipe: client.read_pipeline(),
            invoke_pipe: client.invoke_pipeline(),
            client,
            id: None,
            hash: None,
            wasm: None,
            spec: None,
            snapshot: None,
            registry: Default::default(),
            reference: None,
        };
        match source {
            ContractSource::Id(id) => this.id = Some(id),
            ContractSource::Wasm(bytes) => this.wasm = Some(bytes),
            ContractSource::WasmHash(hash) => this.hash = Some(hash),
            ContractSource::ExternalRef(r) => this.reference = Some(r),
        }
        this
    }
    /// Require a passphrase and RPC endpoint before creating the contract client.
    pub fn from_network(network: NetworkConfig, source: ContractSource) -> Result<Self> {
        if network.passphrase().is_empty() {
            return Err(CONTR_001.failure());
        }
        if network.rpc_url().is_none() {
            return Err(CONTR_002.failure());
        }
        Client::new(network).map(|c| Self::new(c, source))
    }
    /// Retain a copy of local Wasm for later inspection or upload.
    pub fn from_wasm(client: Client, bytes: impl AsRef<[u8]>) -> Self {
        Self::new(client, ContractSource::Wasm(bytes.as_ref().into()))
    }
    /// Parse a C address and bind it without a network read.
    pub fn from_address(client: Client, address: &str) -> Result<Self> {
        address
            .parse()
            .map(|id| client.contract(id))
            .map_err(|e| CONTR_011.caused_by(e))
    }
    /// Return the handle with a supplied spec, replacing any previous spec and cached
    /// event registry.
    #[must_use]
    pub fn with_spec(mut self, spec: Spec) -> Self {
        self.replace_spec(spec);
        self
    }
    fn replace_spec(&mut self, spec: Spec) -> &Spec {
        self.registry.take();
        self.spec.insert(spec)
    }
    /// Set the spec only if one has yet to be installed.
    pub fn set_spec(&mut self, spec: Spec) -> Result<()> {
        if self.spec.is_some() {
            return Err(already_set("spec"));
        }
        self.replace_spec(spec);
        Ok(())
    }
    /// Bind a deployed address once, invalidating a previously unbound event registry.
    pub fn bind(&mut self, id: ContractId) -> Result<()> {
        if self.id.is_some() {
            return Err(already_set("contractId"));
        }
        self.registry.take();
        self.id = Some(id);
        Ok(())
    }
    /// Borrow the client shared by both pipelines.
    pub fn client(&self) -> &Client {
        &self.client
    }
    /// Require a bound contract address.
    pub fn id(&self) -> Result<&ContractId> {
        self.id.as_ref().ok_or_else(|| missing("contractId"))
    }
    pub(crate) fn configured_spec(&self) -> Option<&Spec> {
        self.spec.as_ref()
    }
    /// Borrow the loaded or supplied spec without initiating a fetch.
    pub fn spec(&self) -> Result<&Spec> {
        self.configured_spec().ok_or_else(|| missing("spec"))
    }
    /// Require locally retained contract bytes.
    pub fn wasm(&self) -> Result<&[u8]> {
        self.wasm.as_deref().ok_or_else(|| missing("wasm"))
    }
    /// Require a supplied, confirmed or resolved Wasm hash.
    pub fn wasm_hash(&self) -> Result<&Hash> {
        self.hash.as_ref().ok_or_else(|| missing("wasmHash"))
    }
    /// Borrow the explicitly configured owner and executable tag.
    pub fn external_ref(&self) -> Result<&ContractExecutableExternalRef> {
        self.reference
            .as_ref()
            .ok_or_else(|| missing("externalRef"))
    }
    /// Inspect the most recent successful spec refresh from the network.
    pub fn loaded_snapshot(&self) -> Option<&LoadedContractSnapshot> {
        self.snapshot.as_ref()
    }
    /// Decode the metadata sections of locally retained code.
    pub fn metadata(&self) -> Result<ContractMetadata> {
        self.wasm().and_then(ContractMetadata::from_wasm)
    }
    /// Analyze standards claimed by the contract metadata.
    pub fn sep_claims(&self) -> Result<SepClaimAnalysis> {
        self.metadata().map(|m| m.sep_claims())
    }
    /// Test a standards claim independently of ABI conformance.
    pub fn claims_sep(&self, sep: u64) -> Result<bool> {
        self.sep_claims().and_then(|claims| claims.claims(sep))
    }
    /// Construct the instance’s ledger key from its bound contract ID.
    pub fn footprint(&self) -> Result<LedgerKeyContractData> {
        self.id().map(keys::contract_instance)
    }
    /// Read a storage value by key and durability at this contract’s address.
    pub async fn ledger_entry(
        &self,
        key: ScVal,
        durability: ContractDataDurability,
    ) -> Result<Entry<ContractDataEntry>> {
        self.client
            .ledger_entries()
            .contract_data(self.id()?, key, durability)
            .await
    }
    /// Read the validated contract instance or report a missing deployment.
    pub async fn instance(&self) -> Result<Entry<ContractDataEntry>> {
        let id = self.id()?;
        self.client
            .ledger_entries()
            .contract_instance(id)
            .await
            .map_err(missing_instance)
    }
}
mod method;
pub use method::*;
