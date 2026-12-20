use super::*;
use std::path::PathBuf;
use stellar_colibri::xdr::{ContractExecutableExternalRef, ContractId, Hash};

/// Origin of the verification recipe and its trust boundary.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ContractBuildVerificationMode {
    /// Use the recipe embedded in the target Wasm.
    StrictSep58,
    /// Use a separate caller-provided recipe, retaining its provenance on success.
    OutOfBand,
}

/// Select exactly one source of the original executable.
#[skip_serializing_none]
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged, rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum VerificationTarget {
    /// Verify a local module without looking up a deployment.
    Wasm {
        /// Complete original Wasm bytes.
        wasm: Vec<u8>,
        /// Optional label copied into target evidence.
        label: Option<String>,
    },
    /// Retrieve network code by content hash.
    WasmHash {
        /// Required hash of the code entry.
        wasm_hash: Hash,
        /// Optional label copied into target evidence.
        label: Option<String>,
    },
    /// Resolve the current executable of a deployed contract.
    ContractId {
        /// Address of the deployment.
        contract_id: ContractId,
        /// Optional label copied into target evidence.
        label: Option<String>,
    },
    /// Resolve a named external executable independently of an instance.
    ExternalRef {
        /// Executable owner and opaque tag.
        external_ref: ContractExecutableExternalRef,
        /// Optional label copied into target evidence.
        label: Option<String>,
    },
}
impl VerificationTarget {
    /// Select local target bytes without a label.
    pub fn wasm(bytes: impl Into<Vec<u8>>) -> Self {
        Self::Wasm {
            wasm: bytes.into(),
            label: None,
        }
    }
    /// Select the exact content of a network code entry.
    pub fn hash(wasm_hash: Hash) -> Self {
        Self::WasmHash {
            wasm_hash,
            label: None,
        }
    }
    /// Select a deployed instance for resolution.
    pub fn contract(contract_id: ContractId) -> Self {
        Self::ContractId {
            contract_id,
            label: None,
        }
    }
    /// Select the owner and tag of an external executable.
    pub fn external(external_ref: ContractExecutableExternalRef) -> Self {
        Self::ExternalRef {
            external_ref,
            label: None,
        }
    }
    /// Inspect the caller’s optional label.
    pub fn label(&self) -> Option<&str> {
        match self {
            Self::Wasm { label, .. }
            | Self::WasmHash { label, .. }
            | Self::ContractId { label, .. }
            | Self::ExternalRef { label, .. } => label.as_deref(),
        }
    }
    /// Project the target for evidence without embedding its module bytes.
    pub fn redacted(&self) -> Value {
        let mut target = match self {
            Self::Wasm { wasm, .. } => json!({"kind":"wasm","wasmLength":wasm.len()}),
            Self::WasmHash { wasm_hash, .. } => {
                json!({"kind":"wasmHash","wasmHash":hex::encode(wasm_hash.0)})
            }
            Self::ContractId { contract_id, .. } => {
                json!({"kind":"contractId","contractId":contract_id.to_string()})
            }
            Self::ExternalRef { .. } => json!({"kind":"externalRef"}),
        };
        if let Some(label) = self.label() {
            target["label"] = json!(label);
        }
        target
    }
}

/// Supported source archive containers.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum VerificationArchiveFormat {
    /// Uncompressed tar stream.
    Tar,
    /// Gzip-compressed tar stream.
    TarGzip,
    /// ZIP container.
    Zip,
}
/// Archive format requested from the GitHub repository provider.
#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum GitHubArchiveFormat {
    /// Download a compressed tar archive.
    #[default]
    TarGzip,
    /// Download a ZIP archive.
    Zip,
}

/// Origin of the inputs for rebuilding the contract.
#[skip_serializing_none]
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum VerificationSource {
    /// Use an archive supplied in memory.
    Archive {
        /// Original archive bytes, before unpacking.
        bytes: Vec<u8>,
        /// Descriptive filename used for format detection.
        name: String,
        /// Explicit format when known.
        format: Option<VerificationArchiveFormat>,
    },
    /// Resolve a local source path.
    Path {
        /// Archive file or, for an out-of-band recipe, source directory.
        path: PathBuf,
    },
    /// Retrieve an archive over HTTP subject to the configured policy.
    Url {
        /// Address of the source archive.
        url: String,
    },
    /// Request a snapshot of one GitHub revision.
    GithubArchive {
        /// GitHub account or organization.
        owner: String,
        /// Repository name without the owner.
        repository: String,
        /// Branch, tag or commit. Prefer an immutable commit ID.
        revision: String,
        /// Requested archive encoding.
        format: Option<GitHubArchiveFormat>,
    },
    /// Request one named asset of a GitHub release.
    GithubReleaseAsset {
        /// GitHub account or organization.
        owner: String,
        /// Repository name without the owner.
        repository: String,
        /// Tag identifying the intended release.
        tag: String,
        /// Exact filename of the release asset.
        asset: String,
    },
}
impl VerificationSource {
    /// Provide an in-memory archive and infer its format.
    pub fn archive(name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self::Archive {
            bytes: bytes.into(),
            name: name.into(),
            format: None,
        }
    }
    /// Select a file or local directory as the source.
    pub fn path(path: impl Into<PathBuf>) -> Self {
        Self::Path { path: path.into() }
    }
    /// Select a source URL, deferring policy checks until resolution.
    pub fn url(url: impl Into<String>) -> Self {
        Self::Url { url: url.into() }
    }
    /// Describe the source without including archive contents or recognized URL
    /// credentials.
    pub fn redacted(&self) -> Value {
        match self {
            Self::Archive {
                name,
                bytes,
                format,
            } => {
                let mut result = json!({"type":"archive","name":name,"size":bytes.len()});
                if let Some(fmt) = format {
                    result["format"] = json!(fmt);
                }
                result
            }
            Self::Url { url } => json!({"type":"url","url":locator(url)}),
            Self::Path { path } => json!({"type":"path","path":path.to_string_lossy()}),
            other => json!(other),
        }
    }
}
/// A target and its recipe authority, with an optional alternative location for the same
/// source.
#[skip_serializing_none]
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "mode", rename_all = "camelCase", deny_unknown_fields)]
pub enum ContractBuildVerificationInput {
    /// Resolve and validate the producer’s SEP-58 recipe.
    StrictSep58 {
        /// Executable whose bytes must match the rebuild.
        target: VerificationTarget,
        /// Optional source override. The metadata digest still applies.
        source: Option<VerificationSource>,
    },
    /// Verify using an explicit recipe independent of any embedded build claim.
    OutOfBand {
        /// Executable whose bytes must match the rebuild.
        target: VerificationTarget,
        /// Required source for the caller-defined build.
        source: VerificationSource,
        /// Build instructions supplied by the caller.
        recipe: OutOfBandBuildRecipe,
    },
}
impl ContractBuildVerificationInput {
    /// Use embedded metadata, including its source locator when present.
    pub fn strict(target: VerificationTarget) -> Self {
        Self::StrictSep58 {
            target,
            source: None,
        }
    }
    /// Bind an explicit source and recipe to a target.
    pub fn out_of_band(
        target: VerificationTarget,
        source: VerificationSource,
        recipe: OutOfBandBuildRecipe,
    ) -> Self {
        Self::OutOfBand {
            target,
            source,
            recipe,
        }
    }
    /// Supply or replace the source location while preserving the verification mode.
    #[must_use]
    pub fn with_source(mut self, input: VerificationSource) -> Self {
        match &mut self {
            Self::StrictSep58 { source, .. } => *source = Some(input),
            Self::OutOfBand { source, .. } => *source = input,
        }
        self
    }
    /// Validate and deserialize a portable request, defaulting an omitted mode to strict
    /// SEP-58.
    pub fn from_json(mut value: Value) -> Result<Self> {
        if !is_contract_build_verification_input(&value) {
            return Err(BLDV_093.failure());
        }
        if value.get("mode").is_none() {
            value["mode"] = json!("strictSep58");
        }
        serde_json::from_value(value).map_err(|e| BLDV_093.caused_by(e))
    }
    /// Return the selected recipe authority.
    pub fn mode(&self) -> ContractBuildVerificationMode {
        match self {
            Self::StrictSep58 { .. } => ContractBuildVerificationMode::StrictSep58,
            Self::OutOfBand { .. } => ContractBuildVerificationMode::OutOfBand,
        }
    }
    /// Borrow the target independent of the verification mode.
    pub fn target(&self) -> &VerificationTarget {
        match self {
            Self::StrictSep58 { target, .. } | Self::OutOfBand { target, .. } => target,
        }
    }
    /// Borrow the explicit source if one was provided.
    pub fn source(&self) -> Option<&VerificationSource> {
        match self {
            Self::StrictSep58 { source, .. } => source.as_ref(),
            Self::OutOfBand { source, .. } => Some(source),
        }
    }
    /// Prepare a request summary for diagnostic evidence, omitting large binary inputs.
    pub fn redacted(&self) -> Value {
        let mut result = json!({"mode":self.mode(),"target":self.target().redacted()});
        if let Some(src) = self.source() {
            result["source"] = src.redacted();
        }
        if let Self::OutOfBand { recipe, .. } = self {
            let mut data = json!(recipe);
            if let Some(entries) = &recipe.metadata {
                data["metadata"] = json!(metadata_entries_for_evidence(entries));
            }
            result["recipe"] = data;
        }
        result
    }
}
impl std::fmt::Debug for ContractBuildVerificationInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.redacted().fmt(f)
    }
}
/// Check the mode discriminator before deserializing an external request.
/// `from_json` also checks all nested fields and the type of each target.
pub fn is_contract_build_verification_input(value: &Value) -> bool {
    if value.get("target").is_none() {
        return false;
    }
    match value.get("mode").map(Value::as_str) {
        None | Some(Some("strictSep58")) => value.get("recipe").is_none(),
        Some(Some("outOfBand")) => value.get("source").is_some() && value["recipe"].is_object(),
        _ => false,
    }
}
/// Project a verification input using the same redaction rules as the pipeline.
pub fn redact_contract_build_verification_input(input: &ContractBuildVerificationInput) -> Value {
    input.redacted()
}
impl std::fmt::Debug for VerificationTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.redacted().fmt(f)
    }
}
impl std::fmt::Debug for VerificationSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.redacted().fmt(f)
    }
}
