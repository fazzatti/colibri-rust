use super::*;
use futures::TryFutureExt;
use futures::future::{BoxFuture, try_join3};
use std::{process::Stdio, time::Duration};

/// Final container status and captured output.
#[derive(Debug, Clone)]
pub struct ContainerExit {
    /// Exit code reported by the container.
    pub status: i32,
    /// Standard output and error recorded during execution.
    pub logs: DockerLogs,
}
/// Completion of a started container, including independently bounded output.
pub type AttachedContainer = BoxFuture<'static, Result<ContainerExit>>;
/// The two operations needed from a Docker client. Adapters can provide
/// native engine calls or delegate to the shell-free CLI implementation.
#[async_trait]
pub trait DockerBuildClient: Send + Sync {
    /// Execute a Docker control operation and return its textual output.
    async fn execute(&self, args: &[&str]) -> Result<String>;
    /// Start the identified container and return its pending result with bounded output.
    async fn start(&self, id: &str, maximum: usize) -> Result<AttachedContainer>;
}
impl ContainerExit {
    fn from_state(state: &str, logs: DockerLogs) -> Result<Self> {
        let status = state
            .strip_prefix("exited:")
            .and_then(|v| v.parse().ok())
            .ok_or_else(|| BLDV_038.error("Container did not report a terminal exit code"))?;
        Ok(Self { status, logs })
    }
}
async fn wait_started(docker: &DockerCommand, id: &str) -> Result<()> {
    // The CLI returns its child handle before the daemon has started the
    // container. Begin the execution budget only after that transition.
    loop {
        let status = docker
            .execute(&["container", "inspect", "--format", "{{.State.Status}}", id])
            .await?;
        match status.as_str() {
            "running" | "exited" => return Ok(()),
            "created" => tokio::time::sleep(Duration::from_millis(15)).await,
            _ => return Err(BLDV_037.error("The container could not be started")),
        }
    }
}
fn wait_error(error: std::io::Error) -> ColibriError {
    BLDV_038.caused_by(error)
}
async fn attached(
    docker: DockerCommand,
    id: String,
    mut child: tokio::process::Child,
    maximum: usize,
) -> Result<ContainerExit> {
    let mut out = child.stdout.take().expect("stdout configured as a pipe");
    let mut err = child.stderr.take().expect("stderr configured as a pipe");
    try_join3(
        child.wait().map_err(wait_error),
        logs::read_text(&mut out, maximum),
        logs::read_text(&mut err, maximum),
    )
    .and_then(|(exit, stdout, stderr)| async move {
        let state = docker
            .execute(&[
                "container",
                "inspect",
                "--format",
                "{{.State.Status}}:{{.State.ExitCode}}",
                &id,
            ])
            .await?;
        let end = ContainerExit::from_state(&state, DockerLogs { stdout, stderr })?;
        if end.status == 0 && !exit.success() {
            return Err(BLDV_040.error("The Docker attachment ended before successful completion"));
        }
        Ok(end)
    })
    .await
}
#[async_trait]
impl DockerBuildClient for DockerCommand {
    async fn execute(&self, args: &[&str]) -> Result<String> {
        stellar_colibri_testkit::Docker::execute(self, args)
            .await
            .map_err(ColibriError::from_error)
    }
    async fn start(&self, id: &str, maximum: usize) -> Result<AttachedContainer> {
        let child = self
            .command()
            .args(["start", "--attach", id])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| BLDV_037.caused_by(e))?;
        tokio::time::timeout(Duration::from_secs(30), wait_started(self, id))
            .await
            .map_err(|e| BLDV_037.caused_by(e))??;
        Ok(Box::pin(attached(self.clone(), id.into(), child, maximum)))
    }
}

#[cfg(test)]
#[path = "../../tests/unit/runners/process.rs"]
mod tests;
