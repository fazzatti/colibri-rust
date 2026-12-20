# stellar_colibri_verify::providers::image

[API reference](../README.md) · [Limit source, image and Docker access](../../guides/isolation.md)

Resolve one immutable OCI manifest, its config and any attached evidence. A parsed attestation never counts as a verified signature.

## On this page

**Type alias** [`OciContainerImageResolverOptions`](#type-alias-ocicontainerimageresolveroptions)

**Struct** [`OciContainerImageResolver`](#struct-ocicontainerimageresolver)

**Trait** [`ContainerImageResolver`](#trait-containerimageresolver)

**Function** [`resolve_container_image`](#function-resolve_container_image)

## Trait ContainerImageResolver

Convert a container image reference into evidence for a reproducible build.

`pub trait ContainerImageResolver: Send + Sync` · [Source](../../../stellar-colibri-verify/src/providers/image/mod.rs#L18)

| Method | Behavior |
| --- | --- |
| [`async fn resolve(&self, reference: &str) -> Result<ContainerImageDetails>`](../../../stellar-colibri-verify/src/providers/image/mod.rs#L20) | Resolve the registry manifest and associated metadata for this reference. |

**Available implementations**

- [`impl ContainerImageResolver for OciContainerImageResolver`](../../../stellar-colibri-verify/src/providers/image/mod.rs#L156)

## Struct OciContainerImageResolver

Resolve OCI images using address-pinned HTTP requests.

`pub struct OciContainerImageResolver` · [Source](../../../stellar-colibri-verify/src/providers/image/mod.rs#L24)

[Default implementation](../../../stellar-colibri-verify/src/providers/image/mod.rs#L38).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`client: PinnedHttpClient`](../../../stellar-colibri-verify/src/providers/image/mod.rs#L26) | `Default::default()` | Policy, transport and address resolution for registry endpoints. |
| [`download_timeout_ms: u64`](../../../stellar-colibri-verify/src/providers/image/mod.rs#L28) | `30_000` | Timeout per request in milliseconds. |
| [`max_redirects: usize`](../../../stellar-colibri-verify/src/providers/image/mod.rs#L30) | `5` | Maximum number of redirects for one resource. |
| [`max_metadata_bytes: usize`](../../../stellar-colibri-verify/src/providers/image/mod.rs#L32) | `16 * 1024 * 1024` | Byte limit for a registry metadata response. |
| [`max_referrers: usize`](../../../stellar-colibri-verify/src/providers/image/mod.rs#L34) | `64` | Upper bound on image referrers to consider. |

**Conversions and other implementations**

- [`impl ContainerImageResolver for OciContainerImageResolver`](../../../stellar-colibri-verify/src/providers/image/mod.rs#L156)

## Type alias OciContainerImageResolverOptions

Configuration accepted by `resolve_container_image`.

`pub type OciContainerImageResolverOptions = OciContainerImageResolver;` · [Source](../../../stellar-colibri-verify/src/providers/image/mod.rs#L37)

## Function resolve_container_image

Resolve an OCI reference using the supplied registry and resource settings.

`pub async fn resolve_container_image(reference: &str, options: &OciContainerImageResolverOptions) -> Result<ContainerImageDetails>` · [Source](../../../stellar-colibri-verify/src/providers/image/mod.rs#L51)
