use super::*;
use async_trait::async_trait;
use std::sync::Arc;
use tempfile::TempDir;
use zeroize::Zeroizing;

/// Allocate and reclaim a disposable build root for each execution.
#[async_trait]
pub trait ContractBuildWorkspace: Send + Sync {
    /// Create a new, empty workspace and return its ownership guard.
    async fn make_temp_dir(&self) -> Result<TempDir>;
    /// Release the workspace and report any cleanup error.
    async fn remove(&self, dir: TempDir) -> Result<()>;
}
/// Uses the system temporary directory for each build.
#[derive(Default)]
pub struct SystemBuildWorkspace;
#[async_trait]
impl ContractBuildWorkspace for SystemBuildWorkspace {
    async fn make_temp_dir(&self) -> Result<TempDir> {
        blocking(BLDV_064, || {
            tempfile::Builder::new()
                .prefix("colibri-build-verification-")
                .tempdir()
                .map_err(workspace_io)
        })
        .await
    }
    async fn remove(&self, dir: TempDir) -> Result<()> {
        blocking(BLDV_086, move || dir.close().map_err(workspace_io)).await
    }
}
fn workspace_io(e: std::io::Error) -> ColibriError {
    ColibriError::from_error(e)
}

/// Limits, logging and time source shared by all stages.
#[derive(Clone)]
pub struct VerificationProcessRuntime {
    /// Budgets for downloads, extraction, execution and evidence.
    pub limits: BuildVerificationLimits,
    /// Destination and failure policy for progress events.
    pub logging: VerificationLogging,
    /// Clock used to timestamp evidence.
    pub now: VerificationClock,
}
impl Default for VerificationProcessRuntime {
    fn default() -> Self {
        Self {
            limits: Default::default(),
            logging: Default::default(),
            now: Arc::new(verification_timestamp),
        }
    }
}
/// Fully resolved adapters and policies for a Convee verification pipeline.
#[derive(Clone)]
pub struct BuildVerificationPipelineDependencies {
    /// Retrieve the target Wasm and its origin information.
    pub target_resolver: Arc<dyn VerificationTargetResolver>,
    /// Locate and load the requested source.
    pub source_provider: Arc<dyn VerificationSourceProvider>,
    /// Resolve the requested builder to a specific image.
    pub image_resolver: Arc<dyn ContainerImageResolver>,
    /// Decide whether the command, options, image and source are allowed.
    pub policy: VerificationPolicy,
    /// Populate the workspace with the resolved source tree.
    pub archive_extractor: Arc<dyn VerificationArchiveExtractor>,
    /// Execute the approved builder in the prepared workspace.
    pub runner: Arc<dyn ContractBuildRunner>,
    /// Identify Wasm artifacts that changed during the build.
    pub artifact_collector: Arc<dyn BuildArtifactCollector>,
    /// Explicit permission for the build container to use the network.
    pub allow_build_network: bool,
    /// Description of the RPC network for the verification record.
    pub network_evidence: Option<VerificationNetworkEvidence>,
    /// Owner of per-run temporary directories.
    pub workspace: Arc<dyn ContractBuildWorkspace>,
    /// Runtime settings shared across the process chain.
    pub runtime: VerificationProcessRuntime,
}
/// Inputs needed to construct a verification pipeline.
pub type CreateBuildVerificationPipelineArgs = BuildVerificationPipelineDependencies;
/// Configure network access, policy and optional replacements for the default adapters.
#[derive(Clone, Default)]
pub struct ContractBuildVerifierOptions {
    /// Ordered hooks to register on the pipeline and individual steps.
    pub plugins: Vec<Arc<dyn BuildVerificationPipelinePlugin>>,
    /// RPC configuration for deployed targets, optional for supplied Wasm.
    pub network: Option<VerificationNetwork>,
    /// Override how a target becomes a module and associated evidence.
    pub target_resolver: Option<Arc<dyn VerificationTargetResolver>>,
    /// Replace local, HTTP and GitHub source resolution.
    pub source_provider: Option<Arc<dyn VerificationSourceProvider>>,
    /// Override container manifest lookup.
    pub image_resolver: Option<Arc<dyn ContainerImageResolver>>,
    /// Replace bounded source extraction.
    pub archive_extractor: Option<Arc<dyn VerificationArchiveExtractor>>,
    /// Replace pre-build snapshots and post-build artifact discovery.
    pub artifact_collector: Option<Arc<dyn BuildArtifactCollector>>,
    /// Supply a custom execution backend.
    pub runner: Option<Arc<dyn ContractBuildRunner>>,
    /// Command, option, source and image rules.
    pub policy: VerificationPolicy,
    /// Opt the build process into network access, disabled by default.
    pub allow_build_network: bool,
    /// Resource budgets, which must be positive.
    pub limits: BuildVerificationLimits,
    /// Receive structured progress events.
    pub logger: Option<Arc<dyn VerificationLogger>>,
    /// Fail verification when the logger fails.
    pub strict_logger: bool,
    /// Optional credential for the default provider's GitHub requests.
    pub github_token: Option<Zeroizing<String>>,
    /// Caller-supplied headers for URL sources.
    pub url_headers: SourceHeaders,
    /// Container settings used by the default Docker runner.
    pub docker: DockerBuildRunnerConfig,
    /// Replace the HTTP transport for the built-in remote resolvers.
    pub transport: Option<Arc<dyn SourceHttpTransport>>,
    /// Replace host resolution used to validate outbound destinations.
    pub address_resolver: Option<Arc<dyn SourceAddressResolver>>,
    /// Override temporary workspace allocation and cleanup.
    pub workspace: Option<Arc<dyn ContractBuildWorkspace>>,
    /// Override UTC timestamps, for example when recording deterministic evidence.
    pub now: Option<VerificationClock>,
}
/// Check resource bounds, including log and redirect limits, before building adapters.
pub fn normalize_build_verification_limits(
    limits: BuildVerificationLimits,
) -> Result<BuildVerificationLimits> {
    limits.validate()?;
    if [
        limits.max_log_bytes,
        limits.max_log_events,
        limits.max_redirects,
    ]
    .contains(&0)
    {
        return Err(BLDV_000.error("All verifier limits must be positive"));
    }
    Ok(limits)
}
/// Fill missing adapters and validate settings for the selected backends.
pub fn create_default_build_verification_dependencies(
    options: ContractBuildVerifierOptions,
) -> Result<BuildVerificationPipelineDependencies> {
    let limits = normalize_build_verification_limits(options.limits)?;
    let network = options
        .network
        .map(normalize_verification_network)
        .transpose()?;
    let now = options
        .now
        .unwrap_or_else(|| Arc::new(verification_timestamp));
    let target = DefaultVerificationTargetResolver::new(network.clone()).with_clock(now.clone());
    let client = PinnedHttpClient {
        policy: options.policy.source.clone(),
        transport: options
            .transport
            .unwrap_or_else(|| Arc::new(PinnedAddressHttpTransport)),
        address_resolver: options
            .address_resolver
            .unwrap_or_else(|| Arc::new(SystemSourceAddressResolver)),
    };
    let source = DefaultVerificationSourceProvider {
        client: client.clone(),
        url_headers: options.url_headers,
        github_token: options.github_token,
    };
    let image = OciContainerImageResolver {
        client,
        download_timeout_ms: limits.download_timeout_ms,
        max_redirects: limits.max_redirects,
        ..Default::default()
    };
    let runner = match options.runner {
        Some(runner) => runner,
        None => Arc::new(DockerBuildRunner::new(options.docker)?),
    };
    Ok(BuildVerificationPipelineDependencies {
        target_resolver: options.target_resolver.unwrap_or_else(|| Arc::new(target)),
        source_provider: options.source_provider.unwrap_or_else(|| Arc::new(source)),
        image_resolver: options.image_resolver.unwrap_or_else(|| Arc::new(image)),
        archive_extractor: options
            .archive_extractor
            .unwrap_or_else(|| Arc::new(DefaultVerificationArchiveExtractor)),
        artifact_collector: options
            .artifact_collector
            .unwrap_or_else(|| Arc::new(DefaultBuildArtifactCollector)),
        runner,
        policy: options.policy,
        allow_build_network: options.allow_build_network,
        network_evidence: network.map(|normalized| normalized.evidence),
        workspace: options
            .workspace
            .unwrap_or_else(|| Arc::new(SystemBuildWorkspace)),
        runtime: VerificationProcessRuntime {
            limits,
            logging: VerificationLogging {
                logger: options.logger,
                strict: options.strict_logger,
            },
            now,
        },
    })
}
#[cfg(test)]
#[path = "../tests/unit/dependencies.rs"]
mod tests;
