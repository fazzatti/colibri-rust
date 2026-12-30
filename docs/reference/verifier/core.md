# stellar_colibri_verify::core

[API reference](../README.md) · [Choose a target and a verification recipe](../../guides/verification.md)

Pure recipe, metadata, policy, evidence and comparison operations.

## Modules

| Module | Purpose |
| --- | --- |
| [`policy`](core-policy.md) | Replaceable acceptance checks for commands, options, images and downloads. |

## On this page

**Type alias** [`BuildArtifactCandidateEvidence`](#type-alias-buildartifactcandidateevidence)

**Struct** [`BuildRunnerCapabilities`](#struct-buildrunnercapabilities) · [`BuildVerificationLimits`](#struct-buildverificationlimits) · [`ContractBuildRecipe`](#struct-contractbuildrecipe) · [`ContractBuildVerificationEvidence`](#struct-contractbuildverificationevidence) · [`ContractMetadataEntry`](#struct-contractmetadataentry) · [`ContractMetadataSection`](#struct-contractmetadatasection) · [`ExtractedContractMetadata`](#struct-extractedcontractmetadata) · [`ImageDetailsEvidence`](#struct-imagedetailsevidence) · [`OutOfBandBuildRecipe`](#struct-outofbandbuildrecipe) · [`TagEvidence`](#struct-tagevidence) · [`VerificationArtifactEvidence`](#struct-verificationartifactevidence) · [`VerificationEvidencePatch`](#struct-verificationevidencepatch) · [`VerificationExecutionEvidence`](#struct-verificationexecutionevidence) · [`VerificationExternalReferenceEvidence`](#struct-verificationexternalreferenceevidence) · [`VerificationImageEvidence`](#struct-verificationimageevidence) · [`VerificationLedgerObservationEvidence`](#struct-verificationledgerobservationevidence) · [`VerificationLogEvent`](#struct-verificationlogevent) · [`VerificationMetadataEvidence`](#struct-verificationmetadataevidence) · [`VerificationNetworkEvidence`](#struct-verificationnetworkevidence) · [`VerificationRecipeEvidence`](#struct-verificationrecipeevidence) · [`VerificationSourceEvidence`](#struct-verificationsourceevidence) · [`VerificationTargetEvidence`](#struct-verificationtargetevidence) · [`VersionInfo`](#struct-versioninfo) · [`WasmComparison`](#struct-wasmcomparison)

**Enum** [`BuildVerificationStage`](#enum-buildverificationstage) · [`ContractBuildVerificationInput`](#enum-contractbuildverificationinput) · [`ContractBuildVerificationMode`](#enum-contractbuildverificationmode) · [`ContractBuildVerificationResult`](#enum-contractbuildverificationresult) · [`GitHubArchiveFormat`](#enum-githubarchiveformat) · [`Level`](#enum-level) · [`NetworkInput`](#enum-networkinput) · [`NotApplicableReason`](#enum-notapplicablereason) · [`RecipeProvenance`](#enum-recipeprovenance) · [`SourceContent`](#enum-sourcecontent) · [`SourceKind`](#enum-sourcekind) · [`TargetKind`](#enum-targetkind) · [`VerificationArchiveFormat`](#enum-verificationarchiveformat) · [`VerificationSource`](#enum-verificationsource) · [`VerificationState`](#enum-verificationstate) · [`VerificationStatus`](#enum-verificationstatus) · [`VerificationTarget`](#enum-verificationtarget)

**Function** [`accumulate_verification_evidence`](#function-accumulate_verification_evidence) · [`attach_build_verification_error_context`](#function-attach_build_verification_error_context) · [`attach_verification_logs`](#function-attach_verification_logs) · [`compare_wasm_bytes`](#function-compare_wasm_bytes) · [`create_contract_build_arguments`](#function-create_contract_build_arguments) · [`create_verification_evidence`](#function-create_verification_evidence) · [`extract_contract_metadata`](#function-extract_contract_metadata) · [`extract_contract_metadata_sections`](#function-extract_contract_metadata_sections) · [`has_sep58_metadata`](#function-has_sep58_metadata) · [`image_details_for_evidence`](#function-image_details_for_evidence) · [`is_complete_verification_state`](#function-is_complete_verification_state) · [`is_contract_build_verification_input`](#function-is_contract_build_verification_input) · [`is_credential_bearing_name`](#function-is_credential_bearing_name) · [`metadata_entries_for_evidence`](#function-metadata_entries_for_evidence) · [`parse_out_of_band_recipe`](#function-parse_out_of_band_recipe) · [`parse_sep58_recipe`](#function-parse_sep58_recipe) · [`redact_contract_build_verification_input`](#function-redact_contract_build_verification_input) · [`redact_url_credentials`](#function-redact_url_credentials) · [`sha256_hex`](#function-sha256_hex) · [`verification_error_codes`](#function-verification_error_codes)

**Constant** [`BUILD_VERIFICATION_PACKAGE_VERSION`](#constant-build_verification_package_version) · [`DEFAULT_BUILD_VERIFICATION_LIMITS`](#constant-default_build_verification_limits)

## Re-exports

| Also available here | Definition |
| --- | --- |
| `BuildCommandPolicy` | [`stellar_colibri_verify::core::policy::BuildCommandPolicy`](core-policy.md#trait-buildcommandpolicy) |
| `BuildOptionPolicy` | [`stellar_colibri_verify::core::policy::BuildOptionPolicy`](core-policy.md#trait-buildoptionpolicy) |
| `ContainerImageDetails` | [`stellar_colibri_verify::core::policy::ContainerImageDetails`](core-policy.md#struct-containerimagedetails) |
| `ContainerImagePolicy` | [`stellar_colibri_verify::core::policy::ContainerImagePolicy`](core-policy.md#trait-containerimagepolicy) |
| `ContainerImageProvenance` | [`stellar_colibri_verify::core::policy::ContainerImageProvenance`](core-policy.md#struct-containerimageprovenance) |
| `ContainerImageReference` | [`stellar_colibri_verify::core::policy::ContainerImageReference`](core-policy.md#struct-containerimagereference) |
| `ContainerImageReferrer` | [`stellar_colibri_verify::core::policy::ContainerImageReferrer`](core-policy.md#struct-containerimagereferrer) |
| `ContainerImageSbom` | [`stellar_colibri_verify::core::policy::ContainerImageSbom`](core-policy.md#struct-containerimagesbom) |
| `create_default_verification_policy` | [`stellar_colibri_verify::core::policy::create_default_verification_policy`](core-policy.md#function-create_default_verification_policy) |
| `DEFAULT_BUILD_COMMAND_POLICY_ID` | [`stellar_colibri_verify::core::policy::DEFAULT_BUILD_COMMAND_POLICY_ID`](core-policy.md#constant-default_build_command_policy_id) |
| `DEFAULT_BUILD_OPTION_POLICY_ID` | [`stellar_colibri_verify::core::policy::DEFAULT_BUILD_OPTION_POLICY_ID`](core-policy.md#constant-default_build_option_policy_id) |
| `DEFAULT_SOURCE_RETRIEVAL_POLICY_ID` | [`stellar_colibri_verify::core::policy::DEFAULT_SOURCE_RETRIEVAL_POLICY_ID`](core-policy.md#constant-default_source_retrieval_policy_id) |
| `DefaultBuildCommandPolicy` | [`stellar_colibri_verify::core::policy::DefaultBuildCommandPolicy`](core-policy.md#struct-defaultbuildcommandpolicy) |
| `DefaultBuildOptionPolicy` | [`stellar_colibri_verify::core::policy::DefaultBuildOptionPolicy`](core-policy.md#struct-defaultbuildoptionpolicy) |
| `DefaultSourceRetrievalPolicy` | [`stellar_colibri_verify::core::policy::DefaultSourceRetrievalPolicy`](core-policy.md#struct-defaultsourceretrievalpolicy) |
| `DefaultSourceRetrievalPolicyOptions` | [`stellar_colibri_verify::core::policy::DefaultSourceRetrievalPolicyOptions`](core-policy.md#type-alias-defaultsourceretrievalpolicyoptions) |
| `finalize_verification_evidence` | [`stellar_colibri_verify::core::attach_verification_logs`](#function-attach_verification_logs) |
| `OFFICIAL_STELLAR_IMAGE_POLICY_ID` | [`stellar_colibri_verify::core::policy::OFFICIAL_STELLAR_IMAGE_POLICY_ID`](core-policy.md#constant-official_stellar_image_policy_id) |
| `OfficialStellarImagePolicy` | [`stellar_colibri_verify::core::policy::OfficialStellarImagePolicy`](core-policy.md#struct-officialstellarimagepolicy) |
| `OfficialStellarImagePolicyOptions` | [`stellar_colibri_verify::core::policy::OfficialStellarImagePolicyOptions`](core-policy.md#type-alias-officialstellarimagepolicyoptions) |
| `parse_container_image_reference` | [`stellar_colibri_verify::core::policy::parse_container_image_reference`](core-policy.md#function-parse_container_image_reference) |
| `PolicyCheck` | [`stellar_colibri_verify::core::policy::PolicyCheck`](core-policy.md#struct-policycheck) |
| `PolicyDecision` | [`stellar_colibri_verify::core::policy::PolicyDecision`](core-policy.md#struct-policydecision) |
| `SourceRetrievalFacts` | [`stellar_colibri_verify::core::policy::SourceRetrievalFacts`](core-policy.md#struct-sourceretrievalfacts) |
| `SourceRetrievalPolicy` | [`stellar_colibri_verify::core::policy::SourceRetrievalPolicy`](core-policy.md#trait-sourceretrievalpolicy) |
| `VerificationPolicy` | [`stellar_colibri_verify::core::policy::VerificationPolicy`](core-policy.md#struct-verificationpolicy) |

## Function accumulate_verification_evidence

Keep the original evidence available to observers of earlier stages.

`pub fn accumulate_verification_evidence(input: &ContractBuildVerificationEvidence, patch: VerificationEvidencePatch) -> ContractBuildVerificationEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L425)

## Function attach_build_verification_error_context

Merge diagnostic evidence without discarding a provider's data or the original error chain. Only redacted inputs are retained here.

`pub fn attach_build_verification_error_context(error: ColibriError, input: Option<&ContractBuildVerificationInput>, evidence: Option<&ContractBuildVerificationEvidence>, logs: Option<&[VerificationLogEvent]>) -> ColibriError` · [Source](../../../stellar-colibri-verify/src/core/report.rs#L106)

## Function attach_verification_logs

Return a copy of the evidence with the supplied final log sequence.

`pub fn attach_verification_logs(input: &ContractBuildVerificationEvidence, logs: &[VerificationLogEvent]) -> ContractBuildVerificationEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L444)

## Constant BUILD_VERIFICATION_PACKAGE_VERSION

Verifier package version embedded in evidence.

`pub const BUILD_VERIFICATION_PACKAGE_VERSION: &str = "1.1.0";` · [Source](../../../stellar-colibri-verify/src/core/mod.rs#L25)

## Type alias BuildArtifactCandidateEvidence

Evidence retained for each eligible build output.

`pub type BuildArtifactCandidateEvidence = VerificationArtifactEvidence;` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L297)

## Struct BuildRunnerCapabilities

Isolation and resource controls actually supported by the runner.

`pub struct BuildRunnerCapabilities` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L301)

[Default implementation](../../../stellar-colibri-verify/src/core/evidence.rs#L299).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`network_isolation: bool`](../../../stellar-colibri-verify/src/core/evidence.rs#L303) | `false` | Ability to disable network access during execution. |
| [`read_only_root_filesystem: bool`](../../../stellar-colibri-verify/src/core/evidence.rs#L305) | `false` | Ability to make the container root filesystem read-only. |
| [`cpu_limit: bool`](../../../stellar-colibri-verify/src/core/evidence.rs#L307) | `false` | Ability to enforce a CPU quota. |
| [`memory_limit: bool`](../../../stellar-colibri-verify/src/core/evidence.rs#L309) | `false` | Ability to cap memory usage. |
| [`pid_limit: bool`](../../../stellar-colibri-verify/src/core/evidence.rs#L311) | `false` | Ability to limit processes. |
| [`timeout: bool`](../../../stellar-colibri-verify/src/core/evidence.rs#L313) | `false` | Ability to terminate a build that exceeds its deadline. |
| [`hard_disk_limit: bool`](../../../stellar-colibri-verify/src/core/evidence.rs#L315) | `false` | Whether a hard disk quota can be guaranteed independently of archive bounds. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L299) | Write the value through a Serde serializer. |

## Struct BuildVerificationLimits

Byte, entry and runtime budgets. Applied both before and during streaming.

`pub struct BuildVerificationLimits` · [Source](../../../stellar-colibri-verify/src/core/limits.rs#L6)

[Default implementation](../../../stellar-colibri-verify/src/core/limits.rs#L53) selects `DEFAULT_BUILD_VERIFICATION_LIMITS`.

| Public field | Behavior |
| --- | --- |
| [`max_archive_bytes: usize`](../../../stellar-colibri-verify/src/core/limits.rs#L8) | Maximum input archive size before decompression. |
| [`max_extracted_bytes: usize`](../../../stellar-colibri-verify/src/core/limits.rs#L10) | Maximum cumulative size of expanded source files. |
| [`max_file_bytes: usize`](../../../stellar-colibri-verify/src/core/limits.rs#L12) | Maximum allowed size of any individual source file. |
| [`max_artifact_bytes: usize`](../../../stellar-colibri-verify/src/core/limits.rs#L14) | Maximum Wasm candidate size in bytes. |
| [`max_files: usize`](../../../stellar-colibri-verify/src/core/limits.rs#L16) | Maximum number of entries in a source tree or archive. |
| [`max_path_length: usize`](../../../stellar-colibri-verify/src/core/limits.rs#L18) | Maximum accepted relative path length. |
| [`max_log_bytes: usize`](../../../stellar-colibri-verify/src/core/limits.rs#L20) | Upper bound on captured process log bytes. |
| [`max_log_events: usize`](../../../stellar-colibri-verify/src/core/limits.rs#L22) | Maximum retained structured verification log events. |
| [`max_redirects: usize`](../../../stellar-colibri-verify/src/core/limits.rs#L24) | Maximum number of redirects followed per download. |
| [`download_timeout_ms: u64`](../../../stellar-colibri-verify/src/core/limits.rs#L26) | Download deadline in milliseconds. |
| [`timeout_ms: u64`](../../../stellar-colibri-verify/src/core/limits.rs#L28) | Build execution deadline in milliseconds. |
| [`memory_bytes: u64`](../../../stellar-colibri-verify/src/core/limits.rs#L30) | Memory allowance for the build container. |
| [`cpus: u32`](../../../stellar-colibri-verify/src/core/limits.rs#L32) | CPU quota requested from the runner. |
| [`pids: u32`](../../../stellar-colibri-verify/src/core/limits.rs#L34) | Process limit requested from the runner. |

| Method | Behavior |
| --- | --- |
| [`pub fn validate(&self) -> Result<()>`](../../../stellar-colibri-verify/src/core/limits.rs#L72) | Check the source, artifact and execution resource limits. Zero values would allow an unbounded request to reach a container runtime. This lower-level check leaves the redirect and log budgets to the caller. `crate::ContractBuildVerifier` requires those fields to be positive too. Use `crate::normalize_build_verification_limits` to check the full policy. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/limits.rs#L4) | Write the value through a Serde serializer. |

## Enum BuildVerificationStage

Ordered verification stages used to attribute logs and policy evidence.

`pub enum BuildVerificationStage` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L6)

| Variant and payload | Behavior |
| --- | --- |
| [`ResolveVerificationTarget`](../../../stellar-colibri-verify/src/core/evidence.rs#L8) | Obtain the original bytes or conclude that the contract has no applicable code. |
| [`ParseContractMetadata`](../../../stellar-colibri-verify/src/core/evidence.rs#L10) | Inspect metadata sections and select the producer’s build declarations. |
| [`ValidateBuildRecipe`](../../../stellar-colibri-verify/src/core/evidence.rs#L12) | Normalize the recipe and enforce the command and option policies. |
| [`ResolveSourceArchive`](../../../stellar-colibri-verify/src/core/evidence.rs#L14) | Retrieve the source and check any required archive digest. |
| [`ResolveBuildImage`](../../../stellar-colibri-verify/src/core/evidence.rs#L16) | Inspect and authorize the pinned build image. |
| [`ExecuteContractBuild`](../../../stellar-colibri-verify/src/core/evidence.rs#L18) | Run the accepted build within its execution limits. |
| [`SelectBuildArtifact`](../../../stellar-colibri-verify/src/core/evidence.rs#L20) | Choose an eligible artifact from the build outputs. |
| [`CompareContractWasm`](../../../stellar-colibri-verify/src/core/evidence.rs#L22) | Compare the selected artifact to the original bytes. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &BuildVerificationStage) -> Ordering`](../../../stellar-colibri-verify/src/core/evidence.rs#L4) | Compare two values using their total ordering. |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L4) | Write the value through a Serde serializer. |

## Function compare_wasm_bytes

Compare bytes directly, without relying on the equality of their digests.

`pub fn compare_wasm_bytes(target: &[u8], rebuilt: &[u8]) -> bool` · [Source](../../../stellar-colibri-verify/src/core/compare.rs#L2)

## Struct ContractBuildRecipe

Normalized build command and source requirements for policy evaluation.

`pub struct ContractBuildRecipe` · [Source](../../../stellar-colibri-verify/src/core/recipe.rs#L6)

| Public field | Behavior |
| --- | --- |
| [`image: String`](../../../stellar-colibri-verify/src/core/recipe.rs#L8) | Fully qualified digest-pinned build image. |
| [`arguments: Vec<String>`](../../../stellar-colibri-verify/src/core/recipe.rs#L10) | Ordered command arguments. |
| [`options: Vec<String>`](../../../stellar-colibri-verify/src/core/recipe.rs#L12) | Ordered complete build options. |
| [`metadata: Vec<ContractMetadataEntry>`](../../../stellar-colibri-verify/src/core/recipe.rs#L14) | Metadata to pass back to the builder. |
| [`source_uri: Option<String>`](../../../stellar-colibri-verify/src/core/recipe.rs#L16) | Source location from the target metadata when available. |
| [`source_sha256: Option<String>`](../../../stellar-colibri-verify/src/core/recipe.rs#L18) | Required digest of the original archive, optional for caller-supplied recipes. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/recipe.rs#L4) | Write the value through a Serde serializer. |

## Struct ContractBuildVerificationEvidence

Portable record of a complete or partially evaluated verification run.

`pub struct ContractBuildVerificationEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L389)

| Public field | Behavior |
| --- | --- |
| [`package: VersionInfo`](../../../stellar-colibri-verify/src/core/evidence.rs#L391) | Verifier package that produced this report. |
| [`mode: ContractBuildVerificationMode`](../../../stellar-colibri-verify/src/core/evidence.rs#L393) | Selected verification mode. |
| [`observed_at: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L395) | Time at which verification was observed. |
| [`facts: VerificationEvidencePatch`](../../../stellar-colibri-verify/src/core/evidence.rs#L398) | Stage-specific findings accumulated so far. |
| [`logs: Vec<VerificationLogEvent>`](../../../stellar-colibri-verify/src/core/evidence.rs#L400) | Retained structured log events in order. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L387) | Write the value through a Serde serializer. |

**Conversions and other implementations**

- [`impl Deref for ContractBuildVerificationEvidence`](../../../stellar-colibri-verify/src/core/evidence.rs#L402)
- [`impl VerificationEvidenceDocument for ContractBuildVerificationEvidence`](../../../stellar-colibri-verify/src/reporting/writer.rs#L22)

## Enum ContractBuildVerificationInput

A target and its recipe authority, with an optional alternative location for the same source.

`pub enum ContractBuildVerificationInput` · [Source](../../../stellar-colibri-verify/src/core/input.rs#L218)

| Variant and payload | Behavior |
| --- | --- |
| [`StrictSep58 { target: VerificationTarget, source: Option<VerificationSource> }`](../../../stellar-colibri-verify/src/core/input.rs#L220) | Resolve and validate the producer’s SEP-58 recipe. `target` Executable whose bytes must match the rebuild. `source` Optional source override. The metadata digest still applies. |
| [`OutOfBand { target: VerificationTarget, source: VerificationSource, recipe: OutOfBandBuildRecipe }`](../../../stellar-colibri-verify/src/core/input.rs#L227) | Verify using an explicit recipe independent of any embedded build claim. `target` Executable whose bytes must match the rebuild. `source` Required source for the caller-defined build. `recipe` Build instructions supplied by the caller. |

| Method | Behavior |
| --- | --- |
| [`pub fn strict(target: VerificationTarget) -> Self`](../../../stellar-colibri-verify/src/core/input.rs#L238) | Use embedded metadata, including its source locator when present. |
| [`pub fn out_of_band(target: VerificationTarget, source: VerificationSource, recipe: OutOfBandBuildRecipe) -> Self`](../../../stellar-colibri-verify/src/core/input.rs#L245) | Bind an explicit source and recipe to a target. |
| [`pub fn with_source(self, input: VerificationSource) -> Self`](../../../stellar-colibri-verify/src/core/input.rs#L258) | Supply or replace the source location while preserving the verification mode. |
| [`pub fn from_json(value: Value) -> Result<Self>`](../../../stellar-colibri-verify/src/core/input.rs#L267) | Validate and deserialize a portable request, defaulting an omitted mode to strict SEP-58. |
| [`pub fn mode(&self) -> ContractBuildVerificationMode`](../../../stellar-colibri-verify/src/core/input.rs#L277) | Return the selected recipe authority. |
| [`pub fn target(&self) -> &VerificationTarget`](../../../stellar-colibri-verify/src/core/input.rs#L284) | Borrow the target independent of the verification mode. |
| [`pub fn source(&self) -> Option<&VerificationSource>`](../../../stellar-colibri-verify/src/core/input.rs#L290) | Borrow the explicit source if one was provided. |
| [`pub fn redacted(&self) -> Value`](../../../stellar-colibri-verify/src/core/input.rs#L297) | Prepare a request summary for diagnostic evidence, omitting large binary inputs. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/input.rs#L216) | Write the value through a Serde serializer. |

## Enum ContractBuildVerificationMode

Origin of the verification recipe and its trust boundary.

`pub enum ContractBuildVerificationMode` · [Source](../../../stellar-colibri-verify/src/core/input.rs#L8)

| Variant and payload | Behavior |
| --- | --- |
| [`StrictSep58`](../../../stellar-colibri-verify/src/core/input.rs#L10) | Use the recipe embedded in the target Wasm. |
| [`OutOfBand`](../../../stellar-colibri-verify/src/core/input.rs#L12) | Use a separate caller-provided recipe, retaining its provenance on success. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/input.rs#L6) | Write the value through a Serde serializer. |

## Enum ContractBuildVerificationResult

Terminal conclusion with evidence. Operational failures are returned separately as errors.

`pub enum ContractBuildVerificationResult` · [Source](../../../stellar-colibri-verify/src/core/report.rs#L33)

| Variant and payload | Behavior |
| --- | --- |
| [`Verified { evidence: Box<ContractBuildVerificationEvidence> }`](../../../stellar-colibri-verify/src/core/report.rs#L35) | The selected rebuilt module matches the target exactly. `evidence` Complete verification evidence, including the recipe authority. |
| [`Mismatch { evidence: Box<ContractBuildVerificationEvidence> }`](../../../stellar-colibri-verify/src/core/report.rs#L40) | At least one byte or the length differs. `evidence` Complete verification evidence, including the recipe authority. |
| [`NotApplicable { reason: NotApplicableReason, target_wasm_hash: Option<String>, evidence: Box<ContractBuildVerificationEvidence> }`](../../../stellar-colibri-verify/src/core/report.rs#L45) | Verification stopped before a build was applicable. `reason` Why no exact byte comparison was possible. `target_wasm_hash` Observed target hash when an executable was available. `evidence` Evidence accumulated before the early conclusion. |

| Method | Behavior |
| --- | --- |
| [`pub fn status(&self) -> VerificationStatus`](../../../stellar-colibri-verify/src/core/report.rs#L56) | Inspect the outcome without consuming the evidence. |
| [`pub fn evidence(&self) -> &ContractBuildVerificationEvidence`](../../../stellar-colibri-verify/src/core/report.rs#L64) | Borrow the complete evidence accompanying any outcome. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/report.rs#L25) | Write the value through a Serde serializer. |

**Conversions and other implementations**

- [`impl VerificationEvidenceDocument for ContractBuildVerificationResult`](../../../stellar-colibri-verify/src/reporting/writer.rs#L27)

## Struct ContractMetadataEntry

An ordered key and value from an embedded contract metadata section.

`pub struct ContractMetadataEntry` · [Source](../../../stellar-colibri-verify/src/core/metadata.rs#L6)

| Public field | Behavior |
| --- | --- |
| [`key: String`](../../../stellar-colibri-verify/src/core/metadata.rs#L8) | Original metadata key. |
| [`value: String`](../../../stellar-colibri-verify/src/core/metadata.rs#L10) | Raw text supplied by the producer. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self`](../../../stellar-colibri-verify/src/core/metadata.rs#L14) | Construct one metadata item without collapsing duplicate keys. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/metadata.rs#L5) | Write the value through a Serde serializer. |

## Struct ContractMetadataSection

Nonempty embedded metadata section retained for recipe selection.

`pub struct ContractMetadataSection` · [Source](../../../stellar-colibri-verify/src/core/metadata.rs#L25)

| Public field | Behavior |
| --- | --- |
| [`index: usize`](../../../stellar-colibri-verify/src/core/metadata.rs#L27) | Original metadata section index. |
| [`entries: Vec<ContractMetadataEntry>`](../../../stellar-colibri-verify/src/core/metadata.rs#L29) | Ordered contents including duplicate keys. |
| [`contains_cli_version: bool`](../../../stellar-colibri-verify/src/core/metadata.rs#L31) | Whether the section includes a `cliver` entry. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/metadata.rs#L23) | Write the value through a Serde serializer. |

## Function create_contract_build_arguments

Producer-controlled values are individual argv elements. No shell interpolation, tokenization or sorting is performed.

`pub fn create_contract_build_arguments(recipe: &ContractBuildRecipe) -> Vec<String>` · [Source](../../../stellar-colibri-verify/src/core/recipe.rs#L40)

## Function create_verification_evidence

Create a deterministic seed. Recording the wall clock belongs to the caller.

`pub fn create_verification_evidence(mode: ContractBuildVerificationMode, observed_at: impl Into<String>) -> ContractBuildVerificationEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L409)

## Constant DEFAULT_BUILD_VERIFICATION_LIMITS

Standard source, artifact, process and logging limits used for verification.

`pub const DEFAULT_BUILD_VERIFICATION_LIMITS: BuildVerificationLimits;` · [Source](../../../stellar-colibri-verify/src/core/limits.rs#L37)

## Function extract_contract_metadata

Return just the selected section’s entries using the standard selection rule.

`pub fn extract_contract_metadata(wasm: &[u8]) -> Result<Vec<ContractMetadataEntry>>` · [Source](../../../stellar-colibri-verify/src/core/metadata.rs#L81)

## Function extract_contract_metadata_sections

Prefer the first CLI-marked section, falling back to the last non-empty section. Preserve physical indices and the order of repeated metadata.

`pub fn extract_contract_metadata_sections(wasm: &[u8]) -> Result<ExtractedContractMetadata>` · [Source](../../../stellar-colibri-verify/src/core/metadata.rs#L47)

## Struct ExtractedContractMetadata

All nonempty sections plus the specific one chosen for recipe interpretation.

`pub struct ExtractedContractMetadata` · [Source](../../../stellar-colibri-verify/src/core/metadata.rs#L37)

| Public field | Behavior |
| --- | --- |
| [`sections: Vec<ContractMetadataSection>`](../../../stellar-colibri-verify/src/core/metadata.rs#L39) | Sections in encounter order. |
| [`selected_section: Option<usize>`](../../../stellar-colibri-verify/src/core/metadata.rs#L41) | Original index selected by the CLI-version preference rule. |
| [`entries: Vec<ContractMetadataEntry>`](../../../stellar-colibri-verify/src/core/metadata.rs#L43) | Entries of the selected section, empty if none was present. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/metadata.rs#L35) | Write the value through a Serde serializer. |

## Enum GitHubArchiveFormat

Archive format requested from the GitHub repository provider.

`pub enum GitHubArchiveFormat` · [Source](../../../stellar-colibri-verify/src/core/input.rs#L120)

[Default implementation](../../../stellar-colibri-verify/src/core/input.rs#L118) selects `GitHubArchiveFormat::TarGzip`.

| Variant and payload | Behavior |
| --- | --- |
| [`TarGzip`](../../../stellar-colibri-verify/src/core/input.rs#L123) | Download a compressed tar archive. |
| [`Zip`](../../../stellar-colibri-verify/src/core/input.rs#L125) | Download a ZIP archive. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/input.rs#L118) | Write the value through a Serde serializer. |

## Function has_sep58_metadata

Whether any build-related metadata key exists. A partial recipe still requires validation.

`pub fn has_sep58_metadata(entries: &[ContractMetadataEntry]) -> bool` · [Source](../../../stellar-colibri-verify/src/core/recipe.rs#L56)

## Function image_details_for_evidence

Copy image details and retain only the names of its environment variables.

`pub fn image_details_for_evidence(details: &ContainerImageDetails) -> ImageDetailsEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L259)

## Struct ImageDetailsEvidence

Image configuration projected without environment variable values.

`pub struct ImageDetailsEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L251)

| Public field | Behavior |
| --- | --- |
| [`image: ContainerImageDetails`](../../../stellar-colibri-verify/src/core/evidence.rs#L254) | Inspected image with its environment removed. |
| [`environment_variable_names: Vec<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L256) | Environment names retained for reproducibility diagnostics. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L249) | Write the value through a Serde serializer. |

## Function is_complete_verification_state

Test whether an intermediate value is already terminal.

`pub fn is_complete_verification_state<T>(state: &VerificationState<T>) -> bool` · [Source](../../../stellar-colibri-verify/src/core/report.rs#L100)

## Function is_contract_build_verification_input

Check the mode discriminator before deserializing an external request. `from_json` also checks all nested fields and the type of each target.

`pub fn is_contract_build_verification_input(value: &Value) -> bool` · [Source](../../../stellar-colibri-verify/src/core/input.rs#L319)

## Function is_credential_bearing_name

Identify recognized credential-bearing parameter names before retaining a locator.

`pub fn is_credential_bearing_name(name: &str) -> bool` · [Source](../../../stellar-colibri-verify/src/core/redaction.rs#L4)

## Enum Level

Severity of a structured verification log event.

`pub enum Level` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L28)

| Variant and payload | Behavior |
| --- | --- |
| [`Debug`](../../../stellar-colibri-verify/src/core/evidence.rs#L30) | Detailed provider observations. |
| [`Info`](../../../stellar-colibri-verify/src/core/evidence.rs#L32) | Normal progress. |
| [`Warning`](../../../stellar-colibri-verify/src/core/evidence.rs#L34) | Nonfatal issue relevant to the conclusion. |
| [`Error`](../../../stellar-colibri-verify/src/core/evidence.rs#L36) | Failure preventing verification. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L26) | Write the value through a Serde serializer. |

## Function metadata_entries_for_evidence

Remove recognized URL credentials from source metadata before including it in evidence.

`pub fn metadata_entries_for_evidence(entries: &[ContractMetadataEntry]) -> Vec<ContractMetadataEntry>` · [Source](../../../stellar-colibri-verify/src/core/metadata.rs#L86)

## Enum NetworkInput

How the caller specified the network service.

`pub enum NetworkInput` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L67)

| Variant and payload | Behavior |
| --- | --- |
| [`NetworkConfig`](../../../stellar-colibri-verify/src/core/evidence.rs#L69) | SDK network configuration. |
| [`Rpc`](../../../stellar-colibri-verify/src/core/evidence.rs#L71) | Preconfigured RPC adapter. |
| [`RpcUrl`](../../../stellar-colibri-verify/src/core/evidence.rs#L73) | Explicit RPC endpoint. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L65) | Write the value through a Serde serializer. |

## Enum NotApplicableReason

Reason a target cannot be reproduced by this verification path.

`pub enum NotApplicableReason` · [Source](../../../stellar-colibri-verify/src/core/report.rs#L17)

| Variant and payload | Behavior |
| --- | --- |
| [`StellarAssetContract`](../../../stellar-colibri-verify/src/core/report.rs#L19) | Built-in asset contracts have no Wasm artifact. |
| [`MissingSep58Metadata`](../../../stellar-colibri-verify/src/core/report.rs#L21) | No applicable build recipe was found in strict mode. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/report.rs#L15) | Write the value through a Serde serializer. |

## Struct OutOfBandBuildRecipe

Caller-supplied build instructions independent of the embedded contract metadata.

`pub struct OutOfBandBuildRecipe` · [Source](../../../stellar-colibri-verify/src/core/recipe.rs#L25)

[Default implementation](../../../stellar-colibri-verify/src/core/recipe.rs#L23).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`image: String`](../../../stellar-colibri-verify/src/core/recipe.rs#L27) | `""` | Fully qualified image pinned by SHA-256. |
| [`arguments: Option<Vec<String>>`](../../../stellar-colibri-verify/src/core/recipe.rs#L29) | `None` | Optional replacement for the default contract build command. |
| [`options: Option<Vec<String>>`](../../../stellar-colibri-verify/src/core/recipe.rs#L31) | `None` | Complete long-form CLI flags in order. |
| [`metadata: Option<Vec<ContractMetadataEntry>>`](../../../stellar-colibri-verify/src/core/recipe.rs#L33) | `None` | Additional metadata to pass to the build. |
| [`source_sha256: Option<String>`](../../../stellar-colibri-verify/src/core/recipe.rs#L35) | `None` | Optional digest to check against the source bytes. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/recipe.rs#L23) | Write the value through a Serde serializer. |

## Function parse_out_of_band_recipe

Normalize a caller-supplied image, command, flags, metadata and optional source hash.

`pub fn parse_out_of_band_recipe(recipe: &OutOfBandBuildRecipe) -> Result<ContractBuildRecipe>` · [Source](../../../stellar-colibri-verify/src/core/recipe.rs#L192)

## Function parse_sep58_recipe

A contract with no recipe fields is inapplicable. A partial recipe is invalid. Only version metadata regenerated by the toolchain is dropped.

`pub fn parse_sep58_recipe(entries: &[ContractMetadataEntry]) -> Result<Option<ContractBuildRecipe>>` · [Source](../../../stellar-colibri-verify/src/core/recipe.rs#L148)

## Enum RecipeProvenance

Authority for the command and options used to rebuild the target.

`pub enum RecipeProvenance` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L227)

| Variant and payload | Behavior |
| --- | --- |
| [`OnChainSep58Metadata`](../../../stellar-colibri-verify/src/core/evidence.rs#L229) | Recipe selected from the target’s embedded SEP-58 declarations. |
| [`CallerSupplied`](../../../stellar-colibri-verify/src/core/evidence.rs#L231) | Recipe provided independently by the verifier’s caller. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L225) | Write the value through a Serde serializer. |

## Function redact_contract_build_verification_input

Project a verification input using the same redaction rules as the pipeline.

`pub fn redact_contract_build_verification_input(input: &ContractBuildVerificationInput) -> Value` · [Source](../../../stellar-colibri-verify/src/core/input.rs#L330)

## Function redact_url_credentials

Remove userinfo and redact credential-bearing query and fragment names. Leave the original URL entirely out of errors for malformed inputs.

`pub fn redact_url_credentials(value: &str) -> Option<String>` · [Source](../../../stellar-colibri-verify/src/core/redaction.rs#L46)

## Function sha256_hex

Compute the lowercase hexadecimal SHA-256 digest of the supplied bytes.

`pub fn sha256_hex(bytes: &[u8]) -> String` · [Source](../../../stellar-colibri-verify/src/core/mod.rs#L20)

## Enum SourceContent

Physical form of the source before copying into the builder.

`pub enum SourceContent` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L176)

| Variant and payload | Behavior |
| --- | --- |
| [`Archive`](../../../stellar-colibri-verify/src/core/evidence.rs#L178) | Compressed or uncompressed source archive. |
| [`Directory`](../../../stellar-colibri-verify/src/core/evidence.rs#L180) | Local source tree. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L174) | Write the value through a Serde serializer. |

## Enum SourceKind

Origin of the source locator.

`pub enum SourceKind` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L159)

| Variant and payload | Behavior |
| --- | --- |
| [`Archive`](../../../stellar-colibri-verify/src/core/evidence.rs#L161) | Archive supplied in memory. |
| [`Path`](../../../stellar-colibri-verify/src/core/evidence.rs#L163) | Local filesystem path. |
| [`Url`](../../../stellar-colibri-verify/src/core/evidence.rs#L165) | Explicitly supplied archive URL. |
| [`MetadataUrl`](../../../stellar-colibri-verify/src/core/evidence.rs#L167) | Source URL recovered from the target’s metadata. |
| [`GithubArchive`](../../../stellar-colibri-verify/src/core/evidence.rs#L169) | GitHub repository revision archive. |
| [`GithubReleaseAsset`](../../../stellar-colibri-verify/src/core/evidence.rs#L171) | Named attachment on a GitHub release. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L157) | Write the value through a Serde serializer. |

## Struct TagEvidence

Explicitly encoded executable tag preserving its original byte representation.

`pub struct TagEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L101)

| Public field | Behavior |
| --- | --- |
| [`encoding: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L103) | Encoding used for the tag value. |
| [`value: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L105) | Encoded tag bytes. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L100) | Write the value through a Serde serializer. |

## Enum TargetKind

Kind of original executable selection.

`pub enum TargetKind` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L124)

| Variant and payload | Behavior |
| --- | --- |
| [`Wasm`](../../../stellar-colibri-verify/src/core/evidence.rs#L126) | Direct Wasm input. |
| [`WasmHash`](../../../stellar-colibri-verify/src/core/evidence.rs#L128) | Network code selected by hash. |
| [`ContractId`](../../../stellar-colibri-verify/src/core/evidence.rs#L130) | Deployment selected by its contract address. |
| [`ExternalRef`](../../../stellar-colibri-verify/src/core/evidence.rs#L132) | Code selected by owner and executable tag. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L122) | Write the value through a Serde serializer. |

## Function verification_error_codes

Enumerate the stable verification error identifiers.

`pub fn verification_error_codes() -> impl Iterator<Item = ErrorCode>` · [Source](../../../stellar-colibri-verify/src/core/mod.rs#L28)

## Enum VerificationArchiveFormat

Supported source archive containers.

`pub enum VerificationArchiveFormat` · [Source](../../../stellar-colibri-verify/src/core/input.rs#L109)

| Variant and payload | Behavior |
| --- | --- |
| [`Tar`](../../../stellar-colibri-verify/src/core/input.rs#L111) | Uncompressed tar stream. |
| [`TarGzip`](../../../stellar-colibri-verify/src/core/input.rs#L113) | Gzip-compressed tar stream. |
| [`Zip`](../../../stellar-colibri-verify/src/core/input.rs#L115) | ZIP container. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/input.rs#L107) | Write the value through a Serde serializer. |

## Struct VerificationArtifactEvidence

Stable identity of a candidate or selected Wasm artifact.

`pub struct VerificationArtifactEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L288)

| Public field | Behavior |
| --- | --- |
| [`path: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L290) | Path relative to the build workspace. |
| [`size: usize`](../../../stellar-colibri-verify/src/core/evidence.rs#L292) | Artifact size in bytes. |
| [`sha256: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L294) | SHA-256 digest of the artifact. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L287) | Write the value through a Serde serializer. |

## Struct VerificationEvidencePatch

Evidence fields supplied incrementally by the pipeline stages.

`pub struct VerificationEvidencePatch` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L363)

[Default implementation](../../../stellar-colibri-verify/src/core/evidence.rs#L361).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`recipe_provenance: Option<RecipeProvenance>`](../../../stellar-colibri-verify/src/core/evidence.rs#L365) | `None` | Recipe authority known at this point in the run. |
| [`network: Option<VerificationNetworkEvidence>`](../../../stellar-colibri-verify/src/core/evidence.rs#L367) | `None` | Network configuration used for the lookup. |
| [`target: Option<VerificationTargetEvidence>`](../../../stellar-colibri-verify/src/core/evidence.rs#L369) | `None` | Identity of the target executable. |
| [`metadata: Option<VerificationMetadataEvidence>`](../../../stellar-colibri-verify/src/core/evidence.rs#L371) | `None` | Selected contract metadata. |
| [`recipe: Option<VerificationRecipeEvidence>`](../../../stellar-colibri-verify/src/core/evidence.rs#L373) | `None` | Normalized recipe and policy evaluation. |
| [`source: Option<VerificationSourceEvidence>`](../../../stellar-colibri-verify/src/core/evidence.rs#L375) | `None` | Source and digest observations. |
| [`image: Option<VerificationImageEvidence>`](../../../stellar-colibri-verify/src/core/evidence.rs#L377) | `None` | Resolved OCI image and authorization. |
| [`execution: Option<VerificationExecutionEvidence>`](../../../stellar-colibri-verify/src/core/evidence.rs#L379) | `None` | Execution settings, logs and outputs. |
| [`artifact: Option<VerificationArtifactEvidence>`](../../../stellar-colibri-verify/src/core/evidence.rs#L381) | `None` | Selected candidate’s identity. |
| [`comparison: Option<WasmComparison>`](../../../stellar-colibri-verify/src/core/evidence.rs#L383) | `None` | Result of comparing the two Wasm modules. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L361) | Write the value through a Serde serializer. |

## Struct VerificationExecutionEvidence

Record of the actual command, runner, limits and eligible output identities.

`pub struct VerificationExecutionEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L320)

| Public field | Behavior |
| --- | --- |
| [`image: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L322) | Build image reference. |
| [`arguments: Vec<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L324) | Arguments passed to the image entrypoint in their original order. |
| [`rustup_toolchain: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L326) | Rust toolchain selected for compilation. |
| [`network_enabled: bool`](../../../stellar-colibri-verify/src/core/evidence.rs#L328) | Whether the execution environment allowed network access. |
| [`limits: BuildVerificationLimits`](../../../stellar-colibri-verify/src/core/evidence.rs#L330) | Configured resource and capture limits. |
| [`runner: VersionInfo`](../../../stellar-colibri-verify/src/core/evidence.rs#L332) | Runner name and version. |
| [`capabilities: BuildRunnerCapabilities`](../../../stellar-colibri-verify/src/core/evidence.rs#L334) | Isolation guarantees reported by the runner. |
| [`runtime_image_digest: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L336) | Digest of the image used at execution time. |
| [`exit_code: i32`](../../../stellar-colibri-verify/src/core/evidence.rs#L338) | Build process exit code. |
| [`duration_ms: u64`](../../../stellar-colibri-verify/src/core/evidence.rs#L340) | Elapsed build time in milliseconds. |
| [`stdout: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L342) | Bounded standard output. |
| [`stderr: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L344) | Bounded standard error. |
| [`candidates: Vec<BuildArtifactCandidateEvidence>`](../../../stellar-colibri-verify/src/core/evidence.rs#L346) | Eligible Wasm outputs observed after the build. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L318) | Write the value through a Serde serializer. |

## Struct VerificationExternalReferenceEvidence

Evidence for resolving an owner and tag to a Wasm hash.

`pub struct VerificationExternalReferenceEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L111)

| Public field | Behavior |
| --- | --- |
| [`executable_owner: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L113) | Contract owning the executable tag. |
| [`tag: TagEvidence`](../../../stellar-colibri-verify/src/core/evidence.rs#L115) | Tag used in the persistent storage lookup. |
| [`instance: Option<VerificationLedgerObservationEvidence>`](../../../stellar-colibri-verify/src/core/evidence.rs#L117) | Observation of the referencing contract instance, if present. |
| [`reference: VerificationLedgerObservationEvidence`](../../../stellar-colibri-verify/src/core/evidence.rs#L119) | Observation of the owner’s tag entry. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L109) | Write the value through a Serde serializer. |

## Struct VerificationImageEvidence

OCI inspection result and associated policy checks.

`pub struct VerificationImageEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L280)

| Public field | Behavior |
| --- | --- |
| [`details: ImageDetailsEvidence`](../../../stellar-colibri-verify/src/core/evidence.rs#L282) | Resolved image configuration and referrers. |
| [`policy: PolicyDecision`](../../../stellar-colibri-verify/src/core/evidence.rs#L284) | Decision permitting or rejecting the selected builder. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L279) | Write the value through a Serde serializer. |

## Struct VerificationLedgerObservationEvidence

Ledger context for a single resolution step.

`pub struct VerificationLedgerObservationEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L93)

| Public field | Behavior |
| --- | --- |
| [`observed_at_ledger: u32`](../../../stellar-colibri-verify/src/core/evidence.rs#L95) | Latest ledger reported at the time of this observation. |
| [`last_modified_ledger_seq: Option<u32>`](../../../stellar-colibri-verify/src/core/evidence.rs#L97) | Last reported modification of this entry. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L91) | Write the value through a Serde serializer. |

## Struct VerificationLogEvent

Structured observation emitted during a verification run.

`pub struct VerificationLogEvent` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L41)

| Public field | Behavior |
| --- | --- |
| [`timestamp: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L43) | Timestamp supplied by the verification clock. |
| [`stage: BuildVerificationStage`](../../../stellar-colibri-verify/src/core/evidence.rs#L45) | Stage responsible for the observation. |
| [`level: Level`](../../../stellar-colibri-verify/src/core/evidence.rs#L47) | Message severity. |
| [`code: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L49) | Machine-readable event identifier. |
| [`message: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L51) | Human-readable description. |
| [`data: Option<Value>`](../../../stellar-colibri-verify/src/core/evidence.rs#L53) | Optional structured diagnostic context. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L40) | Write the value through a Serde serializer. |

## Struct VerificationMetadataEvidence

Evidence of the metadata-selection step.

`pub struct VerificationMetadataEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L214)

| Public field | Behavior |
| --- | --- |
| [`section_count: usize`](../../../stellar-colibri-verify/src/core/evidence.rs#L216) | Number of decoded nonempty metadata sections. |
| [`selected_section: Option<usize>`](../../../stellar-colibri-verify/src/core/evidence.rs#L218) | Original index of the section used for recipe interpretation. |
| [`entries: Vec<ContractMetadataEntry>`](../../../stellar-colibri-verify/src/core/evidence.rs#L220) | Ordered entries retained for inspection after locator redaction. |
| [`source: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L222) | Origin of the metadata used at this stage. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L212) | Write the value through a Serde serializer. |

## Struct VerificationNetworkEvidence

Network identity recorded for executable resolution.

`pub struct VerificationNetworkEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L79)

| Public field | Behavior |
| --- | --- |
| [`network_passphrase: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L81) | Passphrase identifying the ledger network. |
| [`rpc_url: Option<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L83) | RPC endpoint with recognized credentials removed, if available. |
| [`allow_http: bool`](../../../stellar-colibri-verify/src/core/evidence.rs#L85) | Whether plain HTTP was permitted. |
| [`input: NetworkInput`](../../../stellar-colibri-verify/src/core/evidence.rs#L87) | Kind of network configuration provided by the caller. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L77) | Write the value through a Serde serializer. |

## Struct VerificationRecipeEvidence

Evaluated build instructions and decisions about whether to execute them.

`pub struct VerificationRecipeEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L236)

| Public field | Behavior |
| --- | --- |
| [`provenance: RecipeProvenance`](../../../stellar-colibri-verify/src/core/evidence.rs#L238) | Origin of the selected recipe. |
| [`recipe: ContractBuildRecipe`](../../../stellar-colibri-verify/src/core/evidence.rs#L241) | Normalized recipe with source credentials removed from evidence. |
| [`command_policy: PolicyDecision`](../../../stellar-colibri-verify/src/core/evidence.rs#L243) | Ordered command acceptance checks. |
| [`option_policy: PolicyDecision`](../../../stellar-colibri-verify/src/core/evidence.rs#L245) | Checks of individual options and their command context. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L234) | Write the value through a Serde serializer. |

## Enum VerificationSource

Origin of the inputs for rebuilding the contract.

`pub enum VerificationSource` · [Source](../../../stellar-colibri-verify/src/core/input.rs#L132)

| Variant and payload | Behavior |
| --- | --- |
| [`Archive { bytes: Vec<u8>, name: String, format: Option<VerificationArchiveFormat> }`](../../../stellar-colibri-verify/src/core/input.rs#L134) | Use an archive supplied in memory. `bytes` Original archive bytes, before unpacking. `name` Descriptive filename used for format detection. `format` Explicit format when known. |
| [`Path { path: PathBuf }`](../../../stellar-colibri-verify/src/core/input.rs#L143) | Resolve a local source path. `path` Archive file or, for an out-of-band recipe, source directory. |
| [`Url { url: String }`](../../../stellar-colibri-verify/src/core/input.rs#L148) | Retrieve an archive over HTTP subject to the configured policy. `url` Address of the source archive. |
| [`GithubArchive { owner: String, repository: String, revision: String, format: Option<GitHubArchiveFormat> }`](../../../stellar-colibri-verify/src/core/input.rs#L153) | Request a snapshot of one GitHub revision. `owner` GitHub account or organization. `repository` Repository name without the owner. `revision` Branch, tag or commit. Prefer an immutable commit ID. `format` Requested archive encoding. |
| [`GithubReleaseAsset { owner: String, repository: String, tag: String, asset: String }`](../../../stellar-colibri-verify/src/core/input.rs#L164) | Request one named asset of a GitHub release. `owner` GitHub account or organization. `repository` Repository name without the owner. `tag` Tag identifying the intended release. `asset` Exact filename of the release asset. |

| Method | Behavior |
| --- | --- |
| [`pub fn archive(name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self`](../../../stellar-colibri-verify/src/core/input.rs#L177) | Provide an in-memory archive and infer its format. |
| [`pub fn path(path: impl Into<PathBuf>) -> Self`](../../../stellar-colibri-verify/src/core/input.rs#L185) | Select a file or local directory as the source. |
| [`pub fn url(url: impl Into<String>) -> Self`](../../../stellar-colibri-verify/src/core/input.rs#L189) | Select a source URL, deferring policy checks until resolution. |
| [`pub fn redacted(&self) -> Value`](../../../stellar-colibri-verify/src/core/input.rs#L194) | Describe the source without including archive contents or recognized URL credentials. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/input.rs#L130) | Write the value through a Serde serializer. |

## Struct VerificationSourceEvidence

Source location, immutable revision and original byte observations.

`pub struct VerificationSourceEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L186)

| Public field | Behavior |
| --- | --- |
| [`kind: SourceKind`](../../../stellar-colibri-verify/src/core/evidence.rs#L188) | How the source was requested. |
| [`content: SourceContent`](../../../stellar-colibri-verify/src/core/evidence.rs#L190) | Archive bytes or directory tree. |
| [`requested_locator: Option<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L192) | Starting location after redaction. |
| [`resolved_locator: Option<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L194) | Final location after redirects and provider resolution. |
| [`requested_revision: Option<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L196) | Revision requested by the caller. |
| [`resolved_revision: Option<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L198) | Concrete revision selected by the provider. |
| [`format: Option<VerificationArchiveFormat>`](../../../stellar-colibri-verify/src/core/evidence.rs#L200) | Detected archive encoding when applicable. |
| [`content_type: Option<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L202) | Content type reported by the provider. |
| [`size: Option<usize>`](../../../stellar-colibri-verify/src/core/evidence.rs#L204) | Source size in bytes when available. |
| [`sha256: Option<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L206) | SHA-256 digest of source content where measured. |
| [`policy: Option<PolicyDecision>`](../../../stellar-colibri-verify/src/core/evidence.rs#L208) | Retrieval decision and checks for this source. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L184) | Write the value through a Serde serializer. |

## Enum VerificationState

Once the verifier determines that verification does not apply, subsequent stages forward the conclusion without touching a source, image or runner.

`pub enum VerificationState<T>` · [Source](../../../stellar-colibri-verify/src/core/report.rs#L75)

| Variant and payload | Behavior |
| --- | --- |
| [`Active { value: T, evidence: Box<ContractBuildVerificationEvidence> }`](../../../stellar-colibri-verify/src/core/report.rs#L77) | A value ready for the next stage. `value` Current process output. `evidence` Findings collected through this stage. |
| [`Complete(ContractBuildVerificationResult)`](../../../stellar-colibri-verify/src/core/report.rs#L84) | Terminal decision that later stages forward without additional work. |

| Method | Behavior |
| --- | --- |
| [`pub fn is_complete(&self) -> bool`](../../../stellar-colibri-verify/src/core/report.rs#L88) | Whether the pipeline already has a terminal decision. |
| [`pub fn evidence(&self) -> &ContractBuildVerificationEvidence`](../../../stellar-colibri-verify/src/core/report.rs#L92) | Borrow evidence from an active or completed state. |

## Enum VerificationStatus

Final semantic result of a completed verification attempt.

`pub enum VerificationStatus` · [Source](../../../stellar-colibri-verify/src/core/report.rs#L6)

| Variant and payload | Behavior |
| --- | --- |
| [`Verified`](../../../stellar-colibri-verify/src/core/report.rs#L8) | Every rebuilt Wasm byte matched the target. |
| [`Mismatch`](../../../stellar-colibri-verify/src/core/report.rs#L10) | The selected artifact differs from the target. |
| [`NotApplicable`](../../../stellar-colibri-verify/src/core/report.rs#L12) | The target does not support this verification mode. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/report.rs#L4) | Write the value through a Serde serializer. |

## Enum VerificationTarget

Select exactly one source of the original executable.

`pub enum VerificationTarget` · [Source](../../../stellar-colibri-verify/src/core/input.rs#L19)

| Variant and payload | Behavior |
| --- | --- |
| [`Wasm { wasm: Vec<u8>, label: Option<String> }`](../../../stellar-colibri-verify/src/core/input.rs#L21) | Verify a local module without looking up a deployment. `wasm` Complete original Wasm bytes. `label` Optional label copied into target evidence. |
| [`WasmHash { wasm_hash: Hash, label: Option<String> }`](../../../stellar-colibri-verify/src/core/input.rs#L28) | Retrieve network code by content hash. `wasm_hash` Required hash of the code entry. `label` Optional label copied into target evidence. |
| [`ContractId { contract_id: ContractId, label: Option<String> }`](../../../stellar-colibri-verify/src/core/input.rs#L35) | Resolve the current executable of a deployed contract. `contract_id` Address of the deployment. `label` Optional label copied into target evidence. |
| [`ExternalRef { external_ref: ContractExecutableExternalRef, label: Option<String> }`](../../../stellar-colibri-verify/src/core/input.rs#L42) | Resolve a named external executable independently of an instance. `external_ref` Executable owner and opaque tag. `label` Optional label copied into target evidence. |

| Method | Behavior |
| --- | --- |
| [`pub fn wasm(bytes: impl Into<Vec<u8>>) -> Self`](../../../stellar-colibri-verify/src/core/input.rs#L51) | Select local target bytes without a label. |
| [`pub fn hash(wasm_hash: Hash) -> Self`](../../../stellar-colibri-verify/src/core/input.rs#L58) | Select the exact content of a network code entry. |
| [`pub fn contract(contract_id: ContractId) -> Self`](../../../stellar-colibri-verify/src/core/input.rs#L65) | Select a deployed instance for resolution. |
| [`pub fn external(external_ref: ContractExecutableExternalRef) -> Self`](../../../stellar-colibri-verify/src/core/input.rs#L72) | Select the owner and tag of an external executable. |
| [`pub fn label(&self) -> Option<&str>`](../../../stellar-colibri-verify/src/core/input.rs#L79) | Inspect the caller’s optional label. |
| [`pub fn redacted(&self) -> Value`](../../../stellar-colibri-verify/src/core/input.rs#L88) | Project the target for evidence without embedding its module bytes. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/input.rs#L17) | Write the value through a Serde serializer. |

## Struct VerificationTargetEvidence

Identity, size and lookup history of the target.

`pub struct VerificationTargetEvidence` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L138)

| Public field | Behavior |
| --- | --- |
| [`kind: TargetKind`](../../../stellar-colibri-verify/src/core/evidence.rs#L140) | Target selection mode. |
| [`label: Option<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L142) | Optional caller label. |
| [`contract_id: Option<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L144) | Deployment address for an instance lookup. |
| [`wasm_hash: Option<String>`](../../../stellar-colibri-verify/src/core/evidence.rs#L146) | Digest of the resolved target bytes, when available. |
| [`wasm_length: Option<usize>`](../../../stellar-colibri-verify/src/core/evidence.rs#L148) | Original Wasm size in bytes. |
| [`external_reference: Option<VerificationExternalReferenceEvidence>`](../../../stellar-colibri-verify/src/core/evidence.rs#L150) | Owner and tag evidence for an external executable. |
| [`last_modified_ledger_seq: Option<u32>`](../../../stellar-colibri-verify/src/core/evidence.rs#L152) | Last known ledger modifying the resolved entry. |
| [`observed_at: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L154) | Recorded target observation time. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L136) | Write the value through a Serde serializer. |

## Struct VersionInfo

Name and release of a tool involved in verification.

`pub struct VersionInfo` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L57)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L59) | Package or runner name. |
| [`version: String`](../../../stellar-colibri-verify/src/core/evidence.rs#L61) | Reported version. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L56) | Write the value through a Serde serializer. |

## Struct WasmComparison

Direct byte comparison and operand lengths.

`pub struct WasmComparison` · [Source](../../../stellar-colibri-verify/src/core/evidence.rs#L351)

| Public field | Behavior |
| --- | --- |
| [`equal: bool`](../../../stellar-colibri-verify/src/core/evidence.rs#L353) | Whether both length and every byte agree. |
| [`target_length: usize`](../../../stellar-colibri-verify/src/core/evidence.rs#L355) | Size of the original module in bytes. |
| [`rebuilt_length: usize`](../../../stellar-colibri-verify/src/core/evidence.rs#L357) | Size of the rebuilt module in bytes. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/evidence.rs#L349) | Write the value through a Serde serializer. |
