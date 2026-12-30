# stellar_colibri_testkit

[API reference](../README.md) · [Start, share and remove Stellar Quickstart](../../guides/quickstart.md)

Import this crate as `stellar_colibri_testkit`. Select a module for its complete signatures. The re-exports below are shorter paths to those same definitions.

## Modules

| Module | Purpose |
| --- | --- |
| [`env`](env.md) | In-memory Stellar ledger for testing client applications, transaction submission and Soroban execution. |
| [`image_tags`](image-tags.md) | Common moving image tags. Arbitrary pinned tags also work. |
| [`recorder`](recorder.md) | Structured observations of Rust tests and Colibri pipelines. |

## On this page

**Type alias** [`QuickstartResult`](#type-alias-quickstartresult)

**Struct** [`ConsoleLogger`](#struct-consolelogger) · [`ContainerConfig`](#struct-containerconfig) · [`ContainerInspectInfo`](#struct-containerinspectinfo) · [`ContainerState`](#struct-containerstate) · [`DockerCommand`](#struct-dockercommand) · [`DockerConnection`](#struct-dockerconnection) · [`DockerLogDecoder`](#struct-dockerlogdecoder) · [`ManagedContainer`](#struct-managedcontainer) · [`NetworkDetails`](#struct-networkdetails) · [`QuickstartOptions`](#struct-quickstartoptions) · [`StellarQuickstart`](#struct-stellarquickstart)

**Enum** [`LogLevel`](#enum-loglevel) · [`NetworkEnv`](#enum-networkenv) · [`QuickstartError`](#enum-quickstarterror) · [`QuickstartService`](#enum-quickstartservice) · [`ResourceLimits`](#enum-resourcelimits) · [`Storage`](#enum-storage)

**Trait** [`Docker`](#trait-docker) · [`Logger`](#trait-logger) · [`QuickstartNetwork`](#trait-quickstartnetwork)

**Function** [`stream_container_logs`](#function-stream_container_logs)

**Constant** [`DEFAULT_ENABLED_SERVICES`](#constant-default_enabled_services) · [`QUICKSTART_ERRORS`](#constant-quickstart_errors)

**Import** [`TTO_QKS_001`](#import-tto_qks_001) · [`TTO_QKS_002`](#import-tto_qks_002) · [`TTO_QKS_003`](#import-tto_qks_003) · [`TTO_QKS_004`](#import-tto_qks_004) · [`TTO_QKS_005`](#import-tto_qks_005)

## Re-exports

| Also available here | Definition |
| --- | --- |
| `ExecutionRecorder` | [`stellar_colibri_testkit::recorder::ExecutionRecorder`](recorder.md#struct-executionrecorder) |
| `TestObserver` | [`stellar_colibri_testkit::recorder::TestObserver`](recorder.md#struct-testobserver) |
| `TestRecorder` | [`stellar_colibri_testkit::recorder::TestRecorder`](recorder.md#type-alias-testrecorder) |

## Struct ConsoleLogger

Write labeled Quickstart progress to standard error.

`pub struct ConsoleLogger;` · [Source](../../../stellar-colibri-testkit/src/lib.rs#L137)

**Conversions and other implementations**

- [`impl Logger for ConsoleLogger`](../../../stellar-colibri-testkit/src/lib.rs#L139)

## Struct ContainerConfig

The subset of Docker configuration used to validate a managed instance.

`pub struct ContainerConfig` · [Source](../../../stellar-colibri-testkit/src/docker.rs#L302)

| Public field | Behavior |
| --- | --- |
| [`image: String`](../../../stellar-colibri-testkit/src/docker.rs#L304) | Image reference supplied when the container was created. |
| [`cmd: Option<Vec<String>>`](../../../stellar-colibri-testkit/src/docker.rs#L306) | Quickstart command arguments as reported by Docker. |
| [`labels: Option<HashMap<String, String>>`](../../../stellar-colibri-testkit/src/docker.rs#L308) | Container labels used for ownership and instance checks. |

## Struct ContainerInspectInfo

Docker state and published network bindings for one Quickstart instance.

`pub struct ContainerInspectInfo` · [Source](../../../stellar-colibri-testkit/src/docker.rs#L278)

| Public field | Behavior |
| --- | --- |
| [`id: String`](../../../stellar-colibri-testkit/src/docker.rs#L280) | Docker’s opaque, immutable container ID. |
| [`name: String`](../../../stellar-colibri-testkit/src/docker.rs#L282) | Name reported by Docker, typically with a leading slash. |
| [`state: ContainerState`](../../../stellar-colibri-testkit/src/docker.rs#L284) | Current lifecycle observation. |
| [`config: ContainerConfig`](../../../stellar-colibri-testkit/src/docker.rs#L286) | Image, startup arguments and ownership labels. |
| [`network_settings: Value`](../../../stellar-colibri-testkit/src/docker.rs#L288) | Raw port bindings and network attachment metadata. |

| Method | Behavior |
| --- | --- |
| [`pub fn port(&self) -> QuickstartResult<u16>`](../../../stellar-colibri-testkit/src/docker.rs#L313) | Require the first valid host mapping for Quickstart’s TCP port 8000. |
| [`pub fn ip(&self) -> QuickstartResult<String>`](../../../stellar-colibri-testkit/src/docker.rs#L321) | Return the first nonempty address on the container’s attached networks. |

## Struct ContainerState

Container lifecycle as reported by the Docker daemon.

`pub struct ContainerState` · [Source](../../../stellar-colibri-testkit/src/docker.rs#L293)

| Public field | Behavior |
| --- | --- |
| [`running: bool`](../../../stellar-colibri-testkit/src/docker.rs#L295) | Whether the container process is currently running. |
| [`status: String`](../../../stellar-colibri-testkit/src/docker.rs#L297) | Docker state name, for example `running` or `exited`. |

## Constant DEFAULT_ENABLED_SERVICES

Core, Horizon and RPC are enabled on a default standalone network.

`pub const DEFAULT_ENABLED_SERVICES: [QuickstartService; 3];` · [Source](../../../stellar-colibri-testkit/src/config.rs#L148)

## Trait Docker

A Docker operation. Implement this trait to inject a different daemon adapter.

`pub trait Docker: Send + Sync` · [Source](../../../stellar-colibri-testkit/src/docker.rs#L146)

| Method | Behavior |
| --- | --- |
| [`async fn execute(&self, args: &[&str]) -> QuickstartResult<String>`](../../../stellar-colibri-testkit/src/docker.rs#L148) | Execute Docker arguments without shell interpolation. |
| [`async fn pull(&self, image: &str, _logger: &dyn Logger, _threshold: LogLevel) -> QuickstartResult<()>`](../../../stellar-colibri-testkit/src/docker.rs#L150) | A driver may override this to deliver live transfer progress. |
| [`fn published_host(&self) -> &str`](../../../stellar-colibri-testkit/src/docker.rs#L159) | Host on which mapped Quickstart ports are reachable. |
| [`fn follow(&self, _id: &str) -> QuickstartResult<Option<Child>>`](../../../stellar-colibri-testkit/src/docker.rs#L163) | Optionally spawn a process that follows this container’s logs. |

**Available implementations**

- [`impl Docker for DockerCommand`](../../../stellar-colibri-testkit/src/docker.rs#L219)

## Struct DockerCommand

Shell-free driver using the Docker CLI's client authentication and contexts.

`pub struct DockerCommand` · [Source](../../../stellar-colibri-testkit/src/docker.rs#L170)

[Default implementation](../../../stellar-colibri-testkit/src/docker.rs#L175) selects `DockerCommand::new(DockerConnection::default())`.

| Public field | Behavior |
| --- | --- |
| [`connection: DockerConnection`](../../../stellar-colibri-testkit/src/docker.rs#L172) | Connection settings applied to Docker invocations. |

| Method | Behavior |
| --- | --- |
| [`pub fn new(connection: DockerConnection) -> Self`](../../../stellar-colibri-testkit/src/docker.rs#L193) | Use Docker’s CLI executable with the selected connection. |
| [`pub fn with_program(self, program: impl Into<PathBuf>) -> Self`](../../../stellar-colibri-testkit/src/docker.rs#L201) | Use an explicit Docker client binary, without a shell or extra flags. |
| [`pub fn command(&self) -> Command`](../../../stellar-colibri-testkit/src/docker.rs#L206) | New Docker process with the selected endpoint and TLS settings. |

**Conversions and other implementations**

- [`impl Docker for DockerCommand`](../../../stellar-colibri-testkit/src/docker.rs#L219)

## Struct DockerConnection

Docker CLI endpoint and the host on which Quickstart publishes HTTP.

`pub struct DockerConnection` · [Source](../../../stellar-colibri-testkit/src/docker.rs#L27)

[Default implementation](../../../stellar-colibri-testkit/src/docker.rs#L35).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`endpoint: Option<String>`](../../../stellar-colibri-testkit/src/docker.rs#L29) | `None` | Explicit Docker host or local socket when one was resolved. |
| [`published_host: String`](../../../stellar-colibri-testkit/src/docker.rs#L31) | `"127.0.0.1"` | Hostname used to reach the daemon’s published container ports. |
| [`tls: bool`](../../../stellar-colibri-testkit/src/docker.rs#L33) | `false` | Whether this daemon connection uses TLS. |

| Method | Behavior |
| --- | --- |
| [`pub fn parse(value: &str) -> QuickstartResult<Self>`](../../../stellar-colibri-testkit/src/docker.rs#L46) | Resolve a Unix socket, Windows named pipe or remote TCP endpoint. |
| [`pub fn resolve(options: &QuickstartOptions, env: Option<&str>, sockets: impl IntoIterator<Item = PathBuf>) -> QuickstartResult<Self>`](../../../stellar-colibri-testkit/src/docker.rs#L82) | Prefer explicit options, then DOCKER_HOST, then canonicalized local sockets. |
| [`pub fn discover(options: &QuickstartOptions) -> QuickstartResult<Self>`](../../../stellar-colibri-testkit/src/docker.rs#L128) | Resolve options, Docker environment and supported local socket locations. |

## Struct DockerLogDecoder

Stateful decoder for partial Docker multiplexed frames and plain log streams.

`pub struct DockerLogDecoder(/* private fields */);` · [Source](../../../stellar-colibri-testkit/src/logs.rs#L12)

[Default implementation](../../../stellar-colibri-testkit/src/logs.rs#L11).

| Method | Behavior |
| --- | --- |
| [`pub fn push(&mut self, bytes: &[u8]) -> Vec<String>`](../../../stellar-colibri-testkit/src/logs.rs#L17) | Decode complete frames, retaining a partial header or payload. Unknown formats fall back to plain text instead of allocating an untrusted length. |
| [`pub fn finish(&mut self) -> Option<String>`](../../../stellar-colibri-testkit/src/logs.rs#L40) | Flush plain output shorter than a header and any partial final frame. |

## Trait Logger

Receives lifecycle messages after threshold filtering.

`pub trait Logger: Send + Sync` · [Source](../../../stellar-colibri-testkit/src/lib.rs#L131)

| Method | Behavior |
| --- | --- |
| [`fn log(&self, level: LogLevel, text: &str)`](../../../stellar-colibri-testkit/src/lib.rs#L133) | Deliver a lifecycle message at the specified severity. |

**Available implementations**

- [`impl Logger for ConsoleLogger`](../../../stellar-colibri-testkit/src/lib.rs#L139)

## Enum LogLevel

Log thresholds with the same numeric order as the TypeScript testkit.

`#[repr(u8)] pub enum LogLevel` · [Source](../../../stellar-colibri-testkit/src/lib.rs#L89)

| Variant and payload | Behavior |
| --- | --- |
| [`Trace = 0`](../../../stellar-colibri-testkit/src/lib.rs#L91) | Most detailed lifecycle trace. |
| [`Debug = 1`](../../../stellar-colibri-testkit/src/lib.rs#L93) | Diagnostic messages and more urgent events. |
| [`Info = 2`](../../../stellar-colibri-testkit/src/lib.rs#L95) | Normal progress, including image pulls and readiness. |
| [`Warn = 3`](../../../stellar-colibri-testkit/src/lib.rs#L97) | Recoverable issues and warnings. |
| [`Error = 4`](../../../stellar-colibri-testkit/src/lib.rs#L99) | Failures only. |
| [`Silent = 5`](../../../stellar-colibri-testkit/src/lib.rs#L101) | Suppress normal lifecycle output. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &LogLevel) -> Ordering`](../../../stellar-colibri-testkit/src/lib.rs#L87) | Compare two values using their total ordering. |

**Conversions and other implementations**

- [`impl From<&str> for LogLevel`](../../../stellar-colibri-testkit/src/lib.rs#L117)
- [`impl From<u8> for LogLevel`](../../../stellar-colibri-testkit/src/lib.rs#L104)

## Struct ManagedContainer

Serializable reference to a specific instance created by StellarQuickstart. Use this to recover control after a process exits. Docker labels prevent an accidental takeover after name reuse. Anyone who can inspect a container can see its labels, so restrict access to the Docker daemon itself.

`pub struct ManagedContainer` · [Source](../../../stellar-colibri-testkit/src/quickstart.rs#L20)

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/quickstart.rs#L19) | Write the value through a Serde serializer. |

## Struct NetworkDetails

Connection details from the actual Docker port mapping.

`pub struct NetworkDetails` · [Source](../../../stellar-colibri-testkit/src/config.rs#L323)

| Public field | Behavior |
| --- | --- |
| [`network_passphrase: String`](../../../stellar-colibri-testkit/src/config.rs#L325) | Passphrase matching the selected Quickstart network. |
| [`allow_http: bool`](../../../stellar-colibri-testkit/src/config.rs#L327) | Permission to use the mapped local HTTP endpoints. |
| [`horizon_url: Option<String>`](../../../stellar-colibri-testkit/src/config.rs#L330) | Horizon service URL when available. |
| [`rpc_url: Option<String>`](../../../stellar-colibri-testkit/src/config.rs#L333) | Stellar RPC endpoint for Colibri clients. |
| [`friendbot_url: Option<String>`](../../../stellar-colibri-testkit/src/config.rs#L336) | Account funding endpoint when served by this setup. |
| [`lab_url: Option<String>`](../../../stellar-colibri-testkit/src/config.rs#L339) | Lab interface when enabled. |
| [`transactions_explorer_url: Option<String>`](../../../stellar-colibri-testkit/src/config.rs#L342) | Transaction explorer served by Lab. |
| [`ledger_meta_url: Option<String>`](../../../stellar-colibri-testkit/src/config.rs#L345) | Local ledger metadata endpoint when Galexie is enabled. |

| Method | Behavior |
| --- | --- |
| [`pub fn network_config(&self) -> NetworkConfig`](../../../stellar-colibri-testkit/src/config.rs#L361) | Borrow the Docker service URLs to construct a Colibri network. |
| [`pub async fn check_readiness(&self, client: &HttpClient) -> QuickstartResult<()>`](../../../stellar-colibri-testkit/src/readiness.rs#L46) | Probe each advertised service once, in dependency order. This neither creates accounts nor requires any ledger transactions. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-testkit/src/config.rs#L321) | Write the value through a Serde serializer. |

**Conversions and other implementations**

- [`impl From<NetworkDetails> for NetworkConfig`](../../../stellar-colibri-testkit/src/config.rs#L347)

## Enum NetworkEnv

The network served by Quickstart. Local is the isolated standalone ledger.

`pub enum NetworkEnv` · [Source](../../../stellar-colibri-testkit/src/config.rs#L20)

[Default implementation](../../../stellar-colibri-testkit/src/config.rs#L19) selects `NetworkEnv::Local`.

| Variant and payload | Behavior |
| --- | --- |
| [`Local`](../../../stellar-colibri-testkit/src/config.rs#L23) | Private standalone chain created inside Quickstart. |
| [`Testnet`](../../../stellar-colibri-testkit/src/config.rs#L25) | Connect Quickstart to the shared Stellar Testnet. |
| [`Futurenet`](../../../stellar-colibri-testkit/src/config.rs#L27) | Connect Quickstart to the shared Stellar Futurenet. |

| Method | Behavior |
| --- | --- |
| [`pub fn passphrase(self) -> &'static str`](../../../stellar-colibri-testkit/src/config.rs#L32) | Exact passphrase used to sign transactions on this network. |

## Constant QUICKSTART_ERRORS

Stable Quickstart diagnostics, ordered by error code.

`pub const QUICKSTART_ERRORS: [ErrorCode; 5];` · [Source](../../../stellar-colibri-testkit/src/lib.rs#L31)

## Enum QuickstartError

A failure at a specific Quickstart boundary.

`pub enum QuickstartError` · [Source](../../../stellar-colibri-testkit/src/lib.rs#L51)

| Variant and payload | Behavior |
| --- | --- |
| [`InvalidConfiguration(String)`](../../../stellar-colibri-testkit/src/lib.rs#L54) | An option or combination is invalid. |
| [`DockerConfiguration(String)`](../../../stellar-colibri-testkit/src/lib.rs#L57) | The Docker endpoint could not be determined. |
| [`Container(String)`](../../../stellar-colibri-testkit/src/lib.rs#L60) | Container state, port mapping, or a Docker operation failed. |
| [`Image(String)`](../../../stellar-colibri-testkit/src/lib.rs#L63) | Pulling a requested image failed. |
| [`Readiness(String)`](../../../stellar-colibri-testkit/src/lib.rs#L66) | The required Stellar services did not become ready. |

| Method | Behavior |
| --- | --- |
| [`pub fn code(&self) -> &'static str`](../../../stellar-colibri-testkit/src/lib.rs#L72) | Stable code shared with Colibri's test tooling. |
| [`pub fn message(&self) -> &str`](../../../stellar-colibri-testkit/src/lib.rs#L147) | The human-readable message without the code prefix used by `Display`. |
| [`pub fn report(&self, data: Value, cause: Option<&dyn Error>) -> ErrorInfo`](../../../stellar-colibri-testkit/src/lib.rs#L161) | Build a portable problem report for tools and CI. The caller can fill in `details` and `diagnostic` with application guidance before serialization. Foreign errors contribute only their display message. Rust stack traces may contain private filesystem paths and are never captured implicitly. |
| [`pub fn diagnostic(&self, data: Value, cause: Option<&dyn Error>) -> Value`](../../../stellar-colibri-testkit/src/lib.rs#L180) | Serialize additional diagnostic fields without losing the stable error identity. |

| Trait implementation | Behavior |
| --- | --- |
| `Display` · [`fn fmt(&self, f: &mut Formatter<'_>) -> Result`](../../../stellar-colibri-testkit/src/lib.rs#L50) | Format the value with the standard Rust display formatter. |
| `Serialize` · [`fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>`](../../../stellar-colibri-testkit/src/lib.rs#L191) | Write the value through a Serde serializer. |

**Conversions and other implementations**

- [`impl Error for QuickstartError`](../../../stellar-colibri-testkit/src/lib.rs#L50)
- [`impl From<ColibriError> for QuickstartError`](../../../stellar-colibri-testkit/src/readiness.rs#L11)

## Trait QuickstartNetwork

Read-only discovery for tests that borrow a network from their harness. A fixture can implement this trait independently of the Docker transport.

`pub trait QuickstartNetwork: Send + Sync` · [Source](../../../stellar-colibri-testkit/src/quickstart.rs#L469)

| Method | Behavior |
| --- | --- |
| [`fn get_container(&self) -> QuickstartResult<&str>`](../../../stellar-colibri-testkit/src/quickstart.rs#L471) | Require the ID of the currently attached container. |
| [`async fn get_container_ip_address(&self) -> QuickstartResult<String>`](../../../stellar-colibri-testkit/src/quickstart.rs#L473) | Discover the internal IP reported by the daemon. |
| [`async fn get_network_details(&self) -> QuickstartResult<NetworkDetails>`](../../../stellar-colibri-testkit/src/quickstart.rs#L475) | Resolve the active service endpoints and signing identity. |
| [`async fn get_network_configuration(&self) -> QuickstartResult<NetworkDetails>`](../../../stellar-colibri-testkit/src/quickstart.rs#L477) | Get the configuration a test should pass to its network client. |

**Available implementations**

- [`impl QuickstartNetwork for StellarQuickstart`](../../../stellar-colibri-testkit/src/quickstart.rs#L483)

## Struct QuickstartOptions

Select a Docker daemon, image and services before the first request.

`pub struct QuickstartOptions` · [Source](../../../stellar-colibri-testkit/src/config.rs#L110)

[Default implementation](../../../stellar-colibri-testkit/src/config.rs#L150).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`container_name: String`](../../../stellar-colibri-testkit/src/config.rs#L112) | `"colibri-stellar-quickstart"` | Docker name used for discovery. Choose a unique name for each independent owner. |
| [`container_image_name: String`](../../../stellar-colibri-testkit/src/config.rs#L114) | `"stellar/quickstart"` | Repository name without the image tag. |
| [`container_image_version: String`](../../../stellar-colibri-testkit/src/config.rs#L116) | `"latest"` | Version tag to pull and run. Pin a tested version for reproducibility. |
| [`network: NetworkEnv`](../../../stellar-colibri-testkit/src/config.rs#L118) | `NetworkEnv::Local` | Standalone, Testnet or Futurenet. |
| [`limits: Option<ResourceLimits>`](../../../stellar-colibri-testkit/src/config.rs#L120) | `None` | Resource profile for local mode. |
| [`enabled_services: Vec<QuickstartService>`](../../../stellar-colibri-testkit/src/config.rs#L122) | `[Core, Horizon, Rpc]` | Services Quickstart should enable. |
| [`storage: Storage`](../../../stellar-colibri-testkit/src/config.rs#L124) | `Storage::Ephemeral` | Disposal policy for the container’s ledger data. |
| [`use_running_ledger: bool`](../../../stellar-colibri-testkit/src/config.rs#L126) | `false` | Attach only. Stop and destroy will leave this instance alone. |
| [`emit_container_logs: bool`](../../../stellar-colibri-testkit/src/config.rs#L128) | `false` | Stream container logs through the configured logger. Disabled by default. |
| [`wait_for_services: bool`](../../../stellar-colibri-testkit/src/config.rs#L130) | `true` | When disabled, wait only for Docker to report a running container. |
| [`log_level: LogLevel`](../../../stellar-colibri-testkit/src/config.rs#L132) | `LogLevel::Info` | Minimum severity to send to the logger. |
| [`pull_retries: u8`](../../../stellar-colibri-testkit/src/config.rs#L134) | `2` | Additional image pull attempts after the first failure. |
| [`docker_socket_path: Option<PathBuf>`](../../../stellar-colibri-testkit/src/config.rs#L136) | `None` | Explicit local Docker socket path. |
| [`docker_host: Option<String>`](../../../stellar-colibri-testkit/src/config.rs#L138) | `None` | Explicit Docker host endpoint for the daemon adapter. |
| [`timeout: Duration`](../../../stellar-colibri-testkit/src/config.rs#L140) | `Duration::from_secs(180)` | Startup and readiness deadline, three minutes by default. |

| Method | Behavior |
| --- | --- |
| [`pub fn normalized(self) -> QuickstartResult<Self>`](../../../stellar-colibri-testkit/src/config.rs#L185) | Validate and normalize values without contacting Docker. |
| [`pub fn full_container_image_name(&self) -> String`](../../../stellar-colibri-testkit/src/config.rs#L253) | The repository and tag supplied to Docker. |
| [`pub fn network_details(&self, base: &str) -> NetworkDetails`](../../../stellar-colibri-testkit/src/config.rs#L301) | Resolve the endpoints guaranteed by this network and service combination. |

## Type alias QuickstartResult

Result of a Quickstart operation.

`pub type QuickstartResult<T> = Result<T, QuickstartError>;` · [Source](../../../stellar-colibri-testkit/src/lib.rs#L84)

## Enum QuickstartService

Quickstart processes exposed by the container.

`pub enum QuickstartService` · [Source](../../../stellar-colibri-testkit/src/config.rs#L72)

| Variant and payload | Behavior |
| --- | --- |
| [`Core`](../../../stellar-colibri-testkit/src/config.rs#L74) | Stellar Core, the process that closes and applies ledgers. |
| [`Horizon`](../../../stellar-colibri-testkit/src/config.rs#L76) | Horizon REST API. |
| [`Rpc`](../../../stellar-colibri-testkit/src/config.rs#L78) | Stellar RPC service for queries, simulation and submission. |
| [`Lab`](../../../stellar-colibri-testkit/src/config.rs#L80) | Browser-based Stellar Lab. |
| [`Galexie`](../../../stellar-colibri-testkit/src/config.rs#L82) | Ledger close metadata export service. |

| Method | Behavior |
| --- | --- |
| [`pub fn name(self) -> &'static str`](../../../stellar-colibri-testkit/src/config.rs#L87) | Service identifier accepted by Quickstart’s `--enable` option. |

| Trait implementation | Behavior |
| --- | --- |
| `Ord` · [`fn cmp(&self, other: &QuickstartService) -> Ordering`](../../../stellar-colibri-testkit/src/config.rs#L71) | Compare two values using their total ordering. |

## Enum ResourceLimits

Resource profile for a local standalone network.

`pub enum ResourceLimits` · [Source](../../../stellar-colibri-testkit/src/config.rs#L50)

[Default implementation](../../../stellar-colibri-testkit/src/config.rs#L49) selects `ResourceLimits::Testnet`.

| Variant and payload | Behavior |
| --- | --- |
| [`Testnet`](../../../stellar-colibri-testkit/src/config.rs#L53) | Use the standalone testnet resource profile. |
| [`Default`](../../../stellar-colibri-testkit/src/config.rs#L55) | Request the image’s default resource profile. |
| [`Unlimited`](../../../stellar-colibri-testkit/src/config.rs#L57) | Request the relaxed standalone profile for stress tests. |

## Struct StellarQuickstart

Manages the lifetime of one named Docker Quickstart instance. Stop preserves a container, destroy removes it. A borrowed instance never removes, restarts or stops its owner's container. Call `destroy` in teardown. Start with [QuickstartOptions] to inspect the services and image before creating a container. Normalizing the plan checks the configuration locally. Use `start` for an owned ledger. Arrange cleanup even if the application returns an error. For an in-process ledger, enable the `env` feature.

`pub struct StellarQuickstart` · [Source](../../../stellar-colibri-testkit/src/quickstart.rs#L54)

| Method | Behavior |
| --- | --- |
| [`pub fn new() -> QuickstartResult<Self>`](../../../stellar-colibri-testkit/src/quickstart.rs#L65) | Use the local standalone profile with Core, Horizon and RPC. |
| [`pub fn with_options(options: QuickstartOptions) -> QuickstartResult<Self>`](../../../stellar-colibri-testkit/src/quickstart.rs#L70) | Normalize options and select the Docker CLI adapter without starting a container. |
| [`pub fn with_docker(options: QuickstartOptions, docker: Arc<dyn Docker>) -> QuickstartResult<Self>`](../../../stellar-colibri-testkit/src/quickstart.rs#L76) | Use a caller-owned daemon adapter. |
| [`pub fn with_readiness_http(self, http: HttpClient) -> Self`](../../../stellar-colibri-testkit/src/quickstart.rs#L95) | Inject the transport used for HTTP readiness checks. |
| [`pub fn with_logger(self, logger: impl Logger + 'static) -> Self`](../../../stellar-colibri-testkit/src/quickstart.rs#L101) | Route lifecycle messages to an application logger. |
| [`pub fn options(&self) -> &QuickstartOptions`](../../../stellar-colibri-testkit/src/quickstart.rs#L111) | Borrow the normalized configuration currently used for startup. |
| [`pub fn full_container_image_name(&self) -> String`](../../../stellar-colibri-testkit/src/quickstart.rs#L115) | Return the image repository and tag passed to Docker. |
| [`pub fn container_id(&self) -> Option<&str>`](../../../stellar-colibri-testkit/src/quickstart.rs#L119) | Borrow the tracked ID while the container is owned or attached. |
| [`pub fn owner_handle(&self) -> Option<&ManagedContainer>`](../../../stellar-colibri-testkit/src/quickstart.rs#L127) | Persist this reference together with the options for `reopen_managed`. Borrowers have no ownership handle. |
| [`pub fn get_container(&self) -> QuickstartResult<&str>`](../../../stellar-colibri-testkit/src/quickstart.rs#L135) | The tracked opaque Docker container ID. No implicit creation. |
| [`pub async fn inspect_container(&self) -> QuickstartResult<ContainerInspectInfo>`](../../../stellar-colibri-testkit/src/quickstart.rs#L141) | Read fresh Docker metadata without starting or taking over a container. |
| [`pub async fn get_container_ip_address(&self) -> QuickstartResult<String>`](../../../stellar-colibri-testkit/src/quickstart.rs#L147) | Discover an internal container IP. Use the network configuration for host requests. |
| [`pub async fn get_network_details(&self) -> QuickstartResult<NetworkDetails>`](../../../stellar-colibri-testkit/src/quickstart.rs#L152) | Inspect the current mapped port and derive the enabled service URLs. |
| [`pub async fn get_network_configuration(&self) -> QuickstartResult<NetworkDetails>`](../../../stellar-colibri-testkit/src/quickstart.rs#L159) | Discover the actual published endpoints, network passphrase and HTTP policy. |
| [`pub async fn reopen_managed(&mut self, handle: &ManagedContainer) -> QuickstartResult<bool>`](../../../stellar-colibri-testkit/src/quickstart.rs#L229) | Reopen the exact managed container, including when it is stopped. This only checks ownership and configuration. It does not start, replace or probe any services, so even an unhealthy container can be stopped. Returns `true` if Docker reports it as running. |
| [`pub async fn pull_container_image(&self) -> QuickstartResult<()>`](../../../stellar-colibri-testkit/src/quickstart.rs#L283) | Pull the configured tag without starting a container. |
| [`pub async fn start(&mut self) -> QuickstartResult<String>`](../../../stellar-colibri-testkit/src/quickstart.rs#L389) | Pull and start a fresh instance, or attach if `use_running_ledger` was requested. |
| [`pub async fn start_without_pull(&mut self) -> QuickstartResult<String>`](../../../stellar-colibri-testkit/src/quickstart.rs#L394) | Require the configured tag to be present in the local Docker image store. |
| [`pub async fn restart(&mut self) -> QuickstartResult<()>`](../../../stellar-colibri-testkit/src/quickstart.rs#L423) | Restart this container in place and wait for all selected services. |
| [`pub async fn logs(&self, lines: usize) -> QuickstartResult<String>`](../../../stellar-colibri-testkit/src/quickstart.rs#L435) | Retrieve the original Docker log tail by request. Unlike the live console stream, raw lines can include the network root seed and database credentials. |
| [`pub async fn stop(&mut self) -> QuickstartResult<()>`](../../../stellar-colibri-testkit/src/quickstart.rs#L448) | Stop without removing the tracked container or persistent storage. |
| [`pub async fn destroy(&mut self) -> QuickstartResult<()>`](../../../stellar-colibri-testkit/src/quickstart.rs#L457) | Remove the tracked container and anonymous volumes. Safe to call repeatedly. |

**Conversions and other implementations**

- [`impl QuickstartNetwork for StellarQuickstart`](../../../stellar-colibri-testkit/src/quickstart.rs#L483)

## Enum Storage

Persistent directories remain on the host after destruction.

`pub enum Storage` · [Source](../../../stellar-colibri-testkit/src/config.rs#L100)

[Default implementation](../../../stellar-colibri-testkit/src/config.rs#L99) selects `Storage::Ephemeral`.

| Variant and payload | Behavior |
| --- | --- |
| [`Ephemeral`](../../../stellar-colibri-testkit/src/config.rs#L103) | Keep ledger state in disposable container storage. |
| [`Persistent(PathBuf)`](../../../stellar-colibri-testkit/src/config.rs#L105) | Mount a persistent host directory that survives container removal. |

## Function stream_container_logs

Drain Docker output one line at a time. Omit known Quickstart credentials and lines over 64 KiB. Custom images can still emit sensitive information.

`pub async fn stream_container_logs(source: &mut (dyn AsyncRead + Send + Unpin), logger: &dyn Logger, threshold: LogLevel)` · [Source](../../../stellar-colibri-testkit/src/logs.rs#L96)

## Import TTO_QKS_001

Re-export of [`stellar_colibri::error::codes::TTO_QKS_001`](../runtime/error-codes.md#stellar-quickstart). Both import paths refer to the same definition. [Import](../../../stellar-colibri-testkit/src/lib.rs#L27)

## Import TTO_QKS_002

Re-export of [`stellar_colibri::error::codes::TTO_QKS_002`](../runtime/error-codes.md#stellar-quickstart). Both import paths refer to the same definition. [Import](../../../stellar-colibri-testkit/src/lib.rs#L27)

## Import TTO_QKS_003

Re-export of [`stellar_colibri::error::codes::TTO_QKS_003`](../runtime/error-codes.md#stellar-quickstart). Both import paths refer to the same definition. [Import](../../../stellar-colibri-testkit/src/lib.rs#L27)

## Import TTO_QKS_004

Re-export of [`stellar_colibri::error::codes::TTO_QKS_004`](../runtime/error-codes.md#stellar-quickstart). Both import paths refer to the same definition. [Import](../../../stellar-colibri-testkit/src/lib.rs#L27)

## Import TTO_QKS_005

Re-export of [`stellar_colibri::error::codes::TTO_QKS_005`](../runtime/error-codes.md#stellar-quickstart). Both import paths refer to the same definition. [Import](../../../stellar-colibri-testkit/src/lib.rs#L27)
