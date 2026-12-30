# stellar_colibri_verify

[API reference](../README.md) · [Choose a target and a verification recipe](../../guides/verification.md)

Import this crate as `stellar_colibri_verify`. Select a module for its complete signatures. The re-exports below are shorter paths to those same definitions.

## Modules

| Module | Purpose |
| --- | --- |
| [`archive`](archive.md) | Bounded extraction into a disposable workspace. Archive paths are normalized before any write, and links and non-regular files are rejected. |
| [`artifacts`](artifacts.md) | Select the exact new or changed build artifact. Never choose an arbitrary result when several matching files are present. |
| [`cli`](cli.md) | Scriptable contract verification. Human-readable status goes to the terminal. JSON output is independent of progress and logging artifacts. |
| [`core`](core.md) | Pure recipe, metadata, policy, evidence and comparison operations. |
| [`pipelines`](pipelines.md) | A typed, replaceable Convee chain. Replace a step with a decorated definition, or register a plugin by the stable process or connector ID. |
| [`processes`](processes.md) | Each verification stage is independently callable. It consumes the previous typed state and records only redacted facts. Terminal states flow through later steps without invoking providers or executing builds. |
| [`providers`](providers.md) | Pluggable providers for targets, sources and container manifests. |
| [`reporting`](reporting.md) | Structured events, bounded diagnostics and atomic evidence exports. |
| [`runners`](runners.md) | Docker builds execute an exact argument vector in a new container. The only bind mount is a disposable source directory. Network access is opt-in. |
| [`steps`](steps.md) | Stable, independently composable Convee process steps. |

## On this page

**Type alias** [`BuildVerificationError`](#type-alias-buildverificationerror) · [`CreateBuildVerificationPipelineArgs`](#type-alias-createbuildverificationpipelineargs) · [`VerificationClock`](#type-alias-verificationclock)

**Struct** [`BuildVerificationPipelineDependencies`](#struct-buildverificationpipelinedependencies) · [`ContractBuildVerifier`](#struct-contractbuildverifier) · [`ContractBuildVerifierOptions`](#struct-contractbuildverifieroptions) · [`SystemBuildWorkspace`](#struct-systembuildworkspace) · [`VerificationProcessRuntime`](#struct-verificationprocessruntime)

**Trait** [`ContractBuildWorkspace`](#trait-contractbuildworkspace)

**Function** [`create_default_build_verification_dependencies`](#function-create_default_build_verification_dependencies) · [`normalize_build_verification_limits`](#function-normalize_build_verification_limits) · [`verification_timestamp`](#function-verification_timestamp) · [`verify_contract_build`](#function-verify_contract_build)

**Import** [`codes`](#import-codes) · [`ColibriError`](#import-colibrierror) · [`ErrorCode`](#import-errorcode) · [`Result`](#import-result)

## Re-exports

| Also available here | Definition |
| --- | --- |
| `accumulate_verification_evidence` | [`stellar_colibri_verify::core::accumulate_verification_evidence`](core.md#function-accumulate_verification_evidence) |
| `ArchiveVerificationSourceProvider` | [`stellar_colibri_verify::providers::source::ArchiveVerificationSourceProvider`](providers-source.md#struct-archiveverificationsourceprovider) |
| `ARTIFACT_TO_COMPARISON_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::ARTIFACT_TO_COMPARISON_CONNECTOR_ID`](pipelines-connectors.md#constant-artifact_to_comparison_connector_id) |
| `assert_archive_limit` | [`stellar_colibri_verify::archive::assert_archive_limit`](archive.md#function-assert_archive_limit) |
| `assert_safe_artifact_relative_path` | [`stellar_colibri_verify::artifacts::assert_safe_artifact_relative_path`](artifacts.md#function-assert_safe_artifact_relative_path) |
| `attach_build_verification_error_context` | [`stellar_colibri_verify::core::attach_build_verification_error_context`](core.md#function-attach_build_verification_error_context) |
| `attach_docker_cleanup_failure` | [`stellar_colibri_verify::runners::attach_docker_cleanup_failure`](runners.md#function-attach_docker_cleanup_failure) |
| `attach_verification_logs` | [`stellar_colibri_verify::core::attach_verification_logs`](core.md#function-attach_verification_logs) |
| `AttachedContainer` | [`stellar_colibri_verify::runners::AttachedContainer`](runners.md#type-alias-attachedcontainer) |
| `BoundedVerificationLogCollector` | [`stellar_colibri_verify::reporting::BoundedVerificationLogCollector`](reporting.md#struct-boundedverificationlogcollector) |
| `build_container_arguments` | [`stellar_colibri_verify::runners::build_container_arguments`](runners.md#function-build_container_arguments) |
| `build_docker_command` | [`stellar_colibri_verify::runners::build_docker_command`](runners.md#function-build_docker_command) |
| `build_pinned_source_request` | [`stellar_colibri_verify::providers::source::build_pinned_source_request`](providers-source.md#function-build_pinned_source_request) |
| `build_pinned_source_request_with` | [`stellar_colibri_verify::providers::source::build_pinned_source_request_with`](providers-source.md#function-build_pinned_source_request_with) |
| `build_verification_artifact_to_comparison` | [`stellar_colibri_verify::pipelines::connectors::build_verification_artifact_to_comparison`](pipelines-connectors.md#function-build_verification_artifact_to_comparison) |
| `build_verification_execution_to_artifact` | [`stellar_colibri_verify::pipelines::connectors::build_verification_execution_to_artifact`](pipelines-connectors.md#function-build_verification_execution_to_artifact) |
| `build_verification_image_to_execution` | [`stellar_colibri_verify::pipelines::connectors::build_verification_image_to_execution`](pipelines-connectors.md#function-build_verification_image_to_execution) |
| `build_verification_input_to_resolve_target` | [`stellar_colibri_verify::pipelines::connectors::build_verification_input_to_resolve_target`](pipelines-connectors.md#function-build_verification_input_to_resolve_target) |
| `build_verification_metadata_to_recipe` | [`stellar_colibri_verify::pipelines::connectors::build_verification_metadata_to_recipe`](pipelines-connectors.md#function-build_verification_metadata_to_recipe) |
| `BUILD_VERIFICATION_PACKAGE_VERSION` | [`stellar_colibri_verify::core::BUILD_VERIFICATION_PACKAGE_VERSION`](core.md#constant-build_verification_package_version) |
| `BUILD_VERIFICATION_PIPELINE_ID` | [`stellar_colibri_verify::pipelines::BUILD_VERIFICATION_PIPELINE_ID`](pipelines.md#constant-build_verification_pipeline_id) |
| `build_verification_recipe_to_source` | [`stellar_colibri_verify::pipelines::connectors::build_verification_recipe_to_source`](pipelines-connectors.md#function-build_verification_recipe_to_source) |
| `build_verification_source_to_image` | [`stellar_colibri_verify::pipelines::connectors::build_verification_source_to_image`](pipelines-connectors.md#function-build_verification_source_to_image) |
| `build_verification_target_to_metadata` | [`stellar_colibri_verify::pipelines::connectors::build_verification_target_to_metadata`](pipelines-connectors.md#function-build_verification_target_to_metadata) |
| `BuildArtifactCandidate` | [`stellar_colibri_verify::artifacts::BuildArtifactCandidate`](artifacts.md#struct-buildartifactcandidate) |
| `BuildArtifactCandidateEvidence` | [`stellar_colibri_verify::core::BuildArtifactCandidateEvidence`](core.md#type-alias-buildartifactcandidateevidence) |
| `BuildArtifactCollector` | [`stellar_colibri_verify::artifacts::BuildArtifactCollector`](artifacts.md#trait-buildartifactcollector) |
| `BuildArtifactSnapshot` | [`stellar_colibri_verify::artifacts::BuildArtifactSnapshot`](artifacts.md#type-alias-buildartifactsnapshot) |
| `BuildCommandPolicy` | [`stellar_colibri_verify::core::policy::BuildCommandPolicy`](core-policy.md#trait-buildcommandpolicy) |
| `BuildOptionPolicy` | [`stellar_colibri_verify::core::policy::BuildOptionPolicy`](core-policy.md#trait-buildoptionpolicy) |
| `BuildRunnerCapabilities` | [`stellar_colibri_verify::core::BuildRunnerCapabilities`](core.md#struct-buildrunnercapabilities) |
| `BuildVerificationChannel` | [`stellar_colibri_verify::pipelines::BuildVerificationChannel`](pipelines.md#type-alias-buildverificationchannel) |
| `BuildVerificationContext` | [`stellar_colibri_verify::pipelines::BuildVerificationContext`](pipelines.md#type-alias-buildverificationcontext) |
| `BuildVerificationFailureReport` | [`stellar_colibri_verify::reporting::BuildVerificationFailureReport`](reporting.md#struct-buildverificationfailurereport) |
| `BuildVerificationLimits` | [`stellar_colibri_verify::core::BuildVerificationLimits`](core.md#struct-buildverificationlimits) |
| `BuildVerificationPipeline` | [`stellar_colibri_verify::pipelines::BuildVerificationPipeline`](pipelines.md#struct-buildverificationpipeline) |
| `BuildVerificationPipelineInput` | [`stellar_colibri_verify::pipelines::BuildVerificationPipelineInput`](pipelines.md#type-alias-buildverificationpipelineinput) |
| `BuildVerificationPipelinePlugin` | [`stellar_colibri_verify::pipelines::BuildVerificationPipelinePlugin`](pipelines.md#trait-buildverificationpipelineplugin) |
| `BuildVerificationRuntime` | [`stellar_colibri_verify::pipelines::BuildVerificationRuntime`](pipelines.md#struct-buildverificationruntime) |
| `BuildVerificationStage` | [`stellar_colibri_verify::core::BuildVerificationStage`](core.md#enum-buildverificationstage) |
| `BuildVerificationSteps` | [`stellar_colibri_verify::pipelines::BuildVerificationSteps`](pipelines.md#struct-buildverificationsteps) |
| `collect_bounded_docker_log_stream` | [`stellar_colibri_verify::runners::collect_bounded_docker_log_stream`](runners.md#function-collect_bounded_docker_log_stream) |
| `collect_bounded_source_response` | [`stellar_colibri_verify::providers::source::collect_bounded_source_response`](providers-source.md#function-collect_bounded_source_response) |
| `collect_source_dns_addresses` | [`stellar_colibri_verify::providers::source::collect_source_dns_addresses`](providers-source.md#function-collect_source_dns_addresses) |
| `compare_contract_wasm` | [`stellar_colibri_verify::processes::compare_contract_wasm`](processes.md#function-compare_contract_wasm) |
| `compare_wasm_bytes` | [`stellar_colibri_verify::core::compare_wasm_bytes`](core.md#function-compare_wasm_bytes) |
| `CompareContractWasmInput` | [`stellar_colibri_verify::processes::CompareContractWasmInput`](processes.md#type-alias-comparecontractwasminput) |
| `CompareContractWasmOutput` | [`stellar_colibri_verify::processes::CompareContractWasmOutput`](processes.md#type-alias-comparecontractwasmoutput) |
| `connectors` | [`stellar_colibri_verify::pipelines::connectors`](pipelines-connectors.md) |
| `ContainerExit` | [`stellar_colibri_verify::runners::ContainerExit`](runners.md#struct-containerexit) |
| `ContainerImageDetails` | [`stellar_colibri_verify::core::policy::ContainerImageDetails`](core-policy.md#struct-containerimagedetails) |
| `ContainerImagePolicy` | [`stellar_colibri_verify::core::policy::ContainerImagePolicy`](core-policy.md#trait-containerimagepolicy) |
| `ContainerImageProvenance` | [`stellar_colibri_verify::core::policy::ContainerImageProvenance`](core-policy.md#struct-containerimageprovenance) |
| `ContainerImageReference` | [`stellar_colibri_verify::core::policy::ContainerImageReference`](core-policy.md#struct-containerimagereference) |
| `ContainerImageReferrer` | [`stellar_colibri_verify::core::policy::ContainerImageReferrer`](core-policy.md#struct-containerimagereferrer) |
| `ContainerImageResolver` | [`stellar_colibri_verify::providers::image::ContainerImageResolver`](providers-image.md#trait-containerimageresolver) |
| `ContainerImageSbom` | [`stellar_colibri_verify::core::policy::ContainerImageSbom`](core-policy.md#struct-containerimagesbom) |
| `ContractBuildPlan` | [`stellar_colibri_verify::runners::ContractBuildPlan`](runners.md#struct-contractbuildplan) |
| `ContractBuildRecipe` | [`stellar_colibri_verify::core::ContractBuildRecipe`](core.md#struct-contractbuildrecipe) |
| `ContractBuildRunner` | [`stellar_colibri_verify::runners::ContractBuildRunner`](runners.md#trait-contractbuildrunner) |
| `ContractBuildRunnerOutput` | [`stellar_colibri_verify::runners::ContractBuildRunnerOutput`](runners.md#struct-contractbuildrunneroutput) |
| `ContractBuildVerificationEvidence` | [`stellar_colibri_verify::core::ContractBuildVerificationEvidence`](core.md#struct-contractbuildverificationevidence) |
| `ContractBuildVerificationInput` | [`stellar_colibri_verify::core::ContractBuildVerificationInput`](core.md#enum-contractbuildverificationinput) |
| `ContractBuildVerificationMode` | [`stellar_colibri_verify::core::ContractBuildVerificationMode`](core.md#enum-contractbuildverificationmode) |
| `ContractBuildVerificationResult` | [`stellar_colibri_verify::core::ContractBuildVerificationResult`](core.md#enum-contractbuildverificationresult) |
| `ContractMetadataEntry` | [`stellar_colibri_verify::core::ContractMetadataEntry`](core.md#struct-contractmetadataentry) |
| `ContractMetadataSection` | [`stellar_colibri_verify::core::ContractMetadataSection`](core.md#struct-contractmetadatasection) |
| `create_build_verification_pipeline` | [`stellar_colibri_verify::pipelines::create_build_verification_pipeline`](pipelines.md#function-create_build_verification_pipeline) |
| `create_contract_build_arguments` | [`stellar_colibri_verify::core::create_contract_build_arguments`](core.md#function-create_contract_build_arguments) |
| `create_default_verification_policy` | [`stellar_colibri_verify::core::policy::create_default_verification_policy`](core-policy.md#function-create_default_verification_policy) |
| `create_verification_evidence` | [`stellar_colibri_verify::core::create_verification_evidence`](core.md#function-create_verification_evidence) |
| `create_verification_ledger_entries` | [`stellar_colibri_verify::providers::target::create_verification_ledger_entries`](providers-target.md#function-create_verification_ledger_entries) |
| `decode_archive` | [`stellar_colibri_verify::archive::decode_archive`](archive.md#function-decode_archive) |
| `decode_github_release_asset` | [`stellar_colibri_verify::providers::source::decode_github_release_asset`](providers-source.md#function-decode_github_release_asset) |
| `decode_github_revision` | [`stellar_colibri_verify::providers::source::decode_github_revision`](providers-source.md#function-decode_github_revision) |
| `DEFAULT_BUILD_COMMAND_POLICY_ID` | [`stellar_colibri_verify::core::policy::DEFAULT_BUILD_COMMAND_POLICY_ID`](core-policy.md#constant-default_build_command_policy_id) |
| `DEFAULT_BUILD_OPTION_POLICY_ID` | [`stellar_colibri_verify::core::policy::DEFAULT_BUILD_OPTION_POLICY_ID`](core-policy.md#constant-default_build_option_policy_id) |
| `DEFAULT_BUILD_VERIFICATION_LIMITS` | [`stellar_colibri_verify::core::DEFAULT_BUILD_VERIFICATION_LIMITS`](core.md#constant-default_build_verification_limits) |
| `DEFAULT_SOURCE_RETRIEVAL_POLICY_ID` | [`stellar_colibri_verify::core::policy::DEFAULT_SOURCE_RETRIEVAL_POLICY_ID`](core-policy.md#constant-default_source_retrieval_policy_id) |
| `DefaultBuildArtifactCollector` | [`stellar_colibri_verify::artifacts::DefaultBuildArtifactCollector`](artifacts.md#struct-defaultbuildartifactcollector) |
| `DefaultBuildCommandPolicy` | [`stellar_colibri_verify::core::policy::DefaultBuildCommandPolicy`](core-policy.md#struct-defaultbuildcommandpolicy) |
| `DefaultBuildOptionPolicy` | [`stellar_colibri_verify::core::policy::DefaultBuildOptionPolicy`](core-policy.md#struct-defaultbuildoptionpolicy) |
| `DefaultSourceRetrievalPolicy` | [`stellar_colibri_verify::core::policy::DefaultSourceRetrievalPolicy`](core-policy.md#struct-defaultsourceretrievalpolicy) |
| `DefaultSourceRetrievalPolicyOptions` | [`stellar_colibri_verify::core::policy::DefaultSourceRetrievalPolicyOptions`](core-policy.md#type-alias-defaultsourceretrievalpolicyoptions) |
| `DefaultVerificationArchiveExtractor` | [`stellar_colibri_verify::archive::DefaultVerificationArchiveExtractor`](archive.md#struct-defaultverificationarchiveextractor) |
| `DefaultVerificationSourceProvider` | [`stellar_colibri_verify::providers::source::DefaultVerificationSourceProvider`](providers-source.md#struct-defaultverificationsourceprovider) |
| `DefaultVerificationSourceProviderOptions` | [`stellar_colibri_verify::providers::source::DefaultVerificationSourceProviderOptions`](providers-source.md#type-alias-defaultverificationsourceprovideroptions) |
| `DefaultVerificationTargetResolver` | [`stellar_colibri_verify::providers::target::DefaultVerificationTargetResolver`](providers-target.md#struct-defaultverificationtargetresolver) |
| `demultiplex_docker_logs` | [`stellar_colibri_verify::runners::demultiplex_docker_logs`](runners.md#function-demultiplex_docker_logs) |
| `detect_archive_format` | [`stellar_colibri_verify::archive::detect_archive_format`](archive.md#function-detect_archive_format) |
| `detect_docker_options` | [`stellar_colibri_verify::runners::detect_docker_options`](runners.md#function-detect_docker_options) |
| `DockerBuildClient` | [`stellar_colibri_verify::runners::DockerBuildClient`](runners.md#trait-dockerbuildclient) |
| `DockerBuildRunner` | [`stellar_colibri_verify::runners::DockerBuildRunner`](runners.md#struct-dockerbuildrunner) |
| `DockerBuildRunnerConfig` | [`stellar_colibri_verify::runners::DockerBuildRunnerConfig`](runners.md#struct-dockerbuildrunnerconfig) |
| `DockerCommand` | [`stellar_colibri_verify::runners::DockerCommand`](runners.md#import-dockercommand) |
| `DockerConnection` | [`stellar_colibri_verify::runners::DockerConnection`](runners.md#import-dockerconnection) |
| `DockerConnectionConfig` | [`stellar_colibri_verify::runners::DockerConnectionConfig`](runners.md#struct-dockerconnectionconfig) |
| `DockerLogs` | [`stellar_colibri_verify::runners::DockerLogs`](runners.md#struct-dockerlogs) |
| `execute_contract_build` | [`stellar_colibri_verify::processes::execute_contract_build`](processes.md#function-execute_contract_build) |
| `ExecuteContractBuildInput` | [`stellar_colibri_verify::processes::ExecuteContractBuildInput`](processes.md#type-alias-executecontractbuildinput) |
| `ExecuteContractBuildOutput` | [`stellar_colibri_verify::processes::ExecuteContractBuildOutput`](processes.md#type-alias-executecontractbuildoutput) |
| `ExecutedBuild` | [`stellar_colibri_verify::processes::ExecutedBuild`](processes.md#struct-executedbuild) |
| `EXECUTION_TO_ARTIFACT_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::EXECUTION_TO_ARTIFACT_CONNECTOR_ID`](pipelines-connectors.md#constant-execution_to_artifact_connector_id) |
| `extract_contract_metadata` | [`stellar_colibri_verify::core::extract_contract_metadata`](core.md#function-extract_contract_metadata) |
| `extract_contract_metadata_sections` | [`stellar_colibri_verify::core::extract_contract_metadata_sections`](core.md#function-extract_contract_metadata_sections) |
| `ExtractedContractMetadata` | [`stellar_colibri_verify::core::ExtractedContractMetadata`](core.md#struct-extractedcontractmetadata) |
| `FailureStatus` | [`stellar_colibri_verify::reporting::FailureStatus`](reporting.md#enum-failurestatus) |
| `FileVerificationSourceProvider` | [`stellar_colibri_verify::providers::source::FileVerificationSourceProvider`](providers-source.md#struct-fileverificationsourceprovider) |
| `finalize_verification_evidence` | [`stellar_colibri_verify::core::attach_verification_logs`](core.md#function-attach_verification_logs) |
| `get_docker_user_from_source_owner` | [`stellar_colibri_verify::runners::get_docker_user_from_source_owner`](runners.md#function-get_docker_user_from_source_owner) |
| `get_required_build_verification_step_output` | [`stellar_colibri_verify::pipelines::connectors::get_required_build_verification_step_output`](pipelines-connectors.md#function-get_required_build_verification_step_output) |
| `GitHubArchiveFormat` | [`stellar_colibri_verify::core::GitHubArchiveFormat`](core.md#enum-githubarchiveformat) |
| `GitHubVerificationSourceProvider` | [`stellar_colibri_verify::providers::source::GitHubVerificationSourceProvider`](providers-source.md#struct-githubverificationsourceprovider) |
| `GitHubVerificationSourceProviderOptions` | [`stellar_colibri_verify::providers::source::GitHubVerificationSourceProviderOptions`](providers-source.md#type-alias-githubverificationsourceprovideroptions) |
| `has_sep58_metadata` | [`stellar_colibri_verify::core::has_sep58_metadata`](core.md#function-has_sep58_metadata) |
| `HttpVerificationSourceProvider` | [`stellar_colibri_verify::providers::source::HttpVerificationSourceProvider`](providers-source.md#struct-httpverificationsourceprovider) |
| `HttpVerificationSourceProviderOptions` | [`stellar_colibri_verify::providers::source::HttpVerificationSourceProviderOptions`](providers-source.md#type-alias-httpverificationsourceprovideroptions) |
| `image` | [`stellar_colibri_verify::providers::image`](providers-image.md) |
| `image_details_for_evidence` | [`stellar_colibri_verify::core::image_details_for_evidence`](core.md#function-image_details_for_evidence) |
| `IMAGE_TO_EXECUTION_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::IMAGE_TO_EXECUTION_CONNECTOR_ID`](pipelines-connectors.md#constant-image_to_execution_connector_id) |
| `ImageDetailsEvidence` | [`stellar_colibri_verify::core::ImageDetailsEvidence`](core.md#struct-imagedetailsevidence) |
| `INPUT_TO_RESOLVE_TARGET_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::INPUT_TO_RESOLVE_TARGET_CONNECTOR_ID`](pipelines-connectors.md#constant-input_to_resolve_target_connector_id) |
| `is_complete_verification_state` | [`stellar_colibri_verify::core::is_complete_verification_state`](core.md#function-is_complete_verification_state) |
| `is_contract_build_verification_input` | [`stellar_colibri_verify::core::is_contract_build_verification_input`](core.md#function-is_contract_build_verification_input) |
| `is_credential_bearing_name` | [`stellar_colibri_verify::core::is_credential_bearing_name`](core.md#function-is_credential_bearing_name) |
| `Level` | [`stellar_colibri_verify::core::Level`](core.md#enum-level) |
| `materialize_archive_entries` | [`stellar_colibri_verify::archive::materialize_archive_entries`](archive.md#function-materialize_archive_entries) |
| `metadata_entries_for_evidence` | [`stellar_colibri_verify::core::metadata_entries_for_evidence`](core.md#function-metadata_entries_for_evidence) |
| `METADATA_TO_RECIPE_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::METADATA_TO_RECIPE_CONNECTOR_ID`](pipelines-connectors.md#constant-metadata_to_recipe_connector_id) |
| `NetworkInput` | [`stellar_colibri_verify::core::NetworkInput`](core.md#enum-networkinput) |
| `normalize_archive_path` | [`stellar_colibri_verify::archive::normalize_archive_path`](archive.md#function-normalize_archive_path) |
| `normalize_source_path` | [`stellar_colibri_verify::archive::normalize_source_path`](archive.md#function-normalize_source_path) |
| `normalize_source_response_headers` | [`stellar_colibri_verify::providers::source::normalize_source_response_headers`](providers-source.md#function-normalize_source_response_headers) |
| `normalize_verification_network` | [`stellar_colibri_verify::providers::target::normalize_verification_network`](providers-target.md#function-normalize_verification_network) |
| `NormalizedVerificationNetwork` | [`stellar_colibri_verify::providers::target::NormalizedVerificationNetwork`](providers-target.md#struct-normalizedverificationnetwork) |
| `NotApplicableReason` | [`stellar_colibri_verify::core::NotApplicableReason`](core.md#enum-notapplicablereason) |
| `OciContainerImageResolver` | [`stellar_colibri_verify::providers::image::OciContainerImageResolver`](providers-image.md#struct-ocicontainerimageresolver) |
| `OciContainerImageResolverOptions` | [`stellar_colibri_verify::providers::image::OciContainerImageResolverOptions`](providers-image.md#type-alias-ocicontainerimageresolveroptions) |
| `OFFICIAL_STELLAR_IMAGE_POLICY_ID` | [`stellar_colibri_verify::core::policy::OFFICIAL_STELLAR_IMAGE_POLICY_ID`](core-policy.md#constant-official_stellar_image_policy_id) |
| `OfficialStellarImagePolicy` | [`stellar_colibri_verify::core::policy::OfficialStellarImagePolicy`](core-policy.md#struct-officialstellarimagepolicy) |
| `OfficialStellarImagePolicyOptions` | [`stellar_colibri_verify::core::policy::OfficialStellarImagePolicyOptions`](core-policy.md#type-alias-officialstellarimagepolicyoptions) |
| `OutOfBandBuildRecipe` | [`stellar_colibri_verify::core::OutOfBandBuildRecipe`](core.md#struct-outofbandbuildrecipe) |
| `parse_container_image_reference` | [`stellar_colibri_verify::core::policy::parse_container_image_reference`](core-policy.md#function-parse_container_image_reference) |
| `parse_contract_metadata` | [`stellar_colibri_verify::processes::parse_contract_metadata`](processes.md#function-parse_contract_metadata) |
| `parse_out_of_band_recipe` | [`stellar_colibri_verify::core::parse_out_of_band_recipe`](core.md#function-parse_out_of_band_recipe) |
| `parse_sep58_recipe` | [`stellar_colibri_verify::core::parse_sep58_recipe`](core.md#function-parse_sep58_recipe) |
| `ParseContractMetadataInput` | [`stellar_colibri_verify::processes::ParseContractMetadataInput`](processes.md#type-alias-parsecontractmetadatainput) |
| `ParseContractMetadataOutput` | [`stellar_colibri_verify::processes::ParseContractMetadataOutput`](processes.md#type-alias-parsecontractmetadataoutput) |
| `ParsedMetadata` | [`stellar_colibri_verify::processes::ParsedMetadata`](processes.md#struct-parsedmetadata) |
| `PinnedAddressHttpTransport` | [`stellar_colibri_verify::providers::source::PinnedAddressHttpTransport`](providers-source.md#struct-pinnedaddresshttptransport) |
| `PinnedHttpClient` | [`stellar_colibri_verify::providers::source::PinnedHttpClient`](providers-source.md#struct-pinnedhttpclient) |
| `PinnedHttpRequest` | [`stellar_colibri_verify::providers::source::PinnedHttpRequest`](providers-source.md#struct-pinnedhttprequest) |
| `PinnedHttpResource` | [`stellar_colibri_verify::providers::source::PinnedHttpResource`](providers-source.md#struct-pinnedhttpresource) |
| `policy` | [`stellar_colibri_verify::core::policy`](core-policy.md) |
| `PolicyCheck` | [`stellar_colibri_verify::core::policy::PolicyCheck`](core-policy.md#struct-policycheck) |
| `PolicyDecision` | [`stellar_colibri_verify::core::policy::PolicyDecision`](core-policy.md#struct-policydecision) |
| `PullPolicy` | [`stellar_colibri_verify::runners::PullPolicy`](runners.md#enum-pullpolicy) |
| `read_build_artifact_candidate` | [`stellar_colibri_verify::artifacts::read_build_artifact_candidate`](artifacts.md#function-read_build_artifact_candidate) |
| `RECIPE_TO_SOURCE_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::RECIPE_TO_SOURCE_CONNECTOR_ID`](pipelines-connectors.md#constant-recipe_to_source_connector_id) |
| `RecipeProvenance` | [`stellar_colibri_verify::core::RecipeProvenance`](core.md#enum-recipeprovenance) |
| `record_verification_log` | [`stellar_colibri_verify::reporting::record_verification_log`](reporting.md#function-record_verification_log) |
| `RecordVerificationLogInput` | [`stellar_colibri_verify::reporting::RecordVerificationLogInput`](reporting.md#struct-recordverificationloginput) |
| `redact_contract_build_verification_input` | [`stellar_colibri_verify::core::redact_contract_build_verification_input`](core.md#function-redact_contract_build_verification_input) |
| `redact_source_url` | [`stellar_colibri_verify::providers::source::redact_source_url`](providers-source.md#function-redact_source_url) |
| `redact_url_credentials` | [`stellar_colibri_verify::core::redact_url_credentials`](core.md#function-redact_url_credentials) |
| `render_text_event` | [`stellar_colibri_verify::reporting::render_text_event`](reporting.md#function-render_text_event) |
| `requested_recipe` | [`stellar_colibri_verify::processes::requested_recipe`](processes.md#function-requested_recipe) |
| `resolve_archive_destination` | [`stellar_colibri_verify::archive::resolve_archive_destination`](archive.md#function-resolve_archive_destination) |
| `resolve_build_image` | [`stellar_colibri_verify::processes::resolve_build_image`](processes.md#function-resolve_build_image) |
| `resolve_container_image` | [`stellar_colibri_verify::providers::image::resolve_container_image`](providers-image.md#function-resolve_container_image) |
| `resolve_docker_options` | [`stellar_colibri_verify::runners::resolve_docker_options`](runners.md#function-resolve_docker_options) |
| `resolve_source_archive` | [`stellar_colibri_verify::processes::resolve_source_archive`](processes.md#function-resolve_source_archive) |
| `resolve_verification_target` | [`stellar_colibri_verify::processes::resolve_verification_target`](processes.md#function-resolve_verification_target) |
| `ResolveBuildImageInput` | [`stellar_colibri_verify::processes::ResolveBuildImageInput`](processes.md#type-alias-resolvebuildimageinput) |
| `ResolveBuildImageOutput` | [`stellar_colibri_verify::processes::ResolveBuildImageOutput`](processes.md#type-alias-resolvebuildimageoutput) |
| `ResolvedBuildImage` | [`stellar_colibri_verify::processes::ResolvedBuildImage`](processes.md#struct-resolvedbuildimage) |
| `ResolvedSource` | [`stellar_colibri_verify::processes::ResolvedSource`](processes.md#struct-resolvedsource) |
| `ResolvedSourceContent` | [`stellar_colibri_verify::archive::ResolvedSourceContent`](archive.md#enum-resolvedsourcecontent) |
| `ResolvedVerificationSource` | [`stellar_colibri_verify::archive::ResolvedVerificationSource`](archive.md#struct-resolvedverificationsource) |
| `ResolvedVerificationTarget` | [`stellar_colibri_verify::providers::target::ResolvedVerificationTarget`](providers-target.md#enum-resolvedverificationtarget) |
| `ResolveSourceArchiveInput` | [`stellar_colibri_verify::processes::ResolveSourceArchiveInput`](processes.md#type-alias-resolvesourcearchiveinput) |
| `ResolveSourceArchiveOutput` | [`stellar_colibri_verify::processes::ResolveSourceArchiveOutput`](processes.md#type-alias-resolvesourcearchiveoutput) |
| `ResolveVerificationTargetInput` | [`stellar_colibri_verify::processes::ResolveVerificationTargetInput`](processes.md#type-alias-resolveverificationtargetinput) |
| `ResolveVerificationTargetOutput` | [`stellar_colibri_verify::processes::ResolveVerificationTargetOutput`](processes.md#type-alias-resolveverificationtargetoutput) |
| `retrieve_pinned_http_resource` | [`stellar_colibri_verify::providers::source::retrieve_pinned_http_resource`](providers-source.md#function-retrieve_pinned_http_resource) |
| `select_build_artifact` | [`stellar_colibri_verify::processes::select_build_artifact`](processes.md#function-select_build_artifact) |
| `select_build_artifact_candidate` | [`stellar_colibri_verify::artifacts::select_build_artifact_candidate`](artifacts.md#function-select_build_artifact_candidate) |
| `SelectBuildArtifactInput` | [`stellar_colibri_verify::processes::SelectBuildArtifactInput`](processes.md#type-alias-selectbuildartifactinput) |
| `SelectBuildArtifactOutput` | [`stellar_colibri_verify::processes::SelectBuildArtifactOutput`](processes.md#type-alias-selectbuildartifactoutput) |
| `SelectedBuildArtifact` | [`stellar_colibri_verify::processes::SelectedBuildArtifact`](processes.md#struct-selectedbuildartifact) |
| `serialize_build_verification_error` | [`stellar_colibri_verify::reporting::serialize_build_verification_error`](reporting.md#function-serialize_build_verification_error) |
| `sha256_hex` | [`stellar_colibri_verify::core::sha256_hex`](core.md#function-sha256_hex) |
| `source` | [`stellar_colibri_verify::providers::source`](providers-source.md) |
| `SOURCE_TO_IMAGE_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::SOURCE_TO_IMAGE_CONNECTOR_ID`](pipelines-connectors.md#constant-source_to_image_connector_id) |
| `SourceAddressResolver` | [`stellar_colibri_verify::providers::source::SourceAddressResolver`](providers-source.md#trait-sourceaddressresolver) |
| `SourceContent` | [`stellar_colibri_verify::core::SourceContent`](core.md#enum-sourcecontent) |
| `SourceHeaders` | [`stellar_colibri_verify::providers::source::SourceHeaders`](providers-source.md#type-alias-sourceheaders) |
| `SourceHeadersForUrl` | [`stellar_colibri_verify::providers::source::SourceHeadersForUrl`](providers-source.md#type-alias-sourceheadersforurl) |
| `SourceHttpResponse` | [`stellar_colibri_verify::providers::source::SourceHttpResponse`](providers-source.md#struct-sourcehttpresponse) |
| `SourceHttpTransport` | [`stellar_colibri_verify::providers::source::SourceHttpTransport`](providers-source.md#trait-sourcehttptransport) |
| `SourceHttpTransportInput` | [`stellar_colibri_verify::providers::source::SourceHttpTransportInput`](providers-source.md#struct-sourcehttptransportinput) |
| `SourceKind` | [`stellar_colibri_verify::core::SourceKind`](core.md#enum-sourcekind) |
| `SourceRetrievalFacts` | [`stellar_colibri_verify::core::policy::SourceRetrievalFacts`](core-policy.md#struct-sourceretrievalfacts) |
| `SourceRetrievalPolicy` | [`stellar_colibri_verify::core::policy::SourceRetrievalPolicy`](core-policy.md#trait-sourceretrievalpolicy) |
| `StellarVerificationTargetResolver` | [`stellar_colibri_verify::providers::target::StellarVerificationTargetResolver`](providers-target.md#struct-stellarverificationtargetresolver) |
| `SystemSourceAddressResolver` | [`stellar_colibri_verify::providers::source::SystemSourceAddressResolver`](providers-source.md#struct-systemsourceaddressresolver) |
| `TagEvidence` | [`stellar_colibri_verify::core::TagEvidence`](core.md#struct-tagevidence) |
| `target` | [`stellar_colibri_verify::providers::target`](providers-target.md) |
| `TARGET_TO_METADATA_CONNECTOR_ID` | [`stellar_colibri_verify::pipelines::connectors::TARGET_TO_METADATA_CONNECTOR_ID`](pipelines-connectors.md#constant-target_to_metadata_connector_id) |
| `TargetKind` | [`stellar_colibri_verify::core::TargetKind`](core.md#enum-targetkind) |
| `validate_build_recipe` | [`stellar_colibri_verify::processes::validate_build_recipe`](processes.md#function-validate_build_recipe) |
| `ValidateBuildRecipeInput` | [`stellar_colibri_verify::processes::ValidateBuildRecipeInput`](processes.md#type-alias-validatebuildrecipeinput) |
| `ValidateBuildRecipeOutput` | [`stellar_colibri_verify::processes::ValidateBuildRecipeOutput`](processes.md#type-alias-validatebuildrecipeoutput) |
| `ValidatedRecipe` | [`stellar_colibri_verify::processes::ValidatedRecipe`](processes.md#struct-validatedrecipe) |
| `verification_error_codes` | [`stellar_colibri_verify::core::verification_error_codes`](core.md#function-verification_error_codes) |
| `VerificationArchiveEntry` | [`stellar_colibri_verify::archive::VerificationArchiveEntry`](archive.md#struct-verificationarchiveentry) |
| `VerificationArchiveExtractor` | [`stellar_colibri_verify::archive::VerificationArchiveExtractor`](archive.md#trait-verificationarchiveextractor) |
| `VerificationArchiveExtractorInput` | [`stellar_colibri_verify::archive::VerificationArchiveExtractorInput`](archive.md#struct-verificationarchiveextractorinput) |
| `VerificationArchiveExtractorOutput` | [`stellar_colibri_verify::archive::VerificationArchiveExtractorOutput`](archive.md#struct-verificationarchiveextractoroutput) |
| `VerificationArchiveFormat` | [`stellar_colibri_verify::core::VerificationArchiveFormat`](core.md#enum-verificationarchiveformat) |
| `VerificationArtifactEvidence` | [`stellar_colibri_verify::core::VerificationArtifactEvidence`](core.md#struct-verificationartifactevidence) |
| `VerificationConnector` | [`stellar_colibri_verify::pipelines::connectors::VerificationConnector`](pipelines-connectors.md#type-alias-verificationconnector) |
| `VerificationEvidenceDocument` | [`stellar_colibri_verify::reporting::VerificationEvidenceDocument`](reporting.md#trait-verificationevidencedocument) |
| `VerificationEvidencePatch` | [`stellar_colibri_verify::core::VerificationEvidencePatch`](core.md#struct-verificationevidencepatch) |
| `VerificationExecutionEvidence` | [`stellar_colibri_verify::core::VerificationExecutionEvidence`](core.md#struct-verificationexecutionevidence) |
| `VerificationExternalReferenceEvidence` | [`stellar_colibri_verify::core::VerificationExternalReferenceEvidence`](core.md#struct-verificationexternalreferenceevidence) |
| `VerificationImageEvidence` | [`stellar_colibri_verify::core::VerificationImageEvidence`](core.md#struct-verificationimageevidence) |
| `VerificationLedgerObservationEvidence` | [`stellar_colibri_verify::core::VerificationLedgerObservationEvidence`](core.md#struct-verificationledgerobservationevidence) |
| `VerificationLogEvent` | [`stellar_colibri_verify::core::VerificationLogEvent`](core.md#struct-verificationlogevent) |
| `VerificationLogFormat` | [`stellar_colibri_verify::reporting::VerificationLogFormat`](reporting.md#enum-verificationlogformat) |
| `VerificationLogger` | [`stellar_colibri_verify::reporting::VerificationLogger`](reporting.md#trait-verificationlogger) |
| `VerificationLogging` | [`stellar_colibri_verify::reporting::VerificationLogging`](reporting.md#struct-verificationlogging) |
| `VerificationMetadataEvidence` | [`stellar_colibri_verify::core::VerificationMetadataEvidence`](core.md#struct-verificationmetadataevidence) |
| `VerificationNetwork` | [`stellar_colibri_verify::providers::target::VerificationNetwork`](providers-target.md#enum-verificationnetwork) |
| `VerificationNetworkEvidence` | [`stellar_colibri_verify::core::VerificationNetworkEvidence`](core.md#struct-verificationnetworkevidence) |
| `VerificationPolicy` | [`stellar_colibri_verify::core::policy::VerificationPolicy`](core-policy.md#struct-verificationpolicy) |
| `VerificationProcessInput` | [`stellar_colibri_verify::processes::VerificationProcessInput`](processes.md#struct-verificationprocessinput) |
| `VerificationRecipeEvidence` | [`stellar_colibri_verify::core::VerificationRecipeEvidence`](core.md#struct-verificationrecipeevidence) |
| `VerificationSource` | [`stellar_colibri_verify::core::VerificationSource`](core.md#enum-verificationsource) |
| `VerificationSourceEvidence` | [`stellar_colibri_verify::core::VerificationSourceEvidence`](core.md#struct-verificationsourceevidence) |
| `VerificationSourceProvider` | [`stellar_colibri_verify::providers::source::VerificationSourceProvider`](providers-source.md#trait-verificationsourceprovider) |
| `VerificationSourceProviderInput` | [`stellar_colibri_verify::providers::source::VerificationSourceProviderInput`](providers-source.md#struct-verificationsourceproviderinput) |
| `VerificationState` | [`stellar_colibri_verify::core::VerificationState`](core.md#enum-verificationstate) |
| `VerificationStatus` | [`stellar_colibri_verify::core::VerificationStatus`](core.md#enum-verificationstatus) |
| `VerificationStep` | [`stellar_colibri_verify::pipelines::VerificationStep`](pipelines.md#struct-verificationstep) |
| `VerificationTarget` | [`stellar_colibri_verify::core::VerificationTarget`](core.md#enum-verificationtarget) |
| `VerificationTargetData` | [`stellar_colibri_verify::processes::VerificationTargetData`](processes.md#struct-verificationtargetdata) |
| `VerificationTargetEvidence` | [`stellar_colibri_verify::core::VerificationTargetEvidence`](core.md#struct-verificationtargetevidence) |
| `VerificationTargetResolver` | [`stellar_colibri_verify::providers::target::VerificationTargetResolver`](providers-target.md#trait-verificationtargetresolver) |
| `VersionInfo` | [`stellar_colibri_verify::core::VersionInfo`](core.md#struct-versioninfo) |
| `WasmComparison` | [`stellar_colibri_verify::core::WasmComparison`](core.md#struct-wasmcomparison) |
| `write_verification_evidence` | [`stellar_colibri_verify::reporting::write_verification_evidence`](reporting.md#function-write_verification_evidence) |
| `write_verification_logs` | [`stellar_colibri_verify::reporting::write_verification_logs`](reporting.md#function-write_verification_logs) |

## Type alias BuildVerificationError

Shared domain error with build-specific `BLDV` codes.

`pub type BuildVerificationError = ColibriError;` · [Source](../../../stellar-colibri-verify/src/lib.rs#L14)

## Struct BuildVerificationPipelineDependencies

Fully resolved adapters and policies for a Convee verification pipeline.

`pub struct BuildVerificationPipelineDependencies` · [Source](../../../stellar-colibri-verify/src/dependencies.rs#L58)

| Public field | Behavior |
| --- | --- |
| [`target_resolver: Arc<dyn VerificationTargetResolver>`](../../../stellar-colibri-verify/src/dependencies.rs#L60) | Retrieve the target Wasm and its origin information. |
| [`source_provider: Arc<dyn VerificationSourceProvider>`](../../../stellar-colibri-verify/src/dependencies.rs#L62) | Locate and load the requested source. |
| [`image_resolver: Arc<dyn ContainerImageResolver>`](../../../stellar-colibri-verify/src/dependencies.rs#L64) | Resolve the requested builder to a specific image. |
| [`policy: VerificationPolicy`](../../../stellar-colibri-verify/src/dependencies.rs#L66) | Decide whether the command, options, image and source are allowed. |
| [`archive_extractor: Arc<dyn VerificationArchiveExtractor>`](../../../stellar-colibri-verify/src/dependencies.rs#L68) | Populate the workspace with the resolved source tree. |
| [`runner: Arc<dyn ContractBuildRunner>`](../../../stellar-colibri-verify/src/dependencies.rs#L70) | Execute the approved builder in the prepared workspace. |
| [`artifact_collector: Arc<dyn BuildArtifactCollector>`](../../../stellar-colibri-verify/src/dependencies.rs#L72) | Identify Wasm artifacts that changed during the build. |
| [`allow_build_network: bool`](../../../stellar-colibri-verify/src/dependencies.rs#L74) | Explicit permission for the build container to use the network. |
| [`network_evidence: Option<VerificationNetworkEvidence>`](../../../stellar-colibri-verify/src/dependencies.rs#L76) | Description of the RPC network for the verification record. |
| [`workspace: Arc<dyn ContractBuildWorkspace>`](../../../stellar-colibri-verify/src/dependencies.rs#L78) | Owner of per-run temporary directories. |
| [`runtime: VerificationProcessRuntime`](../../../stellar-colibri-verify/src/dependencies.rs#L80) | Runtime settings shared across the process chain. |

## Import codes

Re-export of [`stellar_colibri::error::codes`](../runtime/error-codes.md). Both import paths refer to the same definition. [Import](../../../stellar-colibri-verify/src/lib.rs#L10)

## Import ColibriError

Re-export of [`stellar_colibri::ColibriError`](../runtime/error.md#struct-colibrierror). Both import paths refer to the same definition. [Import](../../../stellar-colibri-verify/src/lib.rs#L10)

## Struct ContractBuildVerifier

Reusable verifier with a customizable Convee pipeline. Initialize the verifier once with the policies and adapters allowed by your application. Validating the pipeline does not execute a build. Calling `Self::verify` can retrieve source and images and run a builder. Check the returned status before treating a completed request as a byte match.

`pub struct ContractBuildVerifier` · [Source](../../../stellar-colibri-verify/src/verifier.rs#L24)

| Public field | Behavior |
| --- | --- |
| [`verification_pipe: BuildVerificationPipeline`](../../../stellar-colibri-verify/src/verifier.rs#L26) | Inspect, decorate or replace the verification steps before running. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(options: ContractBuildVerifierOptions) -> Result<Self>`](../../../stellar-colibri-verify/src/verifier.rs#L33) | Validate options, configure adapters and register plugins in order. All budgets must be positive, including `max_redirects`, `max_log_bytes` and `max_log_events`. A zero returns `BLDV_000`. Use `crate::normalize_build_verification_limits` to check a policy offline. |
| [`pub async fn verify(&self, input: ContractBuildVerificationInput) -> Result<ContractBuildVerificationResult>`](../../../stellar-colibri-verify/src/verifier.rs#L43) | Run a typed build verification request. |
| [`pub async fn verify_json(&self, value: Value) -> Result<ContractBuildVerificationResult>`](../../../stellar-colibri-verify/src/verifier.rs#L50) | Validate a JSON request before running the same verification pipeline. |

**Conversions and other implementations**

- [`impl CliVerifier for ContractBuildVerifier`](../../../stellar-colibri-verify/src/cli/run.rs#L29)

## Struct ContractBuildVerifierOptions

Configure network access, policy and optional replacements for the default adapters.

`pub struct ContractBuildVerifierOptions` · [Source](../../../stellar-colibri-verify/src/dependencies.rs#L86)

[Default implementation](../../../stellar-colibri-verify/src/dependencies.rs#L85).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`plugins: Vec<Arc<dyn BuildVerificationPipelinePlugin>>`](../../../stellar-colibri-verify/src/dependencies.rs#L88) | `Vec::new()` | Ordered hooks to register on the pipeline and individual steps. |
| [`network: Option<VerificationNetwork>`](../../../stellar-colibri-verify/src/dependencies.rs#L90) | `None` | RPC configuration for deployed targets, optional for supplied Wasm. |
| [`target_resolver: Option<Arc<dyn VerificationTargetResolver>>`](../../../stellar-colibri-verify/src/dependencies.rs#L92) | `None` | Override how a target becomes a module and associated evidence. |
| [`source_provider: Option<Arc<dyn VerificationSourceProvider>>`](../../../stellar-colibri-verify/src/dependencies.rs#L94) | `None` | Replace local, HTTP and GitHub source resolution. |
| [`image_resolver: Option<Arc<dyn ContainerImageResolver>>`](../../../stellar-colibri-verify/src/dependencies.rs#L96) | `None` | Override container manifest lookup. |
| [`archive_extractor: Option<Arc<dyn VerificationArchiveExtractor>>`](../../../stellar-colibri-verify/src/dependencies.rs#L98) | `None` | Replace bounded source extraction. |
| [`artifact_collector: Option<Arc<dyn BuildArtifactCollector>>`](../../../stellar-colibri-verify/src/dependencies.rs#L100) | `None` | Replace pre-build snapshots and post-build artifact discovery. |
| [`runner: Option<Arc<dyn ContractBuildRunner>>`](../../../stellar-colibri-verify/src/dependencies.rs#L102) | `None` | Supply a custom execution backend. |
| [`policy: VerificationPolicy`](../../../stellar-colibri-verify/src/dependencies.rs#L104) | `VerificationPolicy::default()` | Command, option, source and image rules. |
| [`allow_build_network: bool`](../../../stellar-colibri-verify/src/dependencies.rs#L106) | `false` | Opt the build process into network access, disabled by default. |
| [`limits: BuildVerificationLimits`](../../../stellar-colibri-verify/src/dependencies.rs#L108) | `BuildVerificationLimits::default()` | Resource budgets, which must be positive. |
| [`logger: Option<Arc<dyn VerificationLogger>>`](../../../stellar-colibri-verify/src/dependencies.rs#L110) | `None` | Receive structured progress events. |
| [`strict_logger: bool`](../../../stellar-colibri-verify/src/dependencies.rs#L112) | `false` | Fail verification when the logger fails. |
| [`github_token: Option<Zeroizing<String>>`](../../../stellar-colibri-verify/src/dependencies.rs#L114) | `None` | Optional credential for the default provider's GitHub requests. |
| [`url_headers: SourceHeaders`](../../../stellar-colibri-verify/src/dependencies.rs#L116) | `SourceHeaders::default()` | Caller-supplied headers for URL sources. |
| [`docker: DockerBuildRunnerConfig`](../../../stellar-colibri-verify/src/dependencies.rs#L118) | `DockerBuildRunnerConfig::default()` | Container settings used by the default Docker runner. |
| [`transport: Option<Arc<dyn SourceHttpTransport>>`](../../../stellar-colibri-verify/src/dependencies.rs#L120) | `None` | Replace the HTTP transport for the built-in remote resolvers. |
| [`address_resolver: Option<Arc<dyn SourceAddressResolver>>`](../../../stellar-colibri-verify/src/dependencies.rs#L122) | `None` | Replace host resolution used to validate outbound destinations. |
| [`workspace: Option<Arc<dyn ContractBuildWorkspace>>`](../../../stellar-colibri-verify/src/dependencies.rs#L124) | `None` | Override temporary workspace allocation and cleanup. |
| [`now: Option<VerificationClock>`](../../../stellar-colibri-verify/src/dependencies.rs#L126) | `None` | Override UTC timestamps, for example when recording deterministic evidence. |

## Trait ContractBuildWorkspace

Allocate and reclaim a disposable build root for each execution.

`pub trait ContractBuildWorkspace: Send + Sync` · [Source](../../../stellar-colibri-verify/src/dependencies.rs#L9)

| Method | Behavior |
| --- | --- |
| [`async fn make_temp_dir(&self) -> Result<TempDir>`](../../../stellar-colibri-verify/src/dependencies.rs#L11) | Create a new, empty workspace and return its ownership guard. |
| [`async fn remove(&self, dir: TempDir) -> Result<()>`](../../../stellar-colibri-verify/src/dependencies.rs#L13) | Release the workspace and report any cleanup error. |

**Available implementations**

- [`impl ContractBuildWorkspace for SystemBuildWorkspace`](../../../stellar-colibri-verify/src/dependencies.rs#L19)

## Function create_default_build_verification_dependencies

Fill missing adapters and validate settings for the selected backends.

`pub fn create_default_build_verification_dependencies(options: ContractBuildVerifierOptions) -> Result<BuildVerificationPipelineDependencies>` · [Source](../../../stellar-colibri-verify/src/dependencies.rs#L145)

## Type alias CreateBuildVerificationPipelineArgs

Inputs needed to construct a verification pipeline.

`pub type CreateBuildVerificationPipelineArgs = BuildVerificationPipelineDependencies;` · [Source](../../../stellar-colibri-verify/src/dependencies.rs#L83)

## Import ErrorCode

Re-export of [`stellar_colibri::ErrorCode`](../runtime/error.md#struct-errorcode). Both import paths refer to the same definition. [Import](../../../stellar-colibri-verify/src/lib.rs#L10)

## Function normalize_build_verification_limits

Check resource bounds, including log and redirect limits, before building adapters.

`pub fn normalize_build_verification_limits(limits: BuildVerificationLimits) -> Result<BuildVerificationLimits>` · [Source](../../../stellar-colibri-verify/src/dependencies.rs#L129)

## Import Result

Re-export of [`stellar_colibri::Result`](../runtime/error.md#type-alias-result). Both import paths refer to the same definition. [Import](../../../stellar-colibri-verify/src/lib.rs#L10)

## Struct SystemBuildWorkspace

Uses the system temporary directory for each build.

`pub struct SystemBuildWorkspace;` · [Source](../../../stellar-colibri-verify/src/dependencies.rs#L17)

[Default implementation](../../../stellar-colibri-verify/src/dependencies.rs#L16).

**Conversions and other implementations**

- [`impl ContractBuildWorkspace for SystemBuildWorkspace`](../../../stellar-colibri-verify/src/dependencies.rs#L19)

## Function verification_timestamp

Return the current UTC time in RFC 3339 format.

`pub fn verification_timestamp() -> String` · [Source](../../../stellar-colibri-verify/src/lib.rs#L42)

## Type alias VerificationClock

Supply a deterministic RFC 3339 timestamp source to providers and processes.

`pub type VerificationClock = Arc<dyn Fn() -> String + Send + Sync>;` · [Source](../../../stellar-colibri-verify/src/lib.rs#L40)

## Struct VerificationProcessRuntime

Limits, logging and time source shared by all stages.

`pub struct VerificationProcessRuntime` · [Source](../../../stellar-colibri-verify/src/dependencies.rs#L39)

[Default implementation](../../../stellar-colibri-verify/src/dependencies.rs#L47).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`limits: BuildVerificationLimits`](../../../stellar-colibri-verify/src/dependencies.rs#L41) | `Default::default()` | Budgets for downloads, extraction, execution and evidence. |
| [`logging: VerificationLogging`](../../../stellar-colibri-verify/src/dependencies.rs#L43) | `Default::default()` | Destination and failure policy for progress events. |
| [`now: VerificationClock`](../../../stellar-colibri-verify/src/dependencies.rs#L45) | `Arc::new(verification_timestamp)` | Clock used to timestamp evidence. |

## Function verify_contract_build

Create a verifier for a single request and return the resulting report.

`pub async fn verify_contract_build(input: ContractBuildVerificationInput, options: ContractBuildVerifierOptions) -> Result<ContractBuildVerificationResult>` · [Source](../../../stellar-colibri-verify/src/verifier.rs#L57)
