//! Resolve one immutable OCI manifest, its config and any attached evidence.
//! A parsed attestation never counts as a verified signature.
use super::*;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
mod attestations;
mod registry;
use registry::Registry;

const MANIFEST_ACCEPT: &str = concat!(
    "application/vnd.oci.image.manifest.v1+json, application/vnd.oci.image.index.v1+json, ",
    "application/vnd.docker.distribution.manifest.v2+json, application/vnd.docker.distribution.manifest.list.v2+json"
);
const INDEX_MEDIA_TYPE: &str = "application/vnd.oci.image.index.v1+json";

/// Convert a container image reference into evidence for a reproducible build.
#[async_trait]
pub trait ContainerImageResolver: Send + Sync {
    /// Resolve the registry manifest and associated metadata for this reference.
    async fn resolve(&self, reference: &str) -> Result<ContainerImageDetails>;
}
/// Resolve OCI images using address-pinned HTTP requests.
#[derive(Clone)]
pub struct OciContainerImageResolver {
    /// Policy, transport and address resolution for registry endpoints.
    pub client: PinnedHttpClient,
    /// Timeout per request in milliseconds.
    pub download_timeout_ms: u64,
    /// Maximum number of redirects for one resource.
    pub max_redirects: usize,
    /// Byte limit for a registry metadata response.
    pub max_metadata_bytes: usize,
    /// Upper bound on image referrers to consider.
    pub max_referrers: usize,
}
/// Configuration accepted by `resolve_container_image`.
pub type OciContainerImageResolverOptions = OciContainerImageResolver;
impl Default for OciContainerImageResolver {
    fn default() -> Self {
        let limits = DEFAULT_BUILD_VERIFICATION_LIMITS;
        Self {
            client: Default::default(),
            download_timeout_ms: limits.download_timeout_ms,
            max_redirects: limits.max_redirects,
            max_metadata_bytes: 16 * 1024 * 1024,
            max_referrers: 64,
        }
    }
}
/// Resolve an OCI reference using the supplied registry and resource settings.
pub async fn resolve_container_image(
    reference: &str,
    options: &OciContainerImageResolverOptions,
) -> Result<ContainerImageDetails> {
    options.resolve(reference).await
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Descriptor {
    media_type: Option<String>,
    digest: Option<String>,
    artifact_type: Option<String>,
    #[serde(default)]
    annotations: BTreeMap<String, String>,
}
impl Descriptor {
    fn digest(&self, code: ErrorCode) -> Result<&str> {
        self.digest
            .as_deref()
            .filter(|s| valid_digest(s))
            .ok_or_else(|| code.error("Missing or invalid OCI descriptor digest"))
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    media_type: Option<String>,
    config: Option<Descriptor>,
}
#[derive(Deserialize)]
struct ImageConfig {
    architecture: Option<String>,
    os: Option<String>,
    config: Option<RuntimeConfig>,
}
#[derive(Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RuntimeConfig {
    entrypoint: Option<Vec<String>>,
    working_dir: Option<String>,
    env: Option<Vec<String>>,
    user: Option<String>,
}
fn ensure_status(response: &PinnedHttpResource, code: ErrorCode) -> Result<()> {
    if !(200..300).contains(&response.status) {
        return Err(code.data(json!({"status":response.status,"url":response.requested_url})));
    }
    Ok(())
}
fn check_digest(data: &[u8], expected: &str, code: ErrorCode) -> Result<()> {
    let actual = format!("sha256:{}", sha256_hex(data));
    if actual != expected {
        return Err(code.data(json!({"expected":expected,"actual":actual})));
    }
    Ok(())
}
fn decode<T: DeserializeOwned>(bytes: &[u8], code: ErrorCode) -> Result<T> {
    serde_json::from_slice(bytes).map_err(|e| code.caused_by(e))
}
fn decode_manifest(response: PinnedHttpResource, expected: &str) -> Result<(String, Descriptor)> {
    ensure_status(&response, BLDV_018)?;
    let manifest: Manifest = decode(&response.bytes, BLDV_018)?;
    check_digest(&response.bytes, expected, BLDV_089)?;
    let media = manifest
        .media_type
        .or_else(|| {
            response
                .headers
                .get("content-type")
                .and_then(|s| s.split(';').next())
                .map(|s| s.trim().to_string())
        })
        .unwrap_or_default();
    if matches!(
        media.as_str(),
        INDEX_MEDIA_TYPE | "application/vnd.docker.distribution.manifest.list.v2+json"
    ) {
        return Err(BLDV_019.data(json!({"mediaType":media})));
    }
    manifest
        .config
        .map(|c| (media, c))
        .ok_or_else(|| BLDV_068.error("Image manifest omitted its config descriptor"))
}
async fn blob(
    client: &mut Registry<'_>,
    descriptor: &Descriptor,
    code: ErrorCode,
    mismatch: ErrorCode,
) -> Result<Vec<u8>> {
    let digest = descriptor.digest(code)?;
    let accept = descriptor
        .media_type
        .as_deref()
        .unwrap_or("application/octet-stream");
    let response = client
        .request(&format!("blobs/{digest}"), accept)
        .await
        .map_err(|e| if e.is(BLDV_105) { e } else { code.caused_by(e) })?;
    ensure_status(&response, code)?;
    check_digest(&response.bytes, digest, mismatch).map(|()| response.bytes)
}

#[async_trait]
impl ContainerImageResolver for OciContainerImageResolver {
    async fn resolve(&self, reference: &str) -> Result<ContainerImageDetails> {
        let parsed = parse_container_image_reference(reference)?;
        let mut registry = Registry::new(self, &parsed);
        let digest = &parsed.digest;
        let response = registry
            .request(&format!("manifests/{digest}"), MANIFEST_ACCEPT)
            .await?;
        let (media, descriptor) = decode_manifest(response, digest)?;
        let bytes = blob(&mut registry, &descriptor, BLDV_068, BLDV_090).await?;
        let config: ImageConfig = decode(&bytes, BLDV_068)?;
        let attached = attestations::resolve(&mut registry, digest, self.max_referrers).await?;
        let runtime = config.config.unwrap_or_default();
        let environment = runtime.env.unwrap_or_default();
        let toolchain = environment
            .iter()
            .find_map(|s| s.strip_prefix("RUSTUP_TOOLCHAIN="))
            .map(str::to_owned);
        Ok(ContainerImageDetails {
            reference: reference.into(),
            registry: parsed.registry,
            repository: parsed.repository,
            requested_digest: digest.clone(),
            manifest_digest: parsed.digest,
            manifest_media_type: media,
            resolved_through_index: false,
            architecture: config.architecture,
            os: config.os,
            config_digest: descriptor.digest,
            entrypoint: runtime.entrypoint,
            working_directory: runtime.working_dir,
            environment,
            user: runtime.user,
            rustup_toolchain: toolchain,
            referrers: attached.referrers,
            provenance: attached.provenance,
            sbom: attached.sbom,
        })
    }
}
