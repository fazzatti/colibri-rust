//! Docker CLI transport, with explicit daemon and published-host selection.
use crate::{LogLevel, Logger};
use crate::{
    QuickstartError::{Container, DockerConfiguration},
    QuickstartOptions, QuickstartResult,
};
use std::{
    collections::BTreeSet,
    path::PathBuf,
    process::{Output, Stdio},
    time::Duration,
};
use tokio::process::{Child, Command};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    time::Instant,
};

const LOCAL: &str = "127.0.0.1";

fn invalid(message: &str) -> crate::QuickstartError {
    DockerConfiguration(message.into())
}

/// Docker CLI endpoint and the host on which Quickstart publishes HTTP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockerConnection {
    /// Explicit Docker host or local socket when one was resolved.
    pub endpoint: Option<String>,
    /// Hostname used to reach the daemon’s published container ports.
    pub published_host: String,
    /// Whether this daemon connection uses TLS.
    pub tls: bool,
}
impl Default for DockerConnection {
    fn default() -> Self {
        Self {
            endpoint: None,
            published_host: LOCAL.into(),
            tls: false,
        }
    }
}
impl DockerConnection {
    /// Resolve a Unix socket, Windows named pipe or remote TCP endpoint.
    pub fn parse(value: &str) -> QuickstartResult<Self> {
        let s = value.trim();
        if s.starts_with('/') {
            return Self::parse(&format!("unix://{s}"));
        }
        if s.starts_with("unix:///") || s.starts_with("npipe://") {
            return Ok(Self {
                endpoint: Some(s.into()),
                ..Self::default()
            });
        }
        let url = url::Url::parse(s).map_err(|_| invalid("invalid Docker endpoint"))?;
        let tls = match url.scheme() {
            "http" | "tcp" => false,
            "https" => true,
            _ => return Err(invalid("expected unix, npipe, tcp, http or https")),
        };
        if !url.username().is_empty() || url.password().is_some() {
            return Err(invalid("credentials in a Docker endpoint are unsupported"));
        }
        let host = url
            .host_str()
            .ok_or_else(|| invalid("missing Docker hostname"))?;
        let port = url.port().unwrap_or(if tls { 2376 } else { 2375 });
        let ip = match host {
            "0.0.0.0" | "[::]" => LOCAL,
            v => v,
        };
        Ok(Self {
            endpoint: Some(format!("tcp://{host}:{port}")),
            published_host: ip.into(),
            tls,
        })
    }

    /// Prefer explicit options, then DOCKER_HOST, then canonicalized local sockets.
    pub fn resolve(
        options: &QuickstartOptions,
        env: Option<&str>,
        sockets: impl IntoIterator<Item = PathBuf>,
    ) -> QuickstartResult<Self> {
        Self::from_candidates(options, env, &mut sockets.into_iter())
    }
    fn from_candidates(
        options: &QuickstartOptions,
        env: Option<&str>,
        sockets: &mut dyn Iterator<Item = PathBuf>,
    ) -> QuickstartResult<Self> {
        if let Some(path) = &options.docker_socket_path {
            if !path.is_absolute() {
                return Err(invalid("docker_socket_path must be absolute"));
            }
            let name = path
                .to_str()
                .ok_or_else(|| invalid("socket path is not UTF-8"))?;
            let explicit = Self {
                endpoint: Some(format!("unix://{name}")),
                ..Default::default()
            };
            if let Some(host) = &options.docker_host
                && host.starts_with("unix:")
                && explicit != Self::parse(host)?
            {
                return Err(invalid("conflicting socket paths"));
            }
            return Ok(explicit);
        }
        if let Some(v) = options.docker_host.as_deref().or(env) {
            return Self::parse(v);
        }
        let paths = sockets
            .filter_map(|p| p.canonicalize().ok())
            .collect::<BTreeSet<_>>();
        match paths.len() {
            0 => Ok(Self::default()),
            1 => Self::parse(&paths.first().unwrap().to_string_lossy()),
            _ => Err(invalid(
                "multiple Docker sockets detected, please specify one",
            )),
        }
    }
    /// Resolve options, Docker environment and supported local socket locations.
    pub fn discover(options: &QuickstartOptions) -> QuickstartResult<Self> {
        let mut paths = vec![PathBuf::from("/var/run/docker.sock")];
        for home in std::env::var_os("HOME").map(PathBuf::from).into_iter() {
            paths.extend(
                [
                    ".docker/run/docker.sock",
                    ".orbstack/run/docker.sock",
                    ".colima/default/docker.sock",
                ]
                .map(|p| home.join(p)),
            );
        }
        Self::resolve(options, std::env::var("DOCKER_HOST").ok().as_deref(), paths)
    }
}

/// A Docker operation. Implement this trait to inject a different daemon adapter.
#[async_trait::async_trait]
pub trait Docker: Send + Sync {
    /// Execute Docker arguments without shell interpolation.
    async fn execute(&self, args: &[&str]) -> QuickstartResult<String>;
    /// A driver may override this to deliver live transfer progress.
    async fn pull(
        &self,
        image: &str,
        _logger: &dyn Logger,
        _threshold: LogLevel,
    ) -> QuickstartResult<()> {
        self.execute(&["pull", image]).await.map(drop)
    }
    /// Host on which mapped Quickstart ports are reachable.
    fn published_host(&self) -> &str {
        LOCAL
    }
    /// Optionally spawn a process that follows this container’s logs.
    fn follow(&self, _id: &str) -> QuickstartResult<Option<Child>> {
        Ok(None)
    }
}

/// Shell-free driver using the Docker CLI's client authentication and contexts.
#[derive(Debug, Clone)]
pub struct DockerCommand {
    /// Connection settings applied to Docker invocations.
    pub connection: DockerConnection,
    program: PathBuf,
}
impl Default for DockerCommand {
    fn default() -> Self {
        Self::new(DockerConnection::default())
    }
}
fn output_text(output: Output) -> QuickstartResult<String> {
    if !output.status.success() {
        return Err(Container(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
fn io_error(error: std::io::Error) -> crate::QuickstartError {
    DockerConfiguration(error.to_string())
}
impl DockerCommand {
    /// Use Docker’s CLI executable with the selected connection.
    pub fn new(connection: DockerConnection) -> Self {
        Self {
            connection,
            program: "docker".into(),
        }
    }
    /// Use an explicit Docker client binary, without a shell or extra flags.
    #[must_use]
    pub fn with_program(mut self, program: impl Into<PathBuf>) -> Self {
        self.program = program.into();
        self
    }
    /// New Docker process with the selected endpoint and TLS settings.
    pub fn command(&self) -> Command {
        let mut cmd = Command::new(&self.program);
        cmd.stdin(Stdio::null()).kill_on_drop(true);
        if let Some(host) = &self.connection.endpoint {
            cmd.env_remove("DOCKER_CONTEXT").args(["--host", host]);
        }
        if self.connection.tls {
            cmd.arg("--tlsverify");
        }
        cmd
    }
}
#[async_trait::async_trait]
impl Docker for DockerCommand {
    fn published_host(&self) -> &str {
        &self.connection.published_host
    }
    async fn execute(&self, args: &[&str]) -> QuickstartResult<String> {
        self.command()
            .args(args)
            .output()
            .await
            .map_err(io_error)
            .and_then(output_text)
    }
    async fn pull(
        &self,
        image: &str,
        logger: &dyn Logger,
        threshold: LogLevel,
    ) -> QuickstartResult<()> {
        let mut child = self
            .command()
            .args(["pull", image])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(io_error)?;
        let stdout = child.stdout.take().expect("piped image transfer progress");
        let progress = async {
            let mut lines = BufReader::new(stdout).lines();
            let mut last: Option<Instant> = None;
            while let Some(line) = lines.next_line().await? {
                if threshold <= LogLevel::Info
                    && last.is_none_or(|t| t.elapsed() >= Duration::from_secs(1))
                {
                    logger.log(LogLevel::Info, &line);
                    last = Some(Instant::now());
                }
            }
            Ok::<_, std::io::Error>(())
        };
        futures::future::try_join(progress, child.wait_with_output())
            .await
            .map_err(io_error)
            .and_then(|(_, output)| output_text(output))
            .map(drop)
    }
    fn follow(&self, id: &str) -> QuickstartResult<Option<Child>> {
        self.command()
            .args(["logs", "--follow", id])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map(Some)
            .map_err(|e| Container(e.to_string()))
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "PascalCase")]
/// Docker state and published network bindings for one Quickstart instance.
pub struct ContainerInspectInfo {
    /// Docker’s opaque, immutable container ID.
    pub id: String,
    /// Name reported by Docker, typically with a leading slash.
    pub name: String,
    /// Current lifecycle observation.
    pub state: ContainerState,
    /// Image, startup arguments and ownership labels.
    pub config: ContainerConfig,
    /// Raw port bindings and network attachment metadata.
    pub network_settings: serde_json::Value,
}
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "PascalCase")]
/// Container lifecycle as reported by the Docker daemon.
pub struct ContainerState {
    /// Whether the container process is currently running.
    pub running: bool,
    /// Docker state name, for example `running` or `exited`.
    pub status: String,
}
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "PascalCase")]
/// The subset of Docker configuration used to validate a managed instance.
pub struct ContainerConfig {
    /// Image reference supplied when the container was created.
    pub image: String,
    /// Quickstart command arguments as reported by Docker.
    pub cmd: Option<Vec<String>>,
    /// Container labels used for ownership and instance checks.
    pub labels: Option<std::collections::HashMap<String, String>>,
}

impl ContainerInspectInfo {
    /// Require the first valid host mapping for Quickstart’s TCP port 8000.
    pub fn port(&self) -> QuickstartResult<u16> {
        self.network_settings["Ports"]["8000/tcp"][0]["HostPort"]
            .as_str()
            .and_then(|s| s.parse::<u16>().ok())
            .filter(|p| *p != 0)
            .ok_or_else(|| Container("no mapped Quickstart HTTP port".into()))
    }
    /// Return the first nonempty address on the container’s attached networks.
    pub fn ip(&self) -> QuickstartResult<String> {
        self.network_settings["Networks"]
            .as_object()
            .into_iter()
            .flat_map(|m| m.values())
            .find_map(|v| v["IPAddress"].as_str().filter(|ip| !ip.is_empty()))
            .map(str::to_owned)
            .ok_or_else(|| Container("missing container network address".into()))
    }
}

pub(crate) async fn inspect(
    docker: &dyn Docker,
    id: &str,
) -> QuickstartResult<ContainerInspectInfo> {
    let raw = docker
        .execute(&["container", "inspect", "--format", "{{json .}}", id])
        .await?;
    serde_json::from_str(&raw)
        .map_err(|e| Container(format!("invalid Docker inspection for {id}: {e}")))
}
