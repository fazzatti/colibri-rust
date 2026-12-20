//! Docker builds execute an exact argument vector in a new container. The only
//! bind mount is a disposable source directory. Network access is opt-in.
use super::*;
use async_trait::async_trait;
use std::{path::PathBuf, sync::Arc};
mod config;
mod logs;
pub use config::*;
pub use logs::*;
/// Validated inputs passed to a contract build backend.
#[derive(Clone, Debug)]
pub struct ContractBuildPlan {
    /// Host workspace containing the source tree.
    pub source_directory: PathBuf,
    /// Approved builder image with its digest.
    pub image: ContainerImageDetails,
    /// Process arguments in execution order.
    pub arguments: Vec<String>,
    /// Rust toolchain selected for the builder.
    pub rustup_toolchain: String,
    /// Explicit permission to use networking inside the build.
    pub allow_network: bool,
    /// Execution time and output budgets.
    pub limits: BuildVerificationLimits,
}
/// Execution evidence returned by a build backend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContractBuildRunnerOutput {
    /// Process result code.
    pub exit_code: i32,
    /// Captured standard output.
    pub stdout: String,
    /// Captured standard error.
    pub stderr: String,
    /// Elapsed time in milliseconds.
    pub duration_ms: u64,
    /// Digest of the image used at runtime.
    pub runtime_image_digest: String,
    /// Name and version of the execution backend.
    pub runner: VersionInfo,
    /// Isolation and resource features reported by the backend.
    pub capabilities: BuildRunnerCapabilities,
}
/// Execute a validated plan and report the environment that produced its artifacts.
#[async_trait]
pub trait ContractBuildRunner: Send + Sync {
    /// Build in the plan's source directory within the supplied resource limits.
    async fn run(&self, input: &ContractBuildPlan) -> Result<ContractBuildRunnerOutput>;
}
mod container;
mod process;
mod runner;
pub use container::{build_container_arguments, build_docker_command};
pub use process::*;
pub use runner::*;
