use super::*;

/// Source from which to resolve one immutable contract specification.
#[derive(Clone)]
pub enum BindingSource {
    /// Complete local Wasm, including its embedded spec.
    Wasm(Vec<u8>),
    /// Already decoded specification, with no network access.
    Spec(Spec),
    /// Deployed contract with a potentially upgradeable executable.
    Contract {
        /// Client for contract and Wasm lookups.
        client: Client,
        /// Contract whose current executable defines the interface.
        id: ContractId,
    },
    /// Code selected by its network Wasm hash.
    Hash {
        /// Client for the ledger hosting this module.
        client: Client,
        /// SHA-256 code hash to fetch and verify.
        hash: Hash,
    },
}
/// Origin recorded for a generated binding.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    /// Local Wasm bytes.
    Wasm,
    /// In-memory specification.
    Spec,
    /// Address-based deployment lookup.
    Contract,
    /// Hash-based code lookup.
    Hash,
}
/// Information identifying the code used during binding generation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BindingProvenance {
    /// Source selection mode.
    pub kind: SourceKind,
    /// Hexadecimal hash of the loaded Wasm, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wasm_hash: Option<String>,
    /// Address of the deployed instance when loading by contract.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_id: Option<ContractId>,
    /// Separate network observations for the instance, reference and code as applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<LoadedContractSnapshot>,
}
/// Resolved spec and origin ready to pass to the generator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedBindingSource {
    /// Immutable ABI definitions.
    pub spec: Spec,
    /// Provenance describing this load.
    pub provenance: BindingProvenance,
}
impl LoadedBindingSource {
    fn local(spec: Spec, kind: SourceKind, wasm_hash: Option<String>) -> Self {
        Self {
            spec,
            provenance: BindingProvenance {
                kind,
                wasm_hash,
                contract_id: None,
                snapshot: None,
            },
        }
    }
}
impl BindingSource {
    /// Read a local Wasm file into memory, deferring ABI extraction until loading.
    pub fn file(path: &Path) -> Result<Self> {
        std::fs::read(path)
            .map(Self::Wasm)
            .map_err(|e| CBG_003.caused_by(e))
    }
}

async fn fetch(
    client: Client,
    source: ContractSource,
    kind: SourceKind,
) -> Result<LoadedBindingSource> {
    let mut contract = Contract::new(client, source);
    let spec = contract.load_spec_from_network().await?.clone();
    let snapshot = contract
        .loaded_snapshot()
        .expect("successful load installs snapshot");
    Ok(LoadedBindingSource {
        spec,
        provenance: BindingProvenance {
            kind,
            wasm_hash: Some(hex::encode(snapshot.wasm_hash.0)),
            contract_id: snapshot.contract_id.clone(),
            snapshot: Some(snapshot.clone()),
        },
    })
}
/// Loading a deployed contract uses the same executable resolution and hash
/// check as a regular contract. A local Wasm or immutable spec never uses RPC.
pub async fn load_binding_source(source: BindingSource) -> Result<LoadedBindingSource> {
    use BindingSource::*;
    let result = match source {
        Spec(spec) => Ok(LoadedBindingSource::local(spec, SourceKind::Spec, None)),
        Wasm(bytes) => stellar_colibri::Spec::from_wasm(&bytes).map(|spec| {
            LoadedBindingSource::local(
                spec,
                SourceKind::Wasm,
                Some(hex::encode(stellar_colibri::hash(bytes))),
            )
        }),
        Contract { client, id } => {
            fetch(client, ContractSource::Id(id), SourceKind::Contract).await
        }
        Hash { client, hash } => {
            fetch(client, ContractSource::WasmHash(hash), SourceKind::Hash).await
        }
    };
    result.map_err(|error| CBG_003.caused_by(error))
}
