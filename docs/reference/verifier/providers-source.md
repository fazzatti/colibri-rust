# stellar_colibri_verify::providers::source

[API reference](../README.md) · [Limit source, image and Docker access](../../guides/isolation.md)

Bounded source downloads. Every redirect gets a fresh policy check against exactly the addresses used by the transport.

## On this page

**Type alias** [`DefaultVerificationSourceProviderOptions`](#type-alias-defaultverificationsourceprovideroptions) · [`GitHubVerificationSourceProviderOptions`](#type-alias-githubverificationsourceprovideroptions) · [`HttpVerificationSourceProviderOptions`](#type-alias-httpverificationsourceprovideroptions) · [`SourceHeaders`](#type-alias-sourceheaders) · [`SourceHeadersForUrl`](#type-alias-sourceheadersforurl)

**Struct** [`ArchiveVerificationSourceProvider`](#struct-archiveverificationsourceprovider) · [`DefaultVerificationSourceProvider`](#struct-defaultverificationsourceprovider) · [`FileVerificationSourceProvider`](#struct-fileverificationsourceprovider) · [`GitHubVerificationSourceProvider`](#struct-githubverificationsourceprovider) · [`HttpVerificationSourceProvider`](#struct-httpverificationsourceprovider) · [`PinnedAddressHttpTransport`](#struct-pinnedaddresshttptransport) · [`PinnedHttpClient`](#struct-pinnedhttpclient) · [`PinnedHttpRequest`](#struct-pinnedhttprequest) · [`PinnedHttpResource`](#struct-pinnedhttpresource) · [`SourceHttpResponse`](#struct-sourcehttpresponse) · [`SourceHttpTransportInput`](#struct-sourcehttptransportinput) · [`SystemSourceAddressResolver`](#struct-systemsourceaddressresolver) · [`VerificationSourceProviderInput`](#struct-verificationsourceproviderinput)

**Trait** [`SourceAddressResolver`](#trait-sourceaddressresolver) · [`SourceHttpTransport`](#trait-sourcehttptransport) · [`VerificationSourceProvider`](#trait-verificationsourceprovider)

**Function** [`build_pinned_source_request`](#function-build_pinned_source_request) · [`build_pinned_source_request_with`](#function-build_pinned_source_request_with) · [`collect_bounded_source_response`](#function-collect_bounded_source_response) · [`collect_source_dns_addresses`](#function-collect_source_dns_addresses) · [`decode_github_release_asset`](#function-decode_github_release_asset) · [`decode_github_revision`](#function-decode_github_revision) · [`normalize_source_response_headers`](#function-normalize_source_response_headers) · [`redact_source_url`](#function-redact_source_url) · [`retrieve_pinned_http_resource`](#function-retrieve_pinned_http_resource)

## Struct ArchiveVerificationSourceProvider

Read an archive supplied in memory.

`pub struct ArchiveVerificationSourceProvider;` · [Source](../../../stellar-colibri-verify/src/providers/source/local.rs#L5)

[Default implementation](../../../stellar-colibri-verify/src/providers/source/local.rs#L4).

**Conversions and other implementations**

- [`impl VerificationSourceProvider for ArchiveVerificationSourceProvider`](../../../stellar-colibri-verify/src/providers/source/local.rs#L20)

## Function build_pinned_source_request

Use the original authority for HTTP Host and TLS certificate validation. A client is scoped to one hop and does not use ambient proxies or redirects.

`pub fn build_pinned_source_request(input: &SourceHttpTransportInput) -> Result<RequestBuilder>` · [Source](../../../stellar-colibri-verify/src/providers/source/transport.rs#L87)

## Function build_pinned_source_request_with

Customize the TLS trust store while retaining address pinning and manual redirects.

`pub fn build_pinned_source_request_with(builder: ClientBuilder, input: &SourceHttpTransportInput) -> Result<RequestBuilder>` · [Source](../../../stellar-colibri-verify/src/providers/source/transport.rs#L93)

## Function collect_bounded_source_response

Read a stream of response chunks subject to an aggregate archive budget. An over-budget chunk is never appended. Stop polling the stream as soon as its budget is exhausted by an oversize chunk or a transport error.

`pub async fn collect_bounded_source_response<B: AsRef<[u8]>>(stream: impl Stream<Item = Result<B>>, maximum: usize) -> Result<Vec<u8>>` · [Source](../../../stellar-colibri-verify/src/providers/source/transport.rs#L124)

## Function collect_source_dns_addresses

Preserve lookup order and every failure when neither address family works.

`pub fn collect_source_dns_addresses(hostname: &str, results: impl IntoIterator<Item = Result<Vec<IpAddr>>>) -> Result<Vec<IpAddr>>` · [Source](../../../stellar-colibri-verify/src/providers/source/dns.rs#L10)

## Function decode_github_release_asset

Find a release asset by exact name and return its API URL.

`pub fn decode_github_release_asset(bytes: &[u8], repository: &str, tag: &str, asset: &str) -> Result<String>` · [Source](../../../stellar-colibri-verify/src/providers/source/github.rs#L34)

## Function decode_github_revision

Extract a complete lowercase commit ID from GitHub's revision response.

`pub fn decode_github_revision(bytes: &[u8], repository: &str, revision: &str) -> Result<String>` · [Source](../../../stellar-colibri-verify/src/providers/source/github.rs#L19)

## Struct DefaultVerificationSourceProvider

Select a local, HTTP or GitHub provider from the source kind.

`pub struct DefaultVerificationSourceProvider` · [Source](../../../stellar-colibri-verify/src/providers/source/mod.rs#L41)

[Default implementation](../../../stellar-colibri-verify/src/providers/source/mod.rs#L40).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`client: PinnedHttpClient`](../../../stellar-colibri-verify/src/providers/source/mod.rs#L43) | `PinnedHttpClient::default()` | Shared HTTP client for remote sources. |
| [`url_headers: SourceHeaders`](../../../stellar-colibri-verify/src/providers/source/mod.rs#L45) | `SourceHeaders::default()` | Static headers for explicit source URLs. |
| [`github_token: Option<Zeroizing<String>>`](../../../stellar-colibri-verify/src/providers/source/mod.rs#L47) | `None` | Optional credential for GitHub sources. |

**Conversions and other implementations**

- [`impl VerificationSourceProvider for DefaultVerificationSourceProvider`](../../../stellar-colibri-verify/src/providers/source/mod.rs#L52)

## Type alias DefaultVerificationSourceProviderOptions

Configuration for the built-in source dispatcher.

`pub type DefaultVerificationSourceProviderOptions = DefaultVerificationSourceProvider;` · [Source](../../../stellar-colibri-verify/src/providers/source/mod.rs#L50)

## Struct FileVerificationSourceProvider

Load a local archive or resolve a source directory.

`pub struct FileVerificationSourceProvider;` · [Source](../../../stellar-colibri-verify/src/providers/source/local.rs#L39)

[Default implementation](../../../stellar-colibri-verify/src/providers/source/local.rs#L38).

**Conversions and other implementations**

- [`impl VerificationSourceProvider for FileVerificationSourceProvider`](../../../stellar-colibri-verify/src/providers/source/local.rs#L72)

## Struct GitHubVerificationSourceProvider

Retrieve source from a repository revision or named release asset.

`pub struct GitHubVerificationSourceProvider` · [Source](../../../stellar-colibri-verify/src/providers/source/github.rs#L61)

[Default implementation](../../../stellar-colibri-verify/src/providers/source/github.rs#L60).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`client: PinnedHttpClient`](../../../stellar-colibri-verify/src/providers/source/github.rs#L63) | `PinnedHttpClient::default()` | Address-pinned client used for metadata and archive downloads. |
| [`token: Option<Zeroizing<String>>`](../../../stellar-colibri-verify/src/providers/source/github.rs#L65) | `None` | Optional credential for GitHub API requests. |

**Conversions and other implementations**

- [`impl VerificationSourceProvider for GitHubVerificationSourceProvider`](../../../stellar-colibri-verify/src/providers/source/github.rs#L159)

## Type alias GitHubVerificationSourceProviderOptions

Settings for loading GitHub sources.

`pub type GitHubVerificationSourceProviderOptions = GitHubVerificationSourceProvider;` · [Source](../../../stellar-colibri-verify/src/providers/source/github.rs#L68)

## Struct HttpVerificationSourceProvider

Download source archives from explicitly supplied URLs.

`pub struct HttpVerificationSourceProvider` · [Source](../../../stellar-colibri-verify/src/providers/source/http.rs#L244)

[Default implementation](../../../stellar-colibri-verify/src/providers/source/http.rs#L243).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`client: PinnedHttpClient`](../../../stellar-colibri-verify/src/providers/source/http.rs#L246) | `PinnedHttpClient::default()` | Client used to check every network destination. |
| [`headers: SourceHeaders`](../../../stellar-colibri-verify/src/providers/source/http.rs#L248) | `SourceHeaders::default()` | Static request headers for URL sources. |

**Conversions and other implementations**

- [`impl VerificationSourceProvider for HttpVerificationSourceProvider`](../../../stellar-colibri-verify/src/providers/source/http.rs#L253)

## Type alias HttpVerificationSourceProviderOptions

Settings for HTTP source retrieval.

`pub type HttpVerificationSourceProviderOptions = HttpVerificationSourceProvider;` · [Source](../../../stellar-colibri-verify/src/providers/source/http.rs#L251)

## Function normalize_source_response_headers

Join repeated text values with commas and omit non-text values.

`pub fn normalize_source_response_headers(headers: &HeaderMap) -> SourceHeaders` · [Source](../../../stellar-colibri-verify/src/providers/source/transport.rs#L8)

## Struct PinnedAddressHttpTransport

Uses reqwest with explicit addresses, no ambient proxies and manual redirects.

`pub struct PinnedAddressHttpTransport;` · [Source](../../../stellar-colibri-verify/src/providers/source/transport.rs#L53)

[Default implementation](../../../stellar-colibri-verify/src/providers/source/transport.rs#L52).

**Conversions and other implementations**

- [`impl SourceHttpTransport for PinnedAddressHttpTransport`](../../../stellar-colibri-verify/src/providers/source/transport.rs#L170)

## Struct PinnedHttpClient

Retrieve remote material with explicit address resolution and per-hop policy.

`pub struct PinnedHttpClient` · [Source](../../../stellar-colibri-verify/src/providers/source/http.rs#L9)

[Default implementation](../../../stellar-colibri-verify/src/providers/source/http.rs#L17).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`policy: Arc<dyn SourceRetrievalPolicy>`](../../../stellar-colibri-verify/src/providers/source/http.rs#L11) | `Arc::new(DefaultSourceRetrievalPolicy::default())` | Evaluate each URL and resolved address set before connecting. |
| [`transport: Arc<dyn SourceHttpTransport>`](../../../stellar-colibri-verify/src/providers/source/http.rs#L13) | `Arc::new(PinnedAddressHttpTransport)` | Send one request to approved destinations. |
| [`address_resolver: Arc<dyn SourceAddressResolver>`](../../../stellar-colibri-verify/src/providers/source/http.rs#L15) | `Arc::new(SystemSourceAddressResolver)` | Map hostnames to candidate IP addresses. |

| Method | Behavior |
| --- | --- |
| [`pub async fn retrieve(&self, input: PinnedHttpRequest<'_>) -> Result<PinnedHttpResource>`](../../../stellar-colibri-verify/src/providers/source/http.rs#L192) | Validate and pin every hop. Once the origin changes, static credentials are gone for the remainder of the chain, including a redirect back. |

## Struct PinnedHttpRequest

Bounded download request with redirect and authentication rules.

`pub struct PinnedHttpRequest<'a>` · [Source](../../../stellar-colibri-verify/src/providers/source/http.rs#L29)

| Public field | Behavior |
| --- | --- |
| [`headers_for_url: Option<SourceHeadersForUrl<'a>>`](../../../stellar-colibri-verify/src/providers/source/http.rs#L31) | Optional replacement for the static headers, responsible for checking each origin. |
| [`url: &'a str`](../../../stellar-colibri-verify/src/providers/source/http.rs#L33) | Initial absolute URL. |
| [`headers: SourceHeaders`](../../../stellar-colibri-verify/src/providers/source/http.rs#L35) | Static headers subject to credential removal across origins. |
| [`limits: &'a BuildVerificationLimits`](../../../stellar-colibri-verify/src/providers/source/http.rs#L37) | Per-hop time and redirect budgets. |
| [`max_bytes: usize`](../../../stellar-colibri-verify/src/providers/source/http.rs#L39) | Maximum accepted response body in bytes. |
| [`accept_status: fn(u16) -> bool`](../../../stellar-colibri-verify/src/providers/source/http.rs#L41) | Registry clients inspect authentication challenges and other status codes. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(url: &'a str, limits: &'a BuildVerificationLimits) -> Self`](../../../stellar-colibri-verify/src/providers/source/http.rs#L48) | Use the archive size bound and accept successful HTTP responses by default. |

## Struct PinnedHttpResource

Final response paired with its policy decision and redacted locators.

`pub struct PinnedHttpResource` · [Source](../../../stellar-colibri-verify/src/providers/source/http.rs#L60)

| Public field | Behavior |
| --- | --- |
| [`requested_url: String`](../../../stellar-colibri-verify/src/providers/source/http.rs#L62) | Original locator prepared for reporting. |
| [`final_url: String`](../../../stellar-colibri-verify/src/providers/source/http.rs#L64) | Reportable destination after following redirects. |
| [`status: u16`](../../../stellar-colibri-verify/src/providers/source/http.rs#L66) | Final HTTP response status. |
| [`headers: SourceHeaders`](../../../stellar-colibri-verify/src/providers/source/http.rs#L68) | Response headers, which may contain sensitive values. |
| [`bytes: Vec<u8>`](../../../stellar-colibri-verify/src/providers/source/http.rs#L70) | Bounded response payload. |
| [`policy: PolicyDecision`](../../../stellar-colibri-verify/src/providers/source/http.rs#L72) | Decision approving the final hop. |

## Function redact_source_url

Produce an evidence-safe representation of a source locator.

`pub fn redact_source_url(raw: &str) -> String` · [Source](../../../stellar-colibri-verify/src/providers/source/http.rs#L3)

## Function retrieve_pinned_http_resource

Follow a bounded request using the supplied policy, transport and resolver.

`pub async fn retrieve_pinned_http_resource(client: &PinnedHttpClient, input: PinnedHttpRequest<'_>) -> Result<PinnedHttpResource>` · [Source](../../../stellar-colibri-verify/src/providers/source/http.rs#L236)

## Trait SourceAddressResolver

Look up candidate destinations before applying retrieval policy.

`pub trait SourceAddressResolver: Send + Sync` · [Source](../../../stellar-colibri-verify/src/providers/source/dns.rs#L5)

| Method | Behavior |
| --- | --- |
| [`async fn resolve(&self, hostname: &str) -> Result<Vec<IpAddr>>`](../../../stellar-colibri-verify/src/providers/source/dns.rs#L7) | List the IP addresses associated with the supplied host. |

**Available implementations**

- [`impl SourceAddressResolver for SystemSourceAddressResolver`](../../../stellar-colibri-verify/src/providers/source/dns.rs#L48)

## Type alias SourceHeaders

Ordered HTTP header names and string values.

`pub type SourceHeaders = BTreeMap<String, String>;` · [Source](../../../stellar-colibri-verify/src/providers/source/transport.rs#L6)

## Type alias SourceHeadersForUrl

Compute headers for each destination, including redirects.

`pub type SourceHeadersForUrl<'a> = &'a (dyn Fn(&Url) -> SourceHeaders + Sync);` · [Source](../../../stellar-colibri-verify/src/providers/source/http.rs#L27)

## Struct SourceHttpResponse

One HTTP response, including redirect status when applicable.

`pub struct SourceHttpResponse` · [Source](../../../stellar-colibri-verify/src/providers/source/transport.rs#L37)

| Public field | Behavior |
| --- | --- |
| [`status: u16`](../../../stellar-colibri-verify/src/providers/source/transport.rs#L39) | Numeric HTTP status. |
| [`headers: SourceHeaders`](../../../stellar-colibri-verify/src/providers/source/transport.rs#L41) | Response metadata with normalized header names. |
| [`bytes: Vec<u8>`](../../../stellar-colibri-verify/src/providers/source/transport.rs#L43) | Response body within the caller's byte budget. |

## Trait SourceHttpTransport

HTTP backend that must honor the approved destination list and disable redirects.

`pub trait SourceHttpTransport: Send + Sync` · [Source](../../../stellar-colibri-verify/src/providers/source/transport.rs#L47)

| Method | Behavior |
| --- | --- |
| [`async fn request(&self, input: SourceHttpTransportInput) -> Result<SourceHttpResponse>`](../../../stellar-colibri-verify/src/providers/source/transport.rs#L49) | Send a single request and return any redirect for independent validation. |

**Available implementations**

- [`impl SourceHttpTransport for PinnedAddressHttpTransport`](../../../stellar-colibri-verify/src/providers/source/transport.rs#L170)

## Struct SourceHttpTransportInput

One authorized hop of a remote source request.

`pub struct SourceHttpTransportInput` · [Source](../../../stellar-colibri-verify/src/providers/source/transport.rs#L23)

| Public field | Behavior |
| --- | --- |
| [`url: Url`](../../../stellar-colibri-verify/src/providers/source/transport.rs#L25) | Destination whose authority must be preserved for TLS and HTTP. |
| [`headers: SourceHeaders`](../../../stellar-colibri-verify/src/providers/source/transport.rs#L27) | Request headers selected for this destination. |
| [`approved_addresses: Vec<IpAddr>`](../../../stellar-colibri-verify/src/providers/source/transport.rs#L29) | IP addresses approved by policy for this hop. |
| [`timeout_ms: u64`](../../../stellar-colibri-verify/src/providers/source/transport.rs#L31) | Timeout for this request in milliseconds. |
| [`max_bytes: usize`](../../../stellar-colibri-verify/src/providers/source/transport.rs#L33) | Maximum permitted body size. |

## Struct SystemSourceAddressResolver

Resolves hostnames through the operating system.

`pub struct SystemSourceAddressResolver;` · [Source](../../../stellar-colibri-verify/src/providers/source/dns.rs#L40)

[Default implementation](../../../stellar-colibri-verify/src/providers/source/dns.rs#L39).

**Conversions and other implementations**

- [`impl SourceAddressResolver for SystemSourceAddressResolver`](../../../stellar-colibri-verify/src/providers/source/dns.rs#L48)

## Trait VerificationSourceProvider

Load source material and report where it came from.

`pub trait VerificationSourceProvider: Send + Sync` · [Source](../../../stellar-colibri-verify/src/providers/source/mod.rs#L27)

| Method | Behavior |
| --- | --- |
| [`async fn resolve(&self, input: VerificationSourceProviderInput<'_>) -> Result<ResolvedVerificationSource>`](../../../stellar-colibri-verify/src/providers/source/mod.rs#L29) | Resolve one requested source within the given limits. |

**Available implementations**

- [`impl VerificationSourceProvider for ArchiveVerificationSourceProvider`](../../../stellar-colibri-verify/src/providers/source/local.rs#L20)
- [`impl VerificationSourceProvider for DefaultVerificationSourceProvider`](../../../stellar-colibri-verify/src/providers/source/mod.rs#L52)
- [`impl VerificationSourceProvider for FileVerificationSourceProvider`](../../../stellar-colibri-verify/src/providers/source/local.rs#L72)
- [`impl VerificationSourceProvider for GitHubVerificationSourceProvider`](../../../stellar-colibri-verify/src/providers/source/github.rs#L159)
- [`impl VerificationSourceProvider for HttpVerificationSourceProvider`](../../../stellar-colibri-verify/src/providers/source/http.rs#L253)

## Struct VerificationSourceProviderInput

Borrowed source, verification mode and resource budget.

`pub struct VerificationSourceProviderInput<'a>` · [Source](../../../stellar-colibri-verify/src/providers/source/mod.rs#L15)

| Public field | Behavior |
| --- | --- |
| [`source: &'a VerificationSource`](../../../stellar-colibri-verify/src/providers/source/mod.rs#L17) | Requested location or supplied archive. |
| [`strict: bool`](../../../stellar-colibri-verify/src/providers/source/mod.rs#L19) | True for strict SEP-58 verification. |
| [`limits: &'a BuildVerificationLimits`](../../../stellar-colibri-verify/src/providers/source/mod.rs#L21) | Limits for retrieving this source. |
| [`metadata_url: bool`](../../../stellar-colibri-verify/src/providers/source/mod.rs#L23) | The URL came from the contract being inspected, never from the operator. |
