use super::*;
/// Typed verification stage input paired with its shared adapters.
#[derive(Clone)]
pub struct VerificationProcessInput<T> {
    /// Runtime adapters for this process.
    pub dependencies: Arc<BuildVerificationPipelineDependencies>,
    /// Incoming request or accumulated verification state.
    pub state: T,
}
impl<T> VerificationProcessInput<T> {
    /// Pair the preceding state with its execution dependencies.
    pub fn new(dependencies: Arc<BuildVerificationPipelineDependencies>, state: T) -> Self {
        Self {
            dependencies,
            state,
        }
    }
}
/// Shared caller request for the first process.
pub type ResolveVerificationTargetInput =
    VerificationProcessInput<Arc<ContractBuildVerificationInput>>;
/// Resolved contract bytes and the request that selected them.
#[derive(Clone, Debug)]
pub struct VerificationTargetData {
    /// Original strict or out-of-band verification request.
    pub request: Arc<ContractBuildVerificationInput>,
    /// Target module bytes used for metadata parsing and comparison.
    pub wasm: Arc<[u8]>,
    /// Hex SHA-256 of the resolved target.
    pub wasm_hash: String,
}
/// Target data or a terminal outcome propagated through later stages.
pub type ResolveVerificationTargetOutput = VerificationState<VerificationTargetData>;

// Keep prior data accessible without flattening or copying large archives.
macro_rules! stage {
    (
        $input:ident, $output:ident, $data:ident, $old:ty, {
            $(#[doc = $doc:literal] $field:ident: $ty:ty),+ $(,)?
        }
    ) => {
        #[doc = concat!("Preceding `", stringify!($old), "` and adapters for the next verification process.")]
        pub type $input = VerificationProcessInput<VerificationState<$old>>;

        #[doc = concat!("Evidence and data added to `", stringify!($old), "` by this stage.")]
        #[derive(Clone, Debug)]
        pub struct $data {
            /// Shared preceding state, available through dereferencing.
            pub prior: Arc<$old>,
            $(
                #[doc = $doc]
                pub $field: $ty,
            )+
        }
        impl Deref for $data {
            type Target = $old;
            fn deref(&self) -> &Self::Target {
                &self.prior
            }
        }
        #[doc = concat!("Accumulated `", stringify!($data), "` or an earlier terminal result.")]
        pub type $output = VerificationState<$data>;
    };
}
stage!(ParseContractMetadataInput, ParseContractMetadataOutput, ParsedMetadata, VerificationTargetData, {
    /// Parsed metadata sections from the verification target.
    metadata: ExtractedContractMetadata,
});
stage!(ValidateBuildRecipeInput, ValidateBuildRecipeOutput, ValidatedRecipe, ParsedMetadata, {
    /// Build command and options accepted by policy.
    recipe: ContractBuildRecipe,
});
stage!(ResolveSourceArchiveInput, ResolveSourceArchiveOutput, ResolvedSource, ValidatedRecipe, {
    /// Downloaded archive or local source and its provenance.
    source: ResolvedVerificationSource,
});
stage!(ResolveBuildImageInput, ResolveBuildImageOutput, ResolvedBuildImage, ResolvedSource, {
    /// Manifest and origin of the approved image.
    image: Arc<ContainerImageDetails>,
    /// Image policy result for the selected builder.
    image_policy: PolicyDecision,
    /// Toolchain selected for Rustup inside the builder.
    rustup_toolchain: String,
});
stage!(ExecuteContractBuildInput, ExecuteContractBuildOutput, ExecutedBuild, ResolvedBuildImage, {
    /// Arguments passed to the approved builder.
    build_arguments: Vec<String>,
    /// Status, output and runtime identity reported by the build runner.
    execution: Arc<ContractBuildRunnerOutput>,
    /// New or changed Wasm modules collected before removing the workspace.
    candidates: Arc<[BuildArtifactCandidate]>,
});
stage!(SelectBuildArtifactInput, SelectBuildArtifactOutput, SelectedBuildArtifact, ExecutedBuild, {
    /// Unique module chosen for comparison with the target bytes.
    artifact: BuildArtifactCandidate,
});
/// Selected build product ready for the final comparison.
pub type CompareContractWasmInput = VerificationProcessInput<SelectBuildArtifactOutput>;
/// Completed evidence and verification status.
pub type CompareContractWasmOutput = ContractBuildVerificationResult;
