use super::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use stellar_colibri::{
    LedgerEntries, NetworkConfig, RpcClient,
    ledger::{Observation, ResolvedContractExecutable},
    network::Endpoints,
    xdr::{ContractExecutable, Hash},
};

/// Exclusive alternatives prevent a second endpoint from overriding the chosen ledger.
#[derive(Clone)]
pub enum VerificationNetwork {
    /// Reuse an SDK network configuration.
    NetworkConfig(NetworkConfig),
    /// Reuse a caller-supplied RPC client.
    Rpc {
        /// RPC client for contract instance and code lookups.
        rpc: RpcClient,
        /// Stellar network identity to record in the report.
        network_passphrase: String,
    },
    /// Construct the ledger reader from a specific RPC endpoint.
    RpcUrl {
        /// Absolute URL of the Stellar RPC server.
        rpc_url: String,
        /// Stellar network identity to record in the report.
        network_passphrase: String,
        /// Explicitly permit a non-TLS endpoint for local use.
        allow_http: bool,
    },
}
impl From<NetworkConfig> for VerificationNetwork {
    fn from(value: NetworkConfig) -> Self {
        Self::NetworkConfig(value)
    }
}
/// Ledger reader and network description shared by deployed target resolvers.
#[derive(Clone)]
pub struct NormalizedVerificationNetwork {
    /// Typed contract instance and code lookup.
    pub ledger_entries: LedgerEntries,
    /// Network identity and endpoint information suitable for evidence.
    pub evidence: VerificationNetworkEvidence,
}
/// Resolve the configured RPC transport to a ledger entry reader.
pub fn create_verification_ledger_entries(network: &VerificationNetwork) -> Result<LedgerEntries> {
    match network {
        VerificationNetwork::NetworkConfig(cfg) => LedgerEntries::new(cfg),
        VerificationNetwork::Rpc { rpc, .. } => Ok(LedgerEntries::from_rpc(rpc.clone())),
        VerificationNetwork::RpcUrl {
            rpc_url,
            network_passphrase,
            allow_http,
        } => LedgerEntries::new(&NetworkConfig::custom(network_passphrase).with_endpoints(
            Endpoints {
                rpc_url: Some(rpc_url.clone()),
                allow_http: Some(*allow_http),
                ..Default::default()
            },
        )),
    }
    .map_err(|e| BLDV_042.caused_by(e))
}
/// Validate the network identity and prepare ledger access and report metadata.
pub fn normalize_verification_network(
    network: impl Into<VerificationNetwork>,
) -> Result<NormalizedVerificationNetwork> {
    normalize_network(network.into())
}
fn normalize_network(network: VerificationNetwork) -> Result<NormalizedVerificationNetwork> {
    let (input, phrase, url, allow_http) = match &network {
        VerificationNetwork::NetworkConfig(c) => (
            NetworkInput::NetworkConfig,
            c.passphrase(),
            c.rpc_url(),
            c.allow_http(),
        ),
        VerificationNetwork::Rpc {
            network_passphrase, ..
        } => (NetworkInput::Rpc, network_passphrase.as_str(), None, false),
        VerificationNetwork::RpcUrl {
            rpc_url,
            network_passphrase,
            allow_http,
        } => (
            NetworkInput::RpcUrl,
            network_passphrase.as_str(),
            Some(rpc_url.as_str()),
            *allow_http,
        ),
    };
    if phrase.trim().is_empty() {
        return Err(BLDV_000.error("A network passphrase is required"));
    }
    create_verification_ledger_entries(&network).map(|ledger_entries| {
        NormalizedVerificationNetwork {
            ledger_entries,
            evidence: VerificationNetworkEvidence {
                input,
                network_passphrase: phrase.into(),
                rpc_url: url.map(locator),
                allow_http,
            },
        }
    })
}

/// Find verification targets and record where the bytes were observed.
#[async_trait]
pub trait VerificationTargetResolver: Send + Sync {
    /// Resolve a target into Wasm or a built-in asset contract.
    async fn resolve(&self, target: &VerificationTarget) -> Result<ResolvedVerificationTarget>;
}
/// Target material with its resolution evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedVerificationTarget {
    /// A Wasm module that can be compared to a rebuilt artifact.
    Wasm {
        /// Exact target bytes.
        wasm: Arc<[u8]>,
        /// Resolution details including applicable ledger observations.
        evidence: VerificationTargetEvidence,
    },
    /// Built-in Stellar asset contract without a Wasm artifact.
    StellarAssetContract {
        /// Resolution details including applicable ledger observations.
        evidence: VerificationTargetEvidence,
    },
}
impl ResolvedVerificationTarget {
    /// Borrow the resolution record for either target kind.
    pub fn evidence(&self) -> &VerificationTargetEvidence {
        match self {
            Self::Wasm { evidence, .. } | Self::StellarAssetContract { evidence } => evidence,
        }
    }
    /// Borrow module bytes when available.
    pub fn wasm(&self) -> Option<&[u8]> {
        match self {
            Self::Wasm { wasm, .. } => Some(wasm),
            Self::StellarAssetContract { .. } => None,
        }
    }
    /// Measure a caller-provided module and record its label and timestamp.
    pub fn from_wasm(wasm: impl Into<Arc<[u8]>>, label: Option<String>, time: String) -> Self {
        let bytes = wasm.into();
        let evidence = VerificationTargetEvidence {
            kind: TargetKind::Wasm,
            label,
            contract_id: None,
            wasm_hash: Some(sha256_hex(&bytes)),
            wasm_length: Some(bytes.len()),
            external_reference: None,
            last_modified_ledger_seq: None,
            observed_at: time,
        };
        Self::Wasm {
            wasm: bytes,
            evidence,
        }
    }
}
/// Resolve a deployed target using Stellar RPC.
#[derive(Clone)]
pub struct StellarVerificationTargetResolver {
    network: Option<NormalizedVerificationNetwork>,
    now: VerificationClock,
}
impl StellarVerificationTargetResolver {
    /// Configure ledger lookup for deployed targets.
    pub fn new(network: Option<NormalizedVerificationNetwork>) -> Self {
        Self {
            network,
            now: Arc::new(verification_timestamp),
        }
    }
    /// Substitute the time source used to record target observations.
    #[must_use]
    pub fn with_clock(mut self, clock: VerificationClock) -> Self {
        self.now = clock;
        self
    }
}
/// Handle in-memory modules locally and delegate deployed targets to Stellar RPC.
#[derive(Clone)]
pub struct DefaultVerificationTargetResolver(StellarVerificationTargetResolver);
impl DefaultVerificationTargetResolver {
    /// Configure optional RPC access for deployed contracts and code hashes.
    pub fn new(network: Option<NormalizedVerificationNetwork>) -> Self {
        Self(StellarVerificationTargetResolver::new(network))
    }
    /// Substitute the time source used to record target observations.
    #[must_use]
    pub fn with_clock(self, clock: VerificationClock) -> Self {
        Self(self.0.with_clock(clock))
    }
}
impl Default for DefaultVerificationTargetResolver {
    fn default() -> Self {
        Self::new(None)
    }
}
#[async_trait]
impl VerificationTargetResolver for DefaultVerificationTargetResolver {
    async fn resolve(&self, target: &VerificationTarget) -> Result<ResolvedVerificationTarget> {
        match target {
            VerificationTarget::Wasm { wasm, label } => Ok(ResolvedVerificationTarget::from_wasm(
                wasm.as_slice(),
                label.clone(),
                (self.0.now)(),
            )),
            other => self.0.resolve(other).await,
        }
    }
}

fn observed(o: Observation) -> VerificationLedgerObservationEvidence {
    VerificationLedgerObservationEvidence {
        observed_at_ledger: o.observed_at_ledger,
        last_modified_ledger_seq: o.last_modified_ledger_seq,
    }
}
fn instance_error(id: String, e: ColibriError) -> ColibriError {
    let code = if [LDE_015, LDE_016, LDE_017, LDE_018]
        .iter()
        .any(|c| e.is(*c))
    {
        BLDV_133
    } else {
        BLDV_050
    };
    code.data(json!({"contractId":id})).with_cause(e)
}
async fn code_for(
    ledger: &LedgerEntries,
    expected: Hash,
    mut evidence: VerificationTargetEvidence,
) -> Result<ResolvedVerificationTarget> {
    let code = ledger.contract_code(expected.clone()).await.map_err(|e| {
        let code = if e.is(LDE_010) { BLDV_049 } else { BLDV_051 };
        code.data(json!({"wasmHash":hex::encode(expected.0),"contractId":evidence.contract_id}))
            .with_cause(e)
    })?;
    // The ledger key and value hash have already been compared by LedgerEntries.
    // Check the actual code bytes too, even when a provider claims the expected hash.
    let actual = stellar_colibri::hash(&code.code);
    if expected.0 != actual {
        return Err(
            BLDV_049.data(json!({"expected":hex::encode(expected.0),"actual":hex::encode(actual)}))
        );
    }
    evidence.last_modified_ledger_seq = code.observation.last_modified_ledger_seq;
    evidence.wasm_hash = Some(hex::encode(actual));
    evidence.wasm_length = Some(code.code.len());
    Ok(ResolvedVerificationTarget::Wasm {
        wasm: code.value.code.into_vec().into(),
        evidence,
    })
}
fn stellar_asset(
    mut evidence: VerificationTargetEvidence,
    instance: Option<Observation>,
) -> Result<ResolvedVerificationTarget> {
    if evidence.kind != TargetKind::ContractId {
        return Err(BLDV_052.error("Stellar Asset resolution needs a contract instance"));
    }
    evidence.last_modified_ledger_seq = instance.and_then(|obs| obs.last_modified_ledger_seq);
    Ok(ResolvedVerificationTarget::StellarAssetContract { evidence })
}
async fn observed_target(
    ledger: &LedgerEntries,
    resolved: ResolvedContractExecutable,
    mut evidence: VerificationTargetEvidence,
) -> Result<ResolvedVerificationTarget> {
    let hash = match resolved.executable {
        ContractExecutable::StellarAsset => return stellar_asset(evidence, resolved.instance),
        ContractExecutable::Wasm(hash) => hash,
        ContractExecutable::ExternalRef(external) => {
            evidence.external_reference = Some(VerificationExternalReferenceEvidence {
                executable_owner: external.executable_owner.to_string(),
                tag: TagEvidence {
                    encoding: "base64".into(),
                    value: STANDARD.encode(external.tag.0.as_slice()),
                },
                instance: resolved.instance.map(observed),
                reference: observed(
                    resolved
                        .reference
                        .expect("LedgerEntries recorded the executable reference"),
                ),
            });
            resolved
                .resolved_wasm_hash
                .expect("LedgerEntries returned the referenced Wasm hash")
        }
    };
    code_for(ledger, hash, evidence).await
}
#[async_trait]
impl VerificationTargetResolver for StellarVerificationTargetResolver {
    async fn resolve(&self, target: &VerificationTarget) -> Result<ResolvedVerificationTarget> {
        let evidence = |kind, contract_id| VerificationTargetEvidence {
            kind,
            contract_id,
            label: target.label().map(str::to_owned),
            wasm_hash: None,
            wasm_length: None,
            external_reference: None,
            last_modified_ledger_seq: None,
            observed_at: (self.now)(),
        };
        match (self.network.as_ref(), target) {
            (Some(network), VerificationTarget::WasmHash { wasm_hash, .. }) => {
                let ledger = &network.ledger_entries;
                code_for(
                    ledger,
                    wasm_hash.clone(),
                    evidence(TargetKind::WasmHash, None),
                )
                .await
            }
            (Some(network), VerificationTarget::ContractId { contract_id, .. }) => {
                let ledger = &network.ledger_entries;
                let resolved = ledger
                    .resolve_contract_executable(contract_id)
                    .await
                    .map_err(|e| instance_error(contract_id.to_string(), e))?;
                observed_target(
                    ledger,
                    resolved,
                    evidence(TargetKind::ContractId, Some(contract_id.to_string())),
                )
                .await
            }
            (Some(network), VerificationTarget::ExternalRef { external_ref, .. }) => {
                let ledger = &network.ledger_entries;
                let resolved = ledger
                    .resolve_external_reference(external_ref.clone())
                    .await
                    .map_err(|e| BLDV_133.caused_by(e))?;
                observed_target(ledger, resolved, evidence(TargetKind::ExternalRef, None)).await
            }
            (_, VerificationTarget::Wasm { .. }) => {
                Err(BLDV_052.error("A direct Wasm target does not require a ledger"))
            }
            (None, _) => Err(BLDV_001.failure()),
        }
    }
}
#[cfg(test)]
#[path = "../../tests/unit/providers/target.rs"]
mod tests;
