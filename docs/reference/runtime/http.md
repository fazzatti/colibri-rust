# stellar_colibri::http

[API reference](../README.md) · [Use RPC directly or inject a transport](../../guides/transport.md)

Injectable HTTP I/O for RPC, Friendbot, TOML discovery and WebAuth. Redirects are disabled so credentials cannot be replayed to a different host. All response bodies are bounded while streaming, including chunked responses.

## On this page

**Struct** [`HttpClient`](#struct-httpclient) · [`Request`](#struct-request) · [`Response`](#struct-response)

**Trait** [`Transport`](#trait-transport)

**Constant** [`JSON`](#constant-json) · [`LIMIT`](#constant-limit) · [`STATUS`](#constant-status) · [`TIMEOUT`](#constant-timeout) · [`TRANSPORT`](#constant-transport)

**Import** [`header`](#import-header) · [`HeaderMap`](#import-headermap) · [`Method`](#import-method) · [`Url`](#import-url)

## Import header

Header constants and checked header values for custom transports. Imported from `reqwest::header`. [Import](../../../stellar-colibri/src/http.rs#L6)

## Import HeaderMap

Multi-value HTTP request and response headers. Imported from `reqwest::header::HeaderMap`. [Import](../../../stellar-colibri/src/http.rs#L6)

## Struct HttpClient

A reusable connection pool or an application-owned transport.

`pub struct HttpClient(/* private fields */);` · [Source](../../../stellar-colibri/src/http.rs#L122)

| Method | Behavior |
| --- | --- |
| [`pub fn new() -> Result<Self>`](../../../stellar-colibri/src/http.rs#L125) | Build a pooled client with automatic redirects disabled. |
| [`pub fn with_transport(transport: impl Transport + 'static) -> Self`](../../../stellar-colibri/src/http.rs#L134) | Share a custom adapter across clones of this client. |
| [`pub async fn send(&self, request: Request) -> Result<Response>`](../../../stellar-colibri/src/http.rs#L138) | Apply the request deadline and enforce the final response byte limit. |

## Constant JSON

The response body could not be parsed as JSON.

`pub const JSON: ErrorCode;` · [Source](../../../stellar-colibri/src/http.rs#L35)

## Constant LIMIT

A response exceeded its configured byte budget.

`pub const LIMIT: ErrorCode;` · [Source](../../../stellar-colibri/src/http.rs#L18)

## Import Method

HTTP verb of a transport request. Imported from `reqwest::Method`. [Import](../../../stellar-colibri/src/http.rs#L6)

## Struct Request

Requests and responses omit Debug to avoid accidental logging of tokens.

`pub struct Request` · [Source](../../../stellar-colibri/src/http.rs#L40)

| Public field | Behavior |
| --- | --- |
| [`method: Method`](../../../stellar-colibri/src/http.rs#L42) | HTTP method to send. |
| [`url: Url`](../../../stellar-colibri/src/http.rs#L44) | Absolute destination, including any query parameters. |
| [`headers: HeaderMap`](../../../stellar-colibri/src/http.rs#L46) | Outgoing headers. These can contain private credentials. |
| [`body: Vec<u8>`](../../../stellar-colibri/src/http.rs#L48) | Encoded request payload, empty for an ordinary GET. |
| [`max_bytes: usize`](../../../stellar-colibri/src/http.rs#L50) | Maximum allowed size of the response body in bytes. |
| [`timeout: Duration`](../../../stellar-colibri/src/http.rs#L52) | Deadline for the whole exchange, including body reads. |

| Method | Behavior |
| --- | --- |
| [`pub fn get(url: Url) -> Self`](../../../stellar-colibri/src/http.rs#L56) | Create an empty GET with a 30-second timeout and the standard XDR size cap. |
| [`pub fn post_json(url: Url, data: &Value) -> Self`](../../../stellar-colibri/src/http.rs#L67) | Create a POST with an encoded JSON body and the corresponding content type. |

## Struct Response

Buffered reply. Check the status before interpreting a successful payload.

`pub struct Response` · [Source](../../../stellar-colibri/src/http.rs#L80)

| Public field | Behavior |
| --- | --- |
| [`status: u16`](../../../stellar-colibri/src/http.rs#L82) | Numeric HTTP response code. |
| [`status_text: String`](../../../stellar-colibri/src/http.rs#L84) | Reason phrase when the adapter provides one. |
| [`headers: HeaderMap`](../../../stellar-colibri/src/http.rs#L86) | Headers received from the service. |
| [`body: Vec<u8>`](../../../stellar-colibri/src/http.rs#L88) | Response bytes before application decoding. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self`](../../../stellar-colibri/src/http.rs#L92) | Construct a response with an empty reason phrase and no headers. |
| [`pub fn require_success(self) -> Result<Self>`](../../../stellar-colibri/src/http.rs#L101) | Return the response for any 2xx status or a typed status error. |
| [`pub fn json(&self) -> Result<Value>`](../../../stellar-colibri/src/http.rs#L108) | Decode JSON without imposing a status policy. |

## Constant STATUS

A caller required a successful HTTP status and received another status.

`pub const STATUS: ErrorCode;` · [Source](../../../stellar-colibri/src/http.rs#L25)

## Constant TIMEOUT

The request exceeded its deadline.

`pub const TIMEOUT: ErrorCode;` · [Source](../../../stellar-colibri/src/http.rs#L32)

## Constant TRANSPORT

Failure creating the client, opening a connection or reading a response.

`pub const TRANSPORT: ErrorCode;` · [Source](../../../stellar-colibri/src/http.rs#L11)

## Trait Transport

Application adapter for asynchronous HTTP exchanges.

`pub trait Transport: Send + Sync` · [Source](../../../stellar-colibri/src/http.rs#L114)

| Method | Behavior |
| --- | --- |
| [`async fn send(&self, request: Request) -> Result<Response>`](../../../stellar-colibri/src/http.rs#L117) | Perform one exchange. Bound incoming bytes as they arrive to avoid excessive buffering. |

**Available implementations**

- [`impl Transport for Client`](../../../stellar-colibri/src/http.rs#L157)

## Import Url

Parsed service location. Apply the network’s endpoint policy before sending a request. Imported from `url::Url`. [Import](../../../stellar-colibri/src/http.rs#L8)
