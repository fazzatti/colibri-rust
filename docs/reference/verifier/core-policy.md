# stellar_colibri_verify::core::policy

[API reference](../README.md) · [Limit source, image and Docker access](../../guides/isolation.md)

Replaceable acceptance checks for commands, options, images and downloads.

## On this page

**Type alias** [`DefaultSourceRetrievalPolicyOptions`](#type-alias-defaultsourceretrievalpolicyoptions) · [`OfficialStellarImagePolicyOptions`](#type-alias-officialstellarimagepolicyoptions)

**Struct** [`ContainerImageDetails`](#struct-containerimagedetails) · [`ContainerImageProvenance`](#struct-containerimageprovenance) · [`ContainerImageReference`](#struct-containerimagereference) · [`ContainerImageReferrer`](#struct-containerimagereferrer) · [`ContainerImageSbom`](#struct-containerimagesbom) · [`DefaultBuildCommandPolicy`](#struct-defaultbuildcommandpolicy) · [`DefaultBuildOptionPolicy`](#struct-defaultbuildoptionpolicy) · [`DefaultSourceRetrievalPolicy`](#struct-defaultsourceretrievalpolicy) · [`OfficialStellarImagePolicy`](#struct-officialstellarimagepolicy) · [`PolicyCheck`](#struct-policycheck) · [`PolicyDecision`](#struct-policydecision) · [`SourceRetrievalFacts`](#struct-sourceretrievalfacts) · [`VerificationPolicy`](#struct-verificationpolicy)

**Trait** [`BuildCommandPolicy`](#trait-buildcommandpolicy) · [`BuildOptionPolicy`](#trait-buildoptionpolicy) · [`ContainerImagePolicy`](#trait-containerimagepolicy) · [`SourceRetrievalPolicy`](#trait-sourceretrievalpolicy)

**Function** [`create_default_verification_policy`](#function-create_default_verification_policy) · [`parse_container_image_reference`](#function-parse_container_image_reference)

**Constant** [`DEFAULT_BUILD_COMMAND_POLICY_ID`](#constant-default_build_command_policy_id) · [`DEFAULT_BUILD_OPTION_POLICY_ID`](#constant-default_build_option_policy_id) · [`DEFAULT_SOURCE_RETRIEVAL_POLICY_ID`](#constant-default_source_retrieval_policy_id) · [`OFFICIAL_STELLAR_IMAGE_POLICY_ID`](#constant-official_stellar_image_policy_id)

## Trait BuildCommandPolicy

Evaluate the ordered command arguments before running a build.

`pub trait BuildCommandPolicy: Send + Sync` · [Source](../../../stellar-colibri-verify/src/core/policy/command.rs#L20)

| Method | Behavior |
| --- | --- |
| [`async fn evaluate(&self, arguments: &[String]) -> Result<PolicyDecision>`](../../../stellar-colibri-verify/src/core/policy/command.rs#L22) | Return a structured acceptance decision for the proposed command. |

**Available implementations**

- [`impl BuildCommandPolicy for DefaultBuildCommandPolicy`](../../../stellar-colibri-verify/src/core/policy/command.rs#L35)

## Trait BuildOptionPolicy

Validate individual flags in the context of an already selected command.

`pub trait BuildOptionPolicy: Send + Sync` · [Source](../../../stellar-colibri-verify/src/core/policy/command.rs#L26)

| Method | Behavior |
| --- | --- |
| [`async fn evaluate(&self, options: &[String], arguments: &[String]) -> Result<PolicyDecision>`](../../../stellar-colibri-verify/src/core/policy/command.rs#L28) | Inspect ordered options and command arguments without shell expansion. |

**Available implementations**

- [`impl BuildOptionPolicy for DefaultBuildOptionPolicy`](../../../stellar-colibri-verify/src/core/policy/command.rs#L65)

## Struct ContainerImageDetails

Manifest, runtime configuration and attachment observations used for image policy evaluation.

`pub struct ContainerImageDetails` · [Source](../../../stellar-colibri-verify/src/core/policy/image.rs#L95)

[Default implementation](../../../stellar-colibri-verify/src/core/policy/image.rs#L93).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`reference: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L97) | `""` | Full original image reference. |
| [`registry: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L99) | `""` | Registry from which the manifest was requested. |
| [`repository: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L101) | `""` | Requested repository path. |
| [`requested_digest: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L103) | `""` | Digest in the build recipe. |
| [`manifest_digest: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L105) | `""` | Digest of the resolved platform manifest. |
| [`manifest_media_type: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L107) | `""` | Format of the selected manifest. |
| [`resolved_through_index: bool`](../../../stellar-colibri-verify/src/core/policy/image.rs#L109) | `false` | Whether the provider selected a platform through an image index. |
| [`architecture: Option<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L111) | `None` | CPU architecture declared in the image configuration. |
| [`os: Option<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L113) | `None` | Operating system declared in the image configuration. |
| [`config_digest: Option<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L115) | `None` | Content digest of the image configuration blob. |
| [`entrypoint: Option<Vec<String>>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L117) | `None` | Container entrypoint in argument order. |
| [`working_directory: Option<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L119) | `None` | Initial working directory declared by the image. |
| [`environment: Vec<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L122) | `Vec::new()` | Image environment entries. Values are omitted from the evidence projection. |
| [`user: Option<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L124) | `None` | User configured by the image, when available. |
| [`rustup_toolchain: Option<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L126) | `None` | Rust toolchain associated with the image. |
| [`referrers: Vec<ContainerImageReferrer>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L128) | `Vec::new()` | Attached OCI artifact descriptors. |
| [`provenance: ContainerImageProvenance`](../../../stellar-colibri-verify/src/core/policy/image.rs#L130) | `ContainerImageProvenance::default()` | Parsed provenance observations and verification status. |
| [`sbom: ContainerImageSbom`](../../../stellar-colibri-verify/src/core/policy/image.rs#L132) | `ContainerImageSbom::default()` | Software inventory observations. |

| Method | Behavior |
| --- | --- |
| [`pub fn image_reference(&self) -> ContainerImageReference`](../../../stellar-colibri-verify/src/core/policy/image.rs#L141) | Recover the requested image identity for a preflight policy check. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/policy/image.rs#L93) | Write the value through a Serde serializer. |

## Trait ContainerImagePolicy

Two-phase policy applied before a registry lookup and after image inspection.

`pub trait ContainerImagePolicy: Send + Sync` · [Source](../../../stellar-colibri-verify/src/core/policy/image.rs#L152)

| Method | Behavior |
| --- | --- |
| [`async fn evaluate_reference(&self, image: &ContainerImageReference) -> Result<PolicyDecision>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L154) | Check the untrusted reference before contacting the registry. |
| [`async fn evaluate(&self, details: &ContainerImageDetails) -> Result<PolicyDecision>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L156) | Check the resolved platform, image settings and reported provenance. |

**Available implementations**

- [`impl ContainerImagePolicy for OfficialStellarImagePolicy`](../../../stellar-colibri-verify/src/core/policy/image.rs#L227)

## Struct ContainerImageProvenance

Reported provenance attributes. Presence and successful parsing are independent of trust.

`pub struct ContainerImageProvenance` · [Source](../../../stellar-colibri-verify/src/core/policy/image.rs#L54)

[Default implementation](../../../stellar-colibri-verify/src/core/policy/image.rs#L52).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`present: bool`](../../../stellar-colibri-verify/src/core/policy/image.rs#L56) | `false` | Whether a provenance statement was observed. |
| [`parsed: bool`](../../../stellar-colibri-verify/src/core/policy/image.rs#L58) | `false` | Whether its contents could be interpreted. |
| [`signature_verified: bool`](../../../stellar-colibri-verify/src/core/policy/image.rs#L60) | `false` | Reporting an attached statement never implies signature verification. |
| [`predicate_types: Vec<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L62) | `Vec::new()` | Predicate identifiers declared by the statements. |
| [`subject_digests: Vec<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L64) | `Vec::new()` | Subject hashes extracted from provenance. |
| [`source_repositories: Vec<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L66) | `Vec::new()` | Source repository identifiers observed in the statements. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/policy/image.rs#L52) | Write the value through a Serde serializer. |

## Struct ContainerImageReference

Fully qualified OCI reference split into registry, repository and digest.

`pub struct ContainerImageReference` · [Source](../../../stellar-colibri-verify/src/core/policy/image.rs#L8)

| Public field | Behavior |
| --- | --- |
| [`reference: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L10) | Original reference including the requested digest. |
| [`registry: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L12) | Explicit registry host. |
| [`repository: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L14) | Image path within the registry. |
| [`digest: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L16) | Content identifier including the digest algorithm. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/policy/image.rs#L7) | Write the value through a Serde serializer. |

## Struct ContainerImageReferrer

OCI artifact that refers to the selected image manifest.

`pub struct ContainerImageReferrer` · [Source](../../../stellar-colibri-verify/src/core/policy/image.rs#L80)

[Default implementation](../../../stellar-colibri-verify/src/core/policy/image.rs#L78).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`digest: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L82) | `""` | Digest of the attached manifest. |
| [`media_type: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L84) | `""` | Manifest media type. |
| [`artifact_type: Option<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L86) | `None` | Optional artifact type identifying its role. |
| [`annotations: BTreeMap<String, String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L88) | `BTreeMap::new()` | Annotations supplied by the registry. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/policy/image.rs#L78) | Write the value through a Serde serializer. |

## Struct ContainerImageSbom

Availability and declared formats of software bills of materials.

`pub struct ContainerImageSbom` · [Source](../../../stellar-colibri-verify/src/core/policy/image.rs#L70)

[Default implementation](../../../stellar-colibri-verify/src/core/policy/image.rs#L69).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`present: bool`](../../../stellar-colibri-verify/src/core/policy/image.rs#L72) | `false` | Whether an SBOM was observed. |
| [`formats: Vec<String>`](../../../stellar-colibri-verify/src/core/policy/image.rs#L74) | `Vec::new()` | Reported SBOM formats. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/policy/image.rs#L69) | Write the value through a Serde serializer. |

## Function create_default_verification_policy

Create the standard set of command, option, image and source policies.

`pub fn create_default_verification_policy() -> VerificationPolicy` · [Source](../../../stellar-colibri-verify/src/core/policy/mod.rs#L108)

## Constant DEFAULT_BUILD_COMMAND_POLICY_ID

Identifier recorded by the default build command checker.

`pub const DEFAULT_BUILD_COMMAND_POLICY_ID: &str = "colibri.stellar-contract-build-command";` · [Source](../../../stellar-colibri-verify/src/core/policy/command.rs#L4)

## Constant DEFAULT_BUILD_OPTION_POLICY_ID

Identifier recorded by the default build option checker.

`pub const DEFAULT_BUILD_OPTION_POLICY_ID: &str = "colibri.stellar-contract-build-options";` · [Source](../../../stellar-colibri-verify/src/core/policy/command.rs#L6)

## Constant DEFAULT_SOURCE_RETRIEVAL_POLICY_ID

Default source policy identifier used in retrieval evidence.

`pub const DEFAULT_SOURCE_RETRIEVAL_POLICY_ID: &str = "colibri.https-public-source";` · [Source](../../../stellar-colibri-verify/src/core/policy/source.rs#L5)

## Struct DefaultBuildCommandPolicy

Accept exactly the two arguments `contract` and `build` in that order.

`pub struct DefaultBuildCommandPolicy;` · [Source](../../../stellar-colibri-verify/src/core/policy/command.rs#L33)

[Default implementation](../../../stellar-colibri-verify/src/core/policy/command.rs#L32).

**Conversions and other implementations**

- [`impl BuildCommandPolicy for DefaultBuildCommandPolicy`](../../../stellar-colibri-verify/src/core/policy/command.rs#L35)

## Struct DefaultBuildOptionPolicy

Check supported flags, singleton options and relative manifest paths.

`pub struct DefaultBuildOptionPolicy;` · [Source](../../../stellar-colibri-verify/src/core/policy/command.rs#L63)

[Default implementation](../../../stellar-colibri-verify/src/core/policy/command.rs#L62).

**Conversions and other implementations**

- [`impl BuildOptionPolicy for DefaultBuildOptionPolicy`](../../../stellar-colibri-verify/src/core/policy/command.rs#L65)

## Struct DefaultSourceRetrievalPolicy

Configurable protocol, address and host restrictions for retrieving sources.

`pub struct DefaultSourceRetrievalPolicy` · [Source](../../../stellar-colibri-verify/src/core/policy/source.rs#L26)

[Default implementation](../../../stellar-colibri-verify/src/core/policy/source.rs#L25).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`allow_http: bool`](../../../stellar-colibri-verify/src/core/policy/source.rs#L28) | `false` | Permit plaintext HTTP, disabled by default. |
| [`allow_private_network: bool`](../../../stellar-colibri-verify/src/core/policy/source.rs#L30) | `false` | Permit private and other restricted network destinations, disabled by default. |
| [`allowed_hosts: Vec<String>`](../../../stellar-colibri-verify/src/core/policy/source.rs#L32) | `Vec::new()` | Optional host allowlist. An empty list leaves the other checks in effect. |

**Conversions and other implementations**

- [`impl SourceRetrievalPolicy for DefaultSourceRetrievalPolicy`](../../../stellar-colibri-verify/src/core/policy/source.rs#L73)

## Type alias DefaultSourceRetrievalPolicyOptions

Configuration type for the default source policy.

`pub type DefaultSourceRetrievalPolicyOptions = DefaultSourceRetrievalPolicy;` · [Source](../../../stellar-colibri-verify/src/core/policy/source.rs#L35)

## Constant OFFICIAL_STELLAR_IMAGE_POLICY_ID

Identity of the policy for digest-pinned Stellar CLI images.

`pub const OFFICIAL_STELLAR_IMAGE_POLICY_ID: &str = "colibri.official-stellar-cli-image";` · [Source](../../../stellar-colibri-verify/src/core/policy/image.rs#L4)

## Struct OfficialStellarImagePolicy

Configurable trust root and configuration checks for an official Stellar CLI builder.

`pub struct OfficialStellarImagePolicy` · [Source](../../../stellar-colibri-verify/src/core/policy/image.rs#L160)

[Default implementation](../../../stellar-colibri-verify/src/core/policy/image.rs#L170).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`registry: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L162) | `"docker.io"` | Accepted registry, defaulting to `docker.io`. |
| [`repository: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L164) | `"stellar/stellar-cli"` | Accepted image path, defaulting to `stellar/stellar-cli`. |
| [`source_repository: String`](../../../stellar-colibri-verify/src/core/policy/image.rs#L166) | `"https://github.com/stellar/stellar-cli-docker"` | Expected source repository when provenance statements are present. |

**Conversions and other implementations**

- [`impl ContainerImagePolicy for OfficialStellarImagePolicy`](../../../stellar-colibri-verify/src/core/policy/image.rs#L227)

## Type alias OfficialStellarImagePolicyOptions

Configuration type for the official image policy.

`pub type OfficialStellarImagePolicyOptions = OfficialStellarImagePolicy;` · [Source](../../../stellar-colibri-verify/src/core/policy/image.rs#L169)

## Function parse_container_image_reference

Require an explicit registry, repository and SHA-256 digest.

`pub fn parse_container_image_reference(text: &str) -> Result<ContainerImageReference>` · [Source](../../../stellar-colibri-verify/src/core/policy/image.rs#L39)

## Struct PolicyCheck

One named condition supporting a policy decision.

`pub struct PolicyCheck` · [Source](../../../stellar-colibri-verify/src/core/policy/mod.rs#L14)

| Public field | Behavior |
| --- | --- |
| [`name: String`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L16) | Stable key describing the condition. |
| [`passed: bool`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L18) | Whether this condition held. |
| [`observed: Option<Value>`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L20) | Optional observed value suitable for evidence. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(name: impl Into<String>, passed: bool) -> Self`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L24) | Record a named check without the underlying value. |
| [`pub fn observed(self, value: Value) -> Self`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L33) | Include the observed value in the report. Exclude sensitive values. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L13) | Write the value through a Serde serializer. |

## Struct PolicyDecision

Evidence for an acceptance or rejection by a versioned policy.

`pub struct PolicyDecision` · [Source](../../../stellar-colibri-verify/src/core/policy/mod.rs#L40)

| Public field | Behavior |
| --- | --- |
| [`accepted: bool`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L42) | Whether verification may continue past this check. |
| [`policy: String`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L44) | Stable policy identifier. |
| [`version: String`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L46) | Revision of the decision rules. |
| [`checks: Vec<PolicyCheck>`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L48) | Individual evaluated conditions. |
| [`reasons: Vec<String>`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L50) | Explanations for rejection. |
| [`warnings: Vec<String>`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L52) | Nonfatal observations, including missing provenance. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(policy: impl Into<String>, checks: Vec<PolicyCheck>, rejection: &str) -> Self`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L56) | Accept only when all checks pass and record the supplied reason otherwise. |
| [`pub fn require(&self, code: ErrorCode, fallback: &str, data: Value) -> Result<()>`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L72) | Convert a rejection into the stage-specific error with diagnostic context. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L39) | Write the value through a Serde serializer. |

## Struct SourceRetrievalFacts

Per-request destination facts evaluated before downloading any bytes.

`pub struct SourceRetrievalFacts` · [Source](../../../stellar-colibri-verify/src/core/policy/source.rs#L9)

| Public field | Behavior |
| --- | --- |
| [`url: String`](../../../stellar-colibri-verify/src/core/policy/source.rs#L11) | Parsed destination, including any redirect target. |
| [`redirect: usize`](../../../stellar-colibri-verify/src/core/policy/source.rs#L13) | Whether this request follows a redirect. |
| [`resolved_addresses: Vec<String>`](../../../stellar-colibri-verify/src/core/policy/source.rs#L15) | Address set obtained for this hostname. |

## Trait SourceRetrievalPolicy

Decide which initial and redirected source destinations may be contacted.

`pub trait SourceRetrievalPolicy: Send + Sync` · [Source](../../../stellar-colibri-verify/src/core/policy/source.rs#L19)

| Method | Behavior |
| --- | --- |
| [`async fn evaluate(&self, facts: &SourceRetrievalFacts) -> Result<PolicyDecision>`](../../../stellar-colibri-verify/src/core/policy/source.rs#L21) | Inspect the URL and resolved addresses and return a versioned decision. |

**Available implementations**

- [`impl SourceRetrievalPolicy for DefaultSourceRetrievalPolicy`](../../../stellar-colibri-verify/src/core/policy/source.rs#L73)

## Struct VerificationPolicy

Policies can consult external trust services asynchronously. Defaults only examine supplied values. Each policy is independently replaceable.

`pub struct VerificationPolicy` · [Source](../../../stellar-colibri-verify/src/core/policy/mod.rs#L87)

[Default implementation](../../../stellar-colibri-verify/src/core/policy/mod.rs#L97).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`command: Arc<dyn BuildCommandPolicy>`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L89) | `Arc::new(DefaultBuildCommandPolicy)` | Command argument acceptance rule. |
| [`options: Arc<dyn BuildOptionPolicy>`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L91) | `Arc::new(DefaultBuildOptionPolicy)` | Build flags and their relationship to the accepted command. |
| [`image: Arc<dyn ContainerImagePolicy>`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L93) | `Arc::new(OfficialStellarImagePolicy::default())` | OCI reference and resolved image approval rules. |
| [`source: Arc<dyn SourceRetrievalPolicy>`](../../../stellar-colibri-verify/src/core/policy/mod.rs#L95) | `Arc::new(DefaultSourceRetrievalPolicy::default())` | Per-request source retrieval rule. |
