# stellar_colibri_verify::runners

[API reference](../README.md) · [Limit source, image and Docker access](../../guides/isolation.md)

Docker builds execute an exact argument vector in a new container. The only bind mount is a disposable source directory. Network access is opt-in.

## On this page

**Type alias** [`AttachedContainer`](#type-alias-attachedcontainer)

**Struct** [`ContainerExit`](#struct-containerexit) · [`ContractBuildPlan`](#struct-contractbuildplan) · [`ContractBuildRunnerOutput`](#struct-contractbuildrunneroutput) · [`DockerBuildRunner`](#struct-dockerbuildrunner) · [`DockerBuildRunnerConfig`](#struct-dockerbuildrunnerconfig) · [`DockerConnectionConfig`](#struct-dockerconnectionconfig) · [`DockerLogs`](#struct-dockerlogs)

**Enum** [`PullPolicy`](#enum-pullpolicy)

**Trait** [`ContractBuildRunner`](#trait-contractbuildrunner) · [`DockerBuildClient`](#trait-dockerbuildclient)

**Function** [`attach_docker_cleanup_failure`](#function-attach_docker_cleanup_failure) · [`build_container_arguments`](#function-build_container_arguments) · [`build_docker_command`](#function-build_docker_command) · [`collect_bounded_docker_log_stream`](#function-collect_bounded_docker_log_stream) · [`demultiplex_docker_logs`](#function-demultiplex_docker_logs) · [`detect_docker_options`](#function-detect_docker_options) · [`get_docker_user_from_source_owner`](#function-get_docker_user_from_source_owner) · [`resolve_docker_options`](#function-resolve_docker_options)

**Import** [`DockerCommand`](#import-dockercommand) · [`DockerConnection`](#import-dockerconnection)

## Function attach_docker_cleanup_failure

Preserve the original failure while recording a secondary cleanup failure.

`pub fn attach_docker_cleanup_failure(primary: ColibriError, cleanup: ColibriError) -> ColibriError` · [Source](../../../stellar-colibri-verify/src/runners/runner.rs#L12)

## Type alias AttachedContainer

Completion of a started container, including independently bounded output.

`pub type AttachedContainer = BoxFuture<'static, Result<ContainerExit>>;` · [Source](../../../stellar-colibri-verify/src/runners/process.rs#L15)

## Function build_container_arguments

Generate `docker create` arguments. Builder-controlled values are always after the immutable image reference, never interpreted as Docker flags.

`pub fn build_container_arguments(input: &ContractBuildPlan, prefix: &str) -> Result<Vec<String>>` · [Source](../../../stellar-colibri-verify/src/runners/container.rs#L50)

## Function build_docker_command

Return the validated argument vector for the container process without shell parsing.

`pub fn build_docker_command(input: &ContractBuildPlan) -> Result<Vec<String>>` · [Source](../../../stellar-colibri-verify/src/runners/container.rs#L5)

## Function collect_bounded_docker_log_stream

Drain Docker frames without allocating according to the declared frame length.

`pub async fn collect_bounded_docker_log_stream(read: &mut (dyn AsyncRead + Unpin + Send), maximum: usize) -> Result<DockerLogs>` · [Source](../../../stellar-colibri-verify/src/runners/logs.rs#L96)

## Struct ContainerExit

Final container status and captured output.

`pub struct ContainerExit` · [Source](../../../stellar-colibri-verify/src/runners/process.rs#L8)

| Public field | Behavior |
| --- | --- |
| [`status: i32`](../../../stellar-colibri-verify/src/runners/process.rs#L10) | Exit code reported by the container. |
| [`logs: DockerLogs`](../../../stellar-colibri-verify/src/runners/process.rs#L12) | Standard output and error recorded during execution. |

## Struct ContractBuildPlan

Validated inputs passed to a contract build backend.

`pub struct ContractBuildPlan` · [Source](../../../stellar-colibri-verify/src/runners/mod.rs#L12)

| Public field | Behavior |
| --- | --- |
| [`source_directory: PathBuf`](../../../stellar-colibri-verify/src/runners/mod.rs#L14) | Host workspace containing the source tree. |
| [`image: ContainerImageDetails`](../../../stellar-colibri-verify/src/runners/mod.rs#L16) | Approved builder image with its digest. |
| [`arguments: Vec<String>`](../../../stellar-colibri-verify/src/runners/mod.rs#L18) | Process arguments in execution order. |
| [`rustup_toolchain: String`](../../../stellar-colibri-verify/src/runners/mod.rs#L20) | Rust toolchain selected for the builder. |
| [`allow_network: bool`](../../../stellar-colibri-verify/src/runners/mod.rs#L22) | Explicit permission to use networking inside the build. |
| [`limits: BuildVerificationLimits`](../../../stellar-colibri-verify/src/runners/mod.rs#L24) | Execution time and output budgets. |

## Trait ContractBuildRunner

Execute a validated plan and report the environment that produced its artifacts.

`pub trait ContractBuildRunner: Send + Sync` · [Source](../../../stellar-colibri-verify/src/runners/mod.rs#L47)

| Method | Behavior |
| --- | --- |
| [`async fn run(&self, input: &ContractBuildPlan) -> Result<ContractBuildRunnerOutput>`](../../../stellar-colibri-verify/src/runners/mod.rs#L49) | Build in the plan's source directory within the supplied resource limits. |

**Available implementations**

- [`impl ContractBuildRunner for DockerBuildRunner`](../../../stellar-colibri-verify/src/runners/runner.rs#L76)

## Struct ContractBuildRunnerOutput

Execution evidence returned by a build backend.

`pub struct ContractBuildRunnerOutput` · [Source](../../../stellar-colibri-verify/src/runners/mod.rs#L29)

| Public field | Behavior |
| --- | --- |
| [`exit_code: i32`](../../../stellar-colibri-verify/src/runners/mod.rs#L31) | Process result code. |
| [`stdout: String`](../../../stellar-colibri-verify/src/runners/mod.rs#L33) | Captured standard output. |
| [`stderr: String`](../../../stellar-colibri-verify/src/runners/mod.rs#L35) | Captured standard error. |
| [`duration_ms: u64`](../../../stellar-colibri-verify/src/runners/mod.rs#L37) | Elapsed time in milliseconds. |
| [`runtime_image_digest: String`](../../../stellar-colibri-verify/src/runners/mod.rs#L39) | Digest of the image used at runtime. |
| [`runner: VersionInfo`](../../../stellar-colibri-verify/src/runners/mod.rs#L41) | Name and version of the execution backend. |
| [`capabilities: BuildRunnerCapabilities`](../../../stellar-colibri-verify/src/runners/mod.rs#L43) | Isolation and resource features reported by the backend. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri-verify/src/runners/mod.rs#L27) | Write the value through a Serde serializer. |

## Function demultiplex_docker_logs

Accept a raw CLI buffer or Docker's multiplexed binary log format.

`pub fn demultiplex_docker_logs(bytes: &[u8], maximum: usize) -> Result<DockerLogs>` · [Source](../../../stellar-colibri-verify/src/runners/logs.rs#L86)

## Function detect_docker_options

Look for a Docker endpoint in the supplied set of candidate paths.

`pub fn detect_docker_options(paths: &[PathBuf]) -> Result<DockerConnection>` · [Source](../../../stellar-colibri-verify/src/runners/config.rs#L30)

## Trait DockerBuildClient

The two operations needed from a Docker client. Adapters can provide native engine calls or delegate to the shell-free CLI implementation.

`pub trait DockerBuildClient: Send + Sync` · [Source](../../../stellar-colibri-verify/src/runners/process.rs#L19)

| Method | Behavior |
| --- | --- |
| [`async fn execute(&self, args: &[&str]) -> Result<String>`](../../../stellar-colibri-verify/src/runners/process.rs#L21) | Execute a Docker control operation and return its textual output. |
| [`async fn start(&self, id: &str, maximum: usize) -> Result<AttachedContainer>`](../../../stellar-colibri-verify/src/runners/process.rs#L23) | Start the identified container and return its pending result with bounded output. |

**Available implementations**

- [`impl DockerBuildClient for DockerCommand`](../../../stellar-colibri-verify/src/runners/process.rs#L83)

## Struct DockerBuildRunner

Docker backend for running a digest-pinned contract build.

`pub struct DockerBuildRunner` · [Source](../../../stellar-colibri-verify/src/runners/runner.rs#L25)

| Method | Behavior |
| --- | --- |
| [`pub fn new(config: DockerBuildRunnerConfig) -> Result<Self>`](../../../stellar-colibri-verify/src/runners/runner.rs#L32) | Resolve the daemon endpoint and construct the default Docker backend. |
| [`pub fn from_docker_client(config: DockerBuildRunnerConfig, client: Arc<dyn DockerBuildClient>) -> Result<Self>`](../../../stellar-colibri-verify/src/runners/runner.rs#L37) | Supply an alternative Docker client for the configured container lifecycle. |

**Conversions and other implementations**

- [`impl ContractBuildRunner for DockerBuildRunner`](../../../stellar-colibri-verify/src/runners/runner.rs#L76)

## Struct DockerBuildRunnerConfig

Daemon connection, container naming and image retrieval options.

`pub struct DockerBuildRunnerConfig` · [Source](../../../stellar-colibri-verify/src/runners/config.rs#L53)

[Default implementation](../../../stellar-colibri-verify/src/runners/config.rs#L52).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`connection: DockerConnectionConfig`](../../../stellar-colibri-verify/src/runners/config.rs#L55) | `DockerConnectionConfig::default()` | Docker host and socket selection. |
| [`container_name_prefix: Option<String>`](../../../stellar-colibri-verify/src/runners/config.rs#L57) | `None` | Prefix for uniquely named verification containers. |
| [`pull: PullPolicy`](../../../stellar-colibri-verify/src/runners/config.rs#L59) | `PullPolicy::default()` | Choose whether to pull the image or use a cached copy. |

## Import DockerCommand

Re-export of [`stellar_colibri_testkit::DockerCommand`](../testkit/README.md#struct-dockercommand). Both import paths refer to the same definition. [Import](../../../stellar-colibri-verify/src/runners/config.rs#L3)

## Import DockerConnection

Re-export of [`stellar_colibri_testkit::DockerConnection`](../testkit/README.md#struct-dockerconnection). Both import paths refer to the same definition. [Import](../../../stellar-colibri-verify/src/runners/config.rs#L3)

## Struct DockerConnectionConfig

Optional Docker endpoint overrides shared with Quickstart discovery.

`pub struct DockerConnectionConfig` · [Source](../../../stellar-colibri-verify/src/runners/config.rs#L7)

[Default implementation](../../../stellar-colibri-verify/src/runners/config.rs#L6).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`docker_host: Option<String>`](../../../stellar-colibri-verify/src/runners/config.rs#L9) | `None` | Explicit Docker host URI. |
| [`docker_socket_path: Option<PathBuf>`](../../../stellar-colibri-verify/src/runners/config.rs#L11) | `None` | Explicit local daemon socket. |

| Method | Behavior |
| --- | --- |
| [`pub fn discover(&self) -> Result<DockerConnection>`](../../../stellar-colibri-verify/src/runners/config.rs#L22) | Resolve an endpoint using overrides and the local environment. |

## Struct DockerLogs

Output streams captured separately during a Docker build.

`pub struct DockerLogs` · [Source](../../../stellar-colibri-verify/src/runners/logs.rs#L6)

[Default implementation](../../../stellar-colibri-verify/src/runners/logs.rs#L5).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`stdout: String`](../../../stellar-colibri-verify/src/runners/logs.rs#L8) | `""` | Standard output subject to the configured log limit. |
| [`stderr: String`](../../../stellar-colibri-verify/src/runners/logs.rs#L10) | `""` | Standard error subject to the configured log limit. |

## Function get_docker_user_from_source_owner

Format a Docker user argument when both source owner IDs are known.

`pub fn get_docker_user_from_source_owner(uid: Option<u32>, gid: Option<u32>) -> Option<String>` · [Source](../../../stellar-colibri-verify/src/runners/config.rs#L82)

## Enum PullPolicy

Always pull the approved digest by default. Cached mode never pulls an image.

`pub enum PullPolicy` · [Source](../../../stellar-colibri-verify/src/runners/config.rs#L44)

[Default implementation](../../../stellar-colibri-verify/src/runners/config.rs#L43) selects `PullPolicy::Always`.

| Variant and payload | Behavior |
| --- | --- |
| [`Always`](../../../stellar-colibri-verify/src/runners/config.rs#L47) | Pull the approved image before each run. |
| [`Cached`](../../../stellar-colibri-verify/src/runners/config.rs#L49) | Require the exact approved image in the local Docker cache. |

## Function resolve_docker_options

Resolve a Docker connection from overrides, a host variable and socket candidates.

`pub fn resolve_docker_options(config: &DockerConnectionConfig, env: Option<&str>, paths: &[PathBuf]) -> Result<DockerConnection>` · [Source](../../../stellar-colibri-verify/src/runners/config.rs#L34)
