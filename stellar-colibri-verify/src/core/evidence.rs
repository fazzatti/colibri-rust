use super::*;

/// Ordered verification stages used to attribute logs and policy evidence.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum BuildVerificationStage {
    /// Obtain the original bytes or conclude that the contract has no applicable code.
    ResolveVerificationTarget,
    /// Inspect metadata sections and select the producer’s build declarations.
    ParseContractMetadata,
    /// Normalize the recipe and enforce the command and option policies.
    ValidateBuildRecipe,
    /// Retrieve the source and check any required archive digest.
    ResolveSourceArchive,
    /// Inspect and authorize the pinned build image.
    ResolveBuildImage,
    /// Run the accepted build within its execution limits.
    ExecuteContractBuild,
    /// Choose an eligible artifact from the build outputs.
    SelectBuildArtifact,
    /// Compare the selected artifact to the original bytes.
    CompareContractWasm,
}

/// Severity of a structured verification log event.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Detailed provider observations.
    Debug,
    /// Normal progress.
    Info,
    /// Nonfatal issue relevant to the conclusion.
    Warning,
    /// Failure preventing verification.
    Error,
}
/// Structured observation emitted during a verification run.
#[skip_serializing_none]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerificationLogEvent {
    /// Timestamp supplied by the verification clock.
    pub timestamp: String,
    /// Stage responsible for the observation.
    pub stage: BuildVerificationStage,
    /// Message severity.
    pub level: Level,
    /// Machine-readable event identifier.
    pub code: String,
    /// Human-readable description.
    pub message: String,
    /// Optional structured diagnostic context.
    pub data: Option<Value>,
}
/// Name and release of a tool involved in verification.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct VersionInfo {
    /// Package or runner name.
    pub name: String,
    /// Reported version.
    pub version: String,
}

/// How the caller specified the network service.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum NetworkInput {
    /// SDK network configuration.
    NetworkConfig,
    /// Preconfigured RPC adapter.
    Rpc,
    /// Explicit RPC endpoint.
    RpcUrl,
}
/// Network identity recorded for executable resolution.
#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VerificationNetworkEvidence {
    /// Passphrase identifying the ledger network.
    pub network_passphrase: String,
    /// RPC endpoint with recognized credentials removed, if available.
    pub rpc_url: Option<String>,
    /// Whether plain HTTP was permitted.
    pub allow_http: bool,
    /// Kind of network configuration provided by the caller.
    pub input: NetworkInput,
}
/// Ledger context for a single resolution step.
#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VerificationLedgerObservationEvidence {
    /// Latest ledger reported at the time of this observation.
    pub observed_at_ledger: u32,
    /// Last reported modification of this entry.
    pub last_modified_ledger_seq: Option<u32>,
}
/// Explicitly encoded executable tag preserving its original byte representation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TagEvidence {
    /// Encoding used for the tag value.
    pub encoding: String,
    /// Encoded tag bytes.
    pub value: String,
}
/// Evidence for resolving an owner and tag to a Wasm hash.
#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VerificationExternalReferenceEvidence {
    /// Contract owning the executable tag.
    pub executable_owner: String,
    /// Tag used in the persistent storage lookup.
    pub tag: TagEvidence,
    /// Observation of the referencing contract instance, if present.
    pub instance: Option<VerificationLedgerObservationEvidence>,
    /// Observation of the owner’s tag entry.
    pub reference: VerificationLedgerObservationEvidence,
}
/// Kind of original executable selection.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TargetKind {
    /// Direct Wasm input.
    Wasm,
    /// Network code selected by hash.
    WasmHash,
    /// Deployment selected by its contract address.
    ContractId,
    /// Code selected by owner and executable tag.
    ExternalRef,
}
/// Identity, size and lookup history of the target.
#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VerificationTargetEvidence {
    /// Target selection mode.
    pub kind: TargetKind,
    /// Optional caller label.
    pub label: Option<String>,
    /// Deployment address for an instance lookup.
    pub contract_id: Option<String>,
    /// Digest of the resolved target bytes, when available.
    pub wasm_hash: Option<String>,
    /// Original Wasm size in bytes.
    pub wasm_length: Option<usize>,
    /// Owner and tag evidence for an external executable.
    pub external_reference: Option<VerificationExternalReferenceEvidence>,
    /// Last known ledger modifying the resolved entry.
    pub last_modified_ledger_seq: Option<u32>,
    /// Recorded target observation time.
    pub observed_at: String,
}
/// Origin of the source locator.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SourceKind {
    /// Archive supplied in memory.
    Archive,
    /// Local filesystem path.
    Path,
    /// Explicitly supplied archive URL.
    Url,
    /// Source URL recovered from the target’s metadata.
    MetadataUrl,
    /// GitHub repository revision archive.
    GithubArchive,
    /// Named attachment on a GitHub release.
    GithubReleaseAsset,
}
/// Physical form of the source before copying into the builder.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SourceContent {
    /// Compressed or uncompressed source archive.
    Archive,
    /// Local source tree.
    Directory,
}
/// Source location, immutable revision and original byte observations.
#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VerificationSourceEvidence {
    /// How the source was requested.
    pub kind: SourceKind,
    /// Archive bytes or directory tree.
    pub content: SourceContent,
    /// Starting location after redaction.
    pub requested_locator: Option<String>,
    /// Final location after redirects and provider resolution.
    pub resolved_locator: Option<String>,
    /// Revision requested by the caller.
    pub requested_revision: Option<String>,
    /// Concrete revision selected by the provider.
    pub resolved_revision: Option<String>,
    /// Detected archive encoding when applicable.
    pub format: Option<VerificationArchiveFormat>,
    /// Content type reported by the provider.
    pub content_type: Option<String>,
    /// Source size in bytes when available.
    pub size: Option<usize>,
    /// SHA-256 digest of source content where measured.
    pub sha256: Option<String>,
    /// Retrieval decision and checks for this source.
    pub policy: Option<PolicyDecision>,
}
/// Evidence of the metadata-selection step.
#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VerificationMetadataEvidence {
    /// Number of decoded nonempty metadata sections.
    pub section_count: usize,
    /// Original index of the section used for recipe interpretation.
    pub selected_section: Option<usize>,
    /// Ordered entries retained for inspection after locator redaction.
    pub entries: Vec<ContractMetadataEntry>,
    /// Origin of the metadata used at this stage.
    pub source: String,
}
/// Authority for the command and options used to rebuild the target.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RecipeProvenance {
    /// Recipe selected from the target’s embedded SEP-58 declarations.
    OnChainSep58Metadata,
    /// Recipe provided independently by the verifier’s caller.
    CallerSupplied,
}
/// Evaluated build instructions and decisions about whether to execute them.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VerificationRecipeEvidence {
    /// Origin of the selected recipe.
    pub provenance: RecipeProvenance,
    /// Normalized recipe with source credentials removed from evidence.
    #[serde(flatten)]
    pub recipe: ContractBuildRecipe,
    /// Ordered command acceptance checks.
    pub command_policy: PolicyDecision,
    /// Checks of individual options and their command context.
    pub option_policy: PolicyDecision,
}

/// Image configuration projected without environment variable values.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImageDetailsEvidence {
    /// Inspected image with its environment removed.
    #[serde(flatten)]
    pub image: ContainerImageDetails,
    /// Environment names retained for reproducibility diagnostics.
    pub environment_variable_names: Vec<String>,
}
/// Copy image details and retain only the names of its environment variables.
pub fn image_details_for_evidence(details: &ContainerImageDetails) -> ImageDetailsEvidence {
    let mut image = details.clone();
    let environment_variable_names = image
        .environment
        .drain(..)
        .map(|entry| {
            let name = entry.split('=').next().unwrap();
            if name.is_empty() {
                "<unnamed>".into()
            } else {
                name.into()
            }
        })
        .collect();
    ImageDetailsEvidence {
        image,
        environment_variable_names,
    }
}
/// OCI inspection result and associated policy checks.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerificationImageEvidence {
    /// Resolved image configuration and referrers.
    pub details: ImageDetailsEvidence,
    /// Decision permitting or rejecting the selected builder.
    pub policy: PolicyDecision,
}
/// Stable identity of a candidate or selected Wasm artifact.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerificationArtifactEvidence {
    /// Path relative to the build workspace.
    pub path: String,
    /// Artifact size in bytes.
    pub size: usize,
    /// SHA-256 digest of the artifact.
    pub sha256: String,
}
/// Evidence retained for each eligible build output.
pub type BuildArtifactCandidateEvidence = VerificationArtifactEvidence;
/// Isolation and resource controls actually supported by the runner.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BuildRunnerCapabilities {
    /// Ability to disable network access during execution.
    pub network_isolation: bool,
    /// Ability to make the container root filesystem read-only.
    pub read_only_root_filesystem: bool,
    /// Ability to enforce a CPU quota.
    pub cpu_limit: bool,
    /// Ability to cap memory usage.
    pub memory_limit: bool,
    /// Ability to limit processes.
    pub pid_limit: bool,
    /// Ability to terminate a build that exceeds its deadline.
    pub timeout: bool,
    /// Whether a hard disk quota can be guaranteed independently of archive bounds.
    pub hard_disk_limit: bool,
}
/// Record of the actual command, runner, limits and eligible output identities.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VerificationExecutionEvidence {
    /// Build image reference.
    pub image: String,
    /// Arguments passed to the image entrypoint in their original order.
    pub arguments: Vec<String>,
    /// Rust toolchain selected for compilation.
    pub rustup_toolchain: String,
    /// Whether the execution environment allowed network access.
    pub network_enabled: bool,
    /// Configured resource and capture limits.
    pub limits: BuildVerificationLimits,
    /// Runner name and version.
    pub runner: VersionInfo,
    /// Isolation guarantees reported by the runner.
    pub capabilities: BuildRunnerCapabilities,
    /// Digest of the image used at execution time.
    pub runtime_image_digest: String,
    /// Build process exit code.
    pub exit_code: i32,
    /// Elapsed build time in milliseconds.
    pub duration_ms: u64,
    /// Bounded standard output.
    pub stdout: String,
    /// Bounded standard error.
    pub stderr: String,
    /// Eligible Wasm outputs observed after the build.
    pub candidates: Vec<BuildArtifactCandidateEvidence>,
}
/// Direct byte comparison and operand lengths.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WasmComparison {
    /// Whether both length and every byte agree.
    pub equal: bool,
    /// Size of the original module in bytes.
    pub target_length: usize,
    /// Size of the rebuilt module in bytes.
    pub rebuilt_length: usize,
}
/// Evidence fields supplied incrementally by the pipeline stages.
#[skip_serializing_none]
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VerificationEvidencePatch {
    /// Recipe authority known at this point in the run.
    pub recipe_provenance: Option<RecipeProvenance>,
    /// Network configuration used for the lookup.
    pub network: Option<VerificationNetworkEvidence>,
    /// Identity of the target executable.
    pub target: Option<VerificationTargetEvidence>,
    /// Selected contract metadata.
    pub metadata: Option<VerificationMetadataEvidence>,
    /// Normalized recipe and policy evaluation.
    pub recipe: Option<VerificationRecipeEvidence>,
    /// Source and digest observations.
    pub source: Option<VerificationSourceEvidence>,
    /// Resolved OCI image and authorization.
    pub image: Option<VerificationImageEvidence>,
    /// Execution settings, logs and outputs.
    pub execution: Option<VerificationExecutionEvidence>,
    /// Selected candidate’s identity.
    pub artifact: Option<VerificationArtifactEvidence>,
    /// Result of comparing the two Wasm modules.
    pub comparison: Option<WasmComparison>,
}

/// Portable record of a complete or partially evaluated verification run.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ContractBuildVerificationEvidence {
    /// Verifier package that produced this report.
    pub package: VersionInfo,
    /// Selected verification mode.
    pub mode: ContractBuildVerificationMode,
    /// Time at which verification was observed.
    pub observed_at: String,
    /// Stage-specific findings accumulated so far.
    #[serde(flatten)]
    pub facts: VerificationEvidencePatch,
    /// Retained structured log events in order.
    pub logs: Vec<VerificationLogEvent>,
}
impl std::ops::Deref for ContractBuildVerificationEvidence {
    type Target = VerificationEvidencePatch;
    fn deref(&self) -> &Self::Target {
        &self.facts
    }
}
/// Create a deterministic seed. Recording the wall clock belongs to the caller.
pub fn create_verification_evidence(
    mode: ContractBuildVerificationMode,
    observed_at: impl Into<String>,
) -> ContractBuildVerificationEvidence {
    ContractBuildVerificationEvidence {
        package: VersionInfo {
            name: env!("CARGO_PKG_NAME").into(),
            version: BUILD_VERIFICATION_PACKAGE_VERSION.into(),
        },
        mode,
        observed_at: observed_at.into(),
        facts: Default::default(),
        logs: vec![],
    }
}
/// Keep the original evidence available to observers of earlier stages.
pub fn accumulate_verification_evidence(
    input: &ContractBuildVerificationEvidence,
    patch: VerificationEvidencePatch,
) -> ContractBuildVerificationEvidence {
    let mut next = input.clone();
    let facts = &mut next.facts;
    facts.recipe_provenance = patch.recipe_provenance.or(facts.recipe_provenance);
    facts.network = patch.network.or(facts.network.take());
    facts.target = patch.target.or(facts.target.take());
    facts.metadata = patch.metadata.or(facts.metadata.take());
    facts.recipe = patch.recipe.or(facts.recipe.take());
    facts.source = patch.source.or(facts.source.take());
    facts.image = patch.image.or(facts.image.take());
    facts.execution = patch.execution.or(facts.execution.take());
    facts.artifact = patch.artifact.or(facts.artifact.take());
    facts.comparison = patch.comparison.or(facts.comparison.take());
    next
}
/// Return a copy of the evidence with the supplied final log sequence.
pub fn attach_verification_logs(
    input: &ContractBuildVerificationEvidence,
    logs: &[VerificationLogEvent],
) -> ContractBuildVerificationEvidence {
    ContractBuildVerificationEvidence {
        logs: logs.to_vec(),
        ..input.clone()
    }
}
pub use attach_verification_logs as finalize_verification_evidence;
