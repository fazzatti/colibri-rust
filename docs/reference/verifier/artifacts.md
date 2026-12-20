# stellar_colibri_verify::artifacts

[API reference](../README.md) · [Select an artifact and interpret the report](../../guides/evidence.md)

Select the exact new or changed build artifact. Never choose an arbitrary result when several matching files are present.

## On this page

**Type alias** [`BuildArtifactSnapshot`](#type-alias-buildartifactsnapshot)

**Struct** [`BuildArtifactCandidate`](#struct-buildartifactcandidate) · [`DefaultBuildArtifactCollector`](#struct-defaultbuildartifactcollector)

**Trait** [`BuildArtifactCollector`](#trait-buildartifactcollector)

**Function** [`assert_safe_artifact_relative_path`](#function-assert_safe_artifact_relative_path) · [`read_build_artifact_candidate`](#function-read_build_artifact_candidate) · [`select_build_artifact_candidate`](#function-select_build_artifact_candidate)

## Function assert_safe_artifact_relative_path

Check that a relative file name is safe to use as an artifact path.

`pub fn assert_safe_artifact_relative_path(path: &str) -> Result<()>` · [Source](../../../stellar-colibri-verify/src/artifacts.rs#L67)

## Struct BuildArtifactCandidate

A new or changed build product eligible for comparison with the target.

`pub struct BuildArtifactCandidate` · [Source](../../../stellar-colibri-verify/src/artifacts.rs#L11)

| Public field | Behavior |
| --- | --- |
| [`path: String`](../../../stellar-colibri-verify/src/artifacts.rs#L13) | Path relative to the build's source directory. |
| [`bytes: Arc<[u8]>`](../../../stellar-colibri-verify/src/artifacts.rs#L15) | Complete module used for byte comparison. |
| [`size: usize`](../../../stellar-colibri-verify/src/artifacts.rs#L17) | Length of the module in bytes. |
| [`sha256: String`](../../../stellar-colibri-verify/src/artifacts.rs#L19) | Hex SHA-256 of the module. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(path: impl Into<String>, bytes: impl Into<Arc<[u8]>>) -> Self`](../../../stellar-colibri-verify/src/artifacts.rs#L23) | Measure the supplied bytes and calculate their digest. |
| [`pub fn evidence(&self) -> BuildArtifactCandidateEvidence`](../../../stellar-colibri-verify/src/artifacts.rs#L33) | Return a report entry that omits the module bytes. |

## Trait BuildArtifactCollector

Discover Wasm artifacts while excluding unchanged inputs.

`pub trait BuildArtifactCollector: Send + Sync` · [Source](../../../stellar-colibri-verify/src/artifacts.rs#L44)

| Method | Behavior |
| --- | --- |
| [`async fn snapshot(&self, root: &Path, limits: &BuildVerificationLimits) -> Result<BuildArtifactSnapshot>`](../../../stellar-colibri-verify/src/artifacts.rs#L46) | Record the eligible pre-build artifacts for this workspace. |
| [`async fn collect(&self, root: &Path, before: &BuildArtifactSnapshot, limits: &BuildVerificationLimits) -> Result<Vec<BuildArtifactCandidate>>`](../../../stellar-colibri-verify/src/artifacts.rs#L52) | Return new and modified candidates within the configured limits. |

**Available implementations**

- [`impl BuildArtifactCollector for DefaultBuildArtifactCollector`](../../../stellar-colibri-verify/src/artifacts.rs#L157)

## Type alias BuildArtifactSnapshot

Wasm digests by source-relative path before a build.

`pub type BuildArtifactSnapshot = BTreeMap<String, String>;` · [Source](../../../stellar-colibri-verify/src/artifacts.rs#L8)

## Struct DefaultBuildArtifactCollector

Walks the local source tree and orders changed Wasm modules by path.

`pub struct DefaultBuildArtifactCollector;` · [Source](../../../stellar-colibri-verify/src/artifacts.rs#L61)

[Default implementation](../../../stellar-colibri-verify/src/artifacts.rs#L60).

**Conversions and other implementations**

- [`impl BuildArtifactCollector for DefaultBuildArtifactCollector`](../../../stellar-colibri-verify/src/artifacts.rs#L157)

## Function read_build_artifact_candidate

Read a single candidate, checking the configured cap before allocation and during the read. A symbolic link cannot substitute for a contract.

`pub fn read_build_artifact_candidate(path: &Path, relative: &str, limits: &BuildVerificationLimits) -> Result<BuildArtifactCandidate>` · [Source](../../../stellar-colibri-verify/src/artifacts.rs#L97)

## Function select_build_artifact_candidate

Require one candidate matching the recipe's profile and optional package.

`pub fn select_build_artifact_candidate<'a>(candidates: &'a [BuildArtifactCandidate], recipe: &ContractBuildRecipe) -> Result<&'a BuildArtifactCandidate>` · [Source](../../../stellar-colibri-verify/src/artifacts.rs#L201)
