# stellar_colibri_verify::providers

[API reference](../README.md) · [Choose a target and a verification recipe](../../guides/verification.md)

Pluggable providers for targets, sources and container manifests.

## Modules

| Module | Purpose |
| --- | --- |
| [`image`](providers-image.md) | Resolve one immutable OCI manifest, its config and any attached evidence. A parsed attestation never counts as a verified signature. |
| [`source`](providers-source.md) | Bounded source downloads. Every redirect gets a fresh policy check against exactly the addresses used by the transport. |
| [`target`](providers-target.md) | Resolve local and ledger-backed verification targets. |

## Re-exports

| Also available here | Definition |
| --- | --- |
| `ArchiveVerificationSourceProvider` | [`stellar_colibri_verify::providers::source::ArchiveVerificationSourceProvider`](providers-source.md#struct-archiveverificationsourceprovider) |
| `build_pinned_source_request` | [`stellar_colibri_verify::providers::source::build_pinned_source_request`](providers-source.md#function-build_pinned_source_request) |
| `build_pinned_source_request_with` | [`stellar_colibri_verify::providers::source::build_pinned_source_request_with`](providers-source.md#function-build_pinned_source_request_with) |
| `collect_bounded_source_response` | [`stellar_colibri_verify::providers::source::collect_bounded_source_response`](providers-source.md#function-collect_bounded_source_response) |
| `collect_source_dns_addresses` | [`stellar_colibri_verify::providers::source::collect_source_dns_addresses`](providers-source.md#function-collect_source_dns_addresses) |
| `ContainerImageResolver` | [`stellar_colibri_verify::providers::image::ContainerImageResolver`](providers-image.md#trait-containerimageresolver) |
| `create_verification_ledger_entries` | [`stellar_colibri_verify::providers::target::create_verification_ledger_entries`](providers-target.md#function-create_verification_ledger_entries) |
| `decode_github_release_asset` | [`stellar_colibri_verify::providers::source::decode_github_release_asset`](providers-source.md#function-decode_github_release_asset) |
| `decode_github_revision` | [`stellar_colibri_verify::providers::source::decode_github_revision`](providers-source.md#function-decode_github_revision) |
| `DefaultVerificationSourceProvider` | [`stellar_colibri_verify::providers::source::DefaultVerificationSourceProvider`](providers-source.md#struct-defaultverificationsourceprovider) |
| `DefaultVerificationSourceProviderOptions` | [`stellar_colibri_verify::providers::source::DefaultVerificationSourceProviderOptions`](providers-source.md#type-alias-defaultverificationsourceprovideroptions) |
| `DefaultVerificationTargetResolver` | [`stellar_colibri_verify::providers::target::DefaultVerificationTargetResolver`](providers-target.md#struct-defaultverificationtargetresolver) |
| `FileVerificationSourceProvider` | [`stellar_colibri_verify::providers::source::FileVerificationSourceProvider`](providers-source.md#struct-fileverificationsourceprovider) |
| `GitHubVerificationSourceProvider` | [`stellar_colibri_verify::providers::source::GitHubVerificationSourceProvider`](providers-source.md#struct-githubverificationsourceprovider) |
| `GitHubVerificationSourceProviderOptions` | [`stellar_colibri_verify::providers::source::GitHubVerificationSourceProviderOptions`](providers-source.md#type-alias-githubverificationsourceprovideroptions) |
| `HttpVerificationSourceProvider` | [`stellar_colibri_verify::providers::source::HttpVerificationSourceProvider`](providers-source.md#struct-httpverificationsourceprovider) |
| `HttpVerificationSourceProviderOptions` | [`stellar_colibri_verify::providers::source::HttpVerificationSourceProviderOptions`](providers-source.md#type-alias-httpverificationsourceprovideroptions) |
| `normalize_source_response_headers` | [`stellar_colibri_verify::providers::source::normalize_source_response_headers`](providers-source.md#function-normalize_source_response_headers) |
| `normalize_verification_network` | [`stellar_colibri_verify::providers::target::normalize_verification_network`](providers-target.md#function-normalize_verification_network) |
| `NormalizedVerificationNetwork` | [`stellar_colibri_verify::providers::target::NormalizedVerificationNetwork`](providers-target.md#struct-normalizedverificationnetwork) |
| `OciContainerImageResolver` | [`stellar_colibri_verify::providers::image::OciContainerImageResolver`](providers-image.md#struct-ocicontainerimageresolver) |
| `OciContainerImageResolverOptions` | [`stellar_colibri_verify::providers::image::OciContainerImageResolverOptions`](providers-image.md#type-alias-ocicontainerimageresolveroptions) |
| `PinnedAddressHttpTransport` | [`stellar_colibri_verify::providers::source::PinnedAddressHttpTransport`](providers-source.md#struct-pinnedaddresshttptransport) |
| `PinnedHttpClient` | [`stellar_colibri_verify::providers::source::PinnedHttpClient`](providers-source.md#struct-pinnedhttpclient) |
| `PinnedHttpRequest` | [`stellar_colibri_verify::providers::source::PinnedHttpRequest`](providers-source.md#struct-pinnedhttprequest) |
| `PinnedHttpResource` | [`stellar_colibri_verify::providers::source::PinnedHttpResource`](providers-source.md#struct-pinnedhttpresource) |
| `redact_source_url` | [`stellar_colibri_verify::providers::source::redact_source_url`](providers-source.md#function-redact_source_url) |
| `resolve_container_image` | [`stellar_colibri_verify::providers::image::resolve_container_image`](providers-image.md#function-resolve_container_image) |
| `ResolvedVerificationTarget` | [`stellar_colibri_verify::providers::target::ResolvedVerificationTarget`](providers-target.md#enum-resolvedverificationtarget) |
| `retrieve_pinned_http_resource` | [`stellar_colibri_verify::providers::source::retrieve_pinned_http_resource`](providers-source.md#function-retrieve_pinned_http_resource) |
| `SourceAddressResolver` | [`stellar_colibri_verify::providers::source::SourceAddressResolver`](providers-source.md#trait-sourceaddressresolver) |
| `SourceHeaders` | [`stellar_colibri_verify::providers::source::SourceHeaders`](providers-source.md#type-alias-sourceheaders) |
| `SourceHeadersForUrl` | [`stellar_colibri_verify::providers::source::SourceHeadersForUrl`](providers-source.md#type-alias-sourceheadersforurl) |
| `SourceHttpResponse` | [`stellar_colibri_verify::providers::source::SourceHttpResponse`](providers-source.md#struct-sourcehttpresponse) |
| `SourceHttpTransport` | [`stellar_colibri_verify::providers::source::SourceHttpTransport`](providers-source.md#trait-sourcehttptransport) |
| `SourceHttpTransportInput` | [`stellar_colibri_verify::providers::source::SourceHttpTransportInput`](providers-source.md#struct-sourcehttptransportinput) |
| `StellarVerificationTargetResolver` | [`stellar_colibri_verify::providers::target::StellarVerificationTargetResolver`](providers-target.md#struct-stellarverificationtargetresolver) |
| `SystemSourceAddressResolver` | [`stellar_colibri_verify::providers::source::SystemSourceAddressResolver`](providers-source.md#struct-systemsourceaddressresolver) |
| `VerificationNetwork` | [`stellar_colibri_verify::providers::target::VerificationNetwork`](providers-target.md#enum-verificationnetwork) |
| `VerificationSourceProvider` | [`stellar_colibri_verify::providers::source::VerificationSourceProvider`](providers-source.md#trait-verificationsourceprovider) |
| `VerificationSourceProviderInput` | [`stellar_colibri_verify::providers::source::VerificationSourceProviderInput`](providers-source.md#struct-verificationsourceproviderinput) |
| `VerificationTargetResolver` | [`stellar_colibri_verify::providers::target::VerificationTargetResolver`](providers-target.md#trait-verificationtargetresolver) |
