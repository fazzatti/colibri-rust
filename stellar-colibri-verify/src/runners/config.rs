use super::*;
use stellar_colibri_testkit::QuickstartOptions;
pub use stellar_colibri_testkit::{DockerCommand, DockerConnection};

/// Optional Docker endpoint overrides shared with Quickstart discovery.
#[derive(Default, Clone, Debug)]
pub struct DockerConnectionConfig {
    /// Explicit Docker host URI.
    pub docker_host: Option<String>,
    /// Explicit local daemon socket.
    pub docker_socket_path: Option<PathBuf>,
}
impl DockerConnectionConfig {
    fn as_options(&self) -> QuickstartOptions {
        QuickstartOptions {
            docker_host: self.docker_host.clone(),
            docker_socket_path: self.docker_socket_path.clone(),
            ..Default::default()
        }
    }
    /// Resolve an endpoint using overrides and the local environment.
    pub fn discover(&self) -> Result<DockerConnection> {
        DockerConnection::discover(&self.as_options()).map_err(configuration_error)
    }
}
fn configuration_error(err: stellar_colibri_testkit::QuickstartError) -> ColibriError {
    BLDV_020.caused_by(err)
}
/// Look for a Docker endpoint in the supplied set of candidate paths.
pub fn detect_docker_options(paths: &[PathBuf]) -> Result<DockerConnection> {
    resolve_docker_options(&DockerConnectionConfig::default(), None, paths)
}
/// Resolve a Docker connection from overrides, a host variable and socket candidates.
pub fn resolve_docker_options(
    config: &DockerConnectionConfig,
    env: Option<&str>,
    paths: &[PathBuf],
) -> Result<DockerConnection> {
    DockerConnection::resolve(&config.as_options(), env, paths.iter().cloned())
        .map_err(configuration_error)
}
/// Always pull the approved digest by default. Cached mode never pulls an image.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PullPolicy {
    /// Pull the approved image before each run.
    #[default]
    Always,
    /// Require the exact approved image in the local Docker cache.
    Cached,
}
/// Daemon connection, container naming and image retrieval options.
#[derive(Default, Clone, Debug)]
pub struct DockerBuildRunnerConfig {
    /// Docker host and socket selection.
    pub connection: DockerConnectionConfig,
    /// Prefix for uniquely named verification containers.
    pub container_name_prefix: Option<String>,
    /// Choose whether to pull the image or use a cached copy.
    pub pull: PullPolicy,
}
impl DockerBuildRunnerConfig {
    pub(super) fn prefix(&self) -> Result<String> {
        let prefix = self
            .container_name_prefix
            .as_deref()
            .unwrap_or("colibri-build-verification")
            .trim();
        if !prefix
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
            || !prefix
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'))
        {
            return Err(BLDV_132.error("Choose a valid Docker container name prefix"));
        }
        Ok(prefix.into())
    }
}
/// Format a Docker user argument when both source owner IDs are known.
pub fn get_docker_user_from_source_owner(uid: Option<u32>, gid: Option<u32>) -> Option<String> {
    uid.zip(gid).map(|(u, g)| format!("{u}:{g}"))
}
pub(super) fn owner(meta: &std::fs::Metadata) -> Option<String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        get_docker_user_from_source_owner(Some(meta.uid()), Some(meta.gid()))
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        None
    }
}
