use super::*;
use std::collections::BTreeMap;
/// Identity of the policy for digest-pinned Stellar CLI images.
pub const OFFICIAL_STELLAR_IMAGE_POLICY_ID: &str = "colibri.official-stellar-cli-image";

/// Fully qualified OCI reference split into registry, repository and digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContainerImageReference {
    /// Original reference including the requested digest.
    pub reference: String,
    /// Explicit registry host.
    pub registry: String,
    /// Image path within the registry.
    pub repository: String,
    /// Content identifier including the digest algorithm.
    pub digest: String,
}
pub(crate) fn valid_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}
pub(crate) fn valid_digest(value: &str) -> bool {
    value.strip_prefix("sha256:").is_some_and(valid_sha256)
}
fn reference_parts(s: &str) -> Option<(&str, &str, &str)> {
    let (registry, tail) = s.split_once('/')?;
    let (repository, digest) = tail.split_once('@')?;
    let full = registry == "localhost" || registry.contains(['.', ':']);
    (full
        && !registry.contains('@')
        && !repository.is_empty()
        && !s.contains(char::is_whitespace)
        && valid_digest(digest))
    .then_some((registry, repository, digest))
}
/// Require an explicit registry, repository and SHA-256 digest.
pub fn parse_container_image_reference(text: &str) -> Result<ContainerImageReference> {
    reference_parts(text)
        .map(|(registry, repository, digest)| ContainerImageReference {
            registry: registry.into(),
            repository: repository.into(),
            digest: digest.into(),
            reference: text.into(),
        })
        .ok_or_else(|| BLDV_016.error("Expected an explicit image registry and a sha256 digest"))
}

/// Reported provenance attributes. Presence and successful parsing are independent of
/// trust.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerImageProvenance {
    /// Whether a provenance statement was observed.
    pub present: bool,
    /// Whether its contents could be interpreted.
    pub parsed: bool,
    /// Reporting an attached statement never implies signature verification.
    pub signature_verified: bool,
    /// Predicate identifiers declared by the statements.
    pub predicate_types: Vec<String>,
    /// Subject hashes extracted from provenance.
    pub subject_digests: Vec<String>,
    /// Source repository identifiers observed in the statements.
    pub source_repositories: Vec<String>,
}
/// Availability and declared formats of software bills of materials.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContainerImageSbom {
    /// Whether an SBOM was observed.
    pub present: bool,
    /// Reported SBOM formats.
    pub formats: Vec<String>,
}
/// OCI artifact that refers to the selected image manifest.
#[skip_serializing_none]
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerImageReferrer {
    /// Digest of the attached manifest.
    pub digest: String,
    /// Manifest media type.
    pub media_type: String,
    /// Optional artifact type identifying its role.
    pub artifact_type: Option<String>,
    /// Annotations supplied by the registry.
    pub annotations: BTreeMap<String, String>,
}
/// Manifest, runtime configuration and attachment observations used for image policy
/// evaluation.
#[skip_serializing_none]
#[derive(Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerImageDetails {
    /// Full original image reference.
    pub reference: String,
    /// Registry from which the manifest was requested.
    pub registry: String,
    /// Requested repository path.
    pub repository: String,
    /// Digest in the build recipe.
    pub requested_digest: String,
    /// Digest of the resolved platform manifest.
    pub manifest_digest: String,
    /// Format of the selected manifest.
    pub manifest_media_type: String,
    /// Whether the provider selected a platform through an image index.
    pub resolved_through_index: bool,
    /// CPU architecture declared in the image configuration.
    pub architecture: Option<String>,
    /// Operating system declared in the image configuration.
    pub os: Option<String>,
    /// Content digest of the image configuration blob.
    pub config_digest: Option<String>,
    /// Container entrypoint in argument order.
    pub entrypoint: Option<Vec<String>>,
    /// Initial working directory declared by the image.
    pub working_directory: Option<String>,
    /// Image environment entries. Values are omitted from the evidence projection.
    #[serde(skip)]
    pub environment: Vec<String>,
    /// User configured by the image, when available.
    pub user: Option<String>,
    /// Rust toolchain associated with the image.
    pub rustup_toolchain: Option<String>,
    /// Attached OCI artifact descriptors.
    pub referrers: Vec<ContainerImageReferrer>,
    /// Parsed provenance observations and verification status.
    pub provenance: ContainerImageProvenance,
    /// Software inventory observations.
    pub sbom: ContainerImageSbom,
}
impl std::fmt::Debug for ContainerImageDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        json!(self).fmt(f)
    }
}
impl ContainerImageDetails {
    /// Recover the requested image identity for a preflight policy check.
    pub fn image_reference(&self) -> ContainerImageReference {
        ContainerImageReference {
            registry: self.registry.clone(),
            repository: self.repository.clone(),
            digest: self.requested_digest.clone(),
            reference: self.reference.clone(),
        }
    }
}
/// Two-phase policy applied before a registry lookup and after image inspection.
#[async_trait]
pub trait ContainerImagePolicy: Send + Sync {
    /// Check the untrusted reference before contacting the registry.
    async fn evaluate_reference(&self, image: &ContainerImageReference) -> Result<PolicyDecision>;
    /// Check the resolved platform, image settings and reported provenance.
    async fn evaluate(&self, details: &ContainerImageDetails) -> Result<PolicyDecision>;
}
/// Configurable trust root and configuration checks for an official Stellar CLI builder.
#[derive(Debug, Clone)]
pub struct OfficialStellarImagePolicy {
    /// Accepted registry, defaulting to `docker.io`.
    pub registry: String,
    /// Accepted image path, defaulting to `stellar/stellar-cli`.
    pub repository: String,
    /// Expected source repository when provenance statements are present.
    pub source_repository: String,
}
/// Configuration type for the official image policy.
pub type OfficialStellarImagePolicyOptions = OfficialStellarImagePolicy;
impl Default for OfficialStellarImagePolicy {
    fn default() -> Self {
        Self {
            registry: "docker.io".into(),
            repository: "stellar/stellar-cli".into(),
            source_repository: "https://github.com/stellar/stellar-cli-docker".into(),
        }
    }
}
fn supplied(s: &Option<String>) -> bool {
    s.as_deref().is_some_and(|s| !s.is_empty())
}
fn provenance_warnings(image: &ContainerImageDetails) -> Vec<String> {
    let mut warnings = vec![];
    if !image.provenance.present {
        warnings.push("No OCI provenance referrer was observed for the selected manifest.".into());
    } else if !image.provenance.signature_verified {
        warnings.push("The OCI provenance signature remains unverified.".into());
    }
    if !image.sbom.present {
        warnings.push("No OCI SBOM referrer was observed for the selected manifest.".into());
    }
    warnings
}
impl OfficialStellarImagePolicy {
    fn trust_root(&self, image: &ContainerImageReference) -> Vec<PolicyCheck> {
        vec![
            PolicyCheck::new(
                "image-trust-root",
                image.registry == self.registry && image.repository == self.repository,
            ),
            PolicyCheck::new("digest-pinned", valid_digest(&image.digest)),
        ]
    }
    fn provenance_checks(&self, image: &ContainerImageDetails) -> [PolicyCheck; 3] {
        let origin = &image.provenance;
        let digest = |v: &String| {
            v == &image.manifest_digest || format!("sha256:{v}") == image.manifest_digest
        };
        let source = |s: &String| {
            s.trim_end_matches('/')
                .eq_ignore_ascii_case(self.source_repository.trim_end_matches('/'))
        };
        [
            PolicyCheck::new("provenance-parsed", !origin.present || origin.parsed),
            PolicyCheck::new(
                "provenance-subject",
                !origin.present || origin.subject_digests.iter().any(digest),
            ),
            PolicyCheck::new(
                "provenance-source",
                !origin.present || origin.source_repositories.iter().any(source),
            ),
        ]
    }
}
#[async_trait]
impl ContainerImagePolicy for OfficialStellarImagePolicy {
    async fn evaluate_reference(&self, image: &ContainerImageReference) -> Result<PolicyDecision> {
        Ok(PolicyDecision::new(
            OFFICIAL_STELLAR_IMAGE_POLICY_ID,
            self.trust_root(image),
            "The registry, repository or digest does not match the configured trust root.",
        ))
    }
    async fn evaluate(&self, image: &ContainerImageDetails) -> Result<PolicyDecision> {
        let mut checks = self.trust_root(&image.image_reference());
        let platform =
            !image.resolved_through_index && supplied(&image.architecture) && supplied(&image.os);
        checks.extend([
            PolicyCheck::new(
                "digest-resolved",
                image.requested_digest == image.manifest_digest,
            ),
            PolicyCheck::new("single-platform-manifest", platform),
            PolicyCheck::new(
                "stellar-entrypoint",
                image
                    .entrypoint
                    .as_deref()
                    .is_some_and(|cmd| cmd == ["stellar"]),
            ),
            PolicyCheck::new(
                "source-workdir",
                image.working_directory.as_deref() == Some("/source"),
            ),
        ]);
        checks.extend(self.provenance_checks(image));
        let mut decision = PolicyDecision::new(
            OFFICIAL_STELLAR_IMAGE_POLICY_ID,
            checks,
            "The resolved image conflicts with the expected Stellar CLI image configuration.",
        );
        decision.warnings = provenance_warnings(image);
        Ok(decision)
    }
}
