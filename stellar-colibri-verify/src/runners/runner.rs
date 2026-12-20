use super::container::{OwnedContainer, execute, prepare};
use super::*;
use std::time::{Duration, Instant};
pub(super) fn normalize(e: ColibriError, code: ErrorCode) -> ColibriError {
    if e.code.starts_with("BLDV_") {
        e
    } else {
        code.caused_by(e)
    }
}
/// Preserve the original failure while recording a secondary cleanup failure.
pub fn attach_docker_cleanup_failure(primary: ColibriError, cleanup: ColibriError) -> ColibriError {
    let primary = normalize(primary, BLDV_095);
    let mut data = primary
        .data()
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    data.insert("cleanupFailure".into(), cleanup.to_json());
    primary.with_data(Value::Object(data))
}

/// Docker backend for running a digest-pinned contract build.
#[derive(Clone)]
pub struct DockerBuildRunner {
    client: Arc<dyn DockerBuildClient>,
    prefix: String,
    pull: PullPolicy,
}
impl DockerBuildRunner {
    /// Resolve the daemon endpoint and construct the default Docker backend.
    pub fn new(config: DockerBuildRunnerConfig) -> Result<Self> {
        let docker = DockerCommand::new(config.connection.discover()?);
        Self::from_docker_client(config, Arc::new(docker))
    }
    /// Supply an alternative Docker client for the configured container lifecycle.
    pub fn from_docker_client(
        config: DockerBuildRunnerConfig,
        client: Arc<dyn DockerBuildClient>,
    ) -> Result<Self> {
        config.prefix().map(|prefix| Self {
            client,
            prefix,
            pull: config.pull,
        })
    }
    async fn run_attached(&self, id: &str, limits: &BuildVerificationLimits) -> Result<DockerLogs> {
        let mut attached = self
            .client
            .start(id, limits.max_log_bytes)
            .await
            .map_err(|e| normalize(e, BLDV_037))?;
        let timeout = Duration::from_millis(limits.timeout_ms);
        match tokio::time::timeout(timeout, &mut attached).await {
            Ok(result) => {
                let exit = result.map_err(|e| normalize(e, BLDV_038))?;
                if exit.status != 0 {
                    return Err(BLDV_025.data(json!({"exitCode":exit.status,"stdout":exit.logs.stdout,"stderr":exit.logs.stderr})));
                }
                Ok(exit.logs)
            }
            Err(_) => {
                execute(&*self.client, &["kill", id], BLDV_039).await?;
                let logs = tokio::time::timeout(Duration::from_secs(5), attached)
                    .await
                    .ok()
                    .and_then(Result::ok)
                    .map(|e| e.logs)
                    .unwrap_or_default();
                Err(BLDV_024.data(json!({"timeoutMs":limits.timeout_ms,"stdout":logs.stdout,"stderr":logs.stderr})))
            }
        }
    }
}
#[async_trait]
impl ContractBuildRunner for DockerBuildRunner {
    async fn run(&self, input: &ContractBuildPlan) -> Result<ContractBuildRunnerOutput> {
        let args = build_container_arguments(input, &self.prefix)?;
        prepare(&*self.client, &input.image, self.pull).await?;
        let started = Instant::now();
        let container = OwnedContainer::create(self.client.clone(), args).await?;
        let primary = self.run_attached(container.id(), &input.limits).await;
        let elapsed = started.elapsed();
        let cleanup = container.close().await;
        let logs = match (primary, cleanup) {
            (Err(primary), Err(cleanup)) => {
                return Err(attach_docker_cleanup_failure(primary, cleanup));
            }
            (Err(e), _) | (_, Err(e)) => return Err(e),
            (Ok(logs), Ok(())) => logs,
        };
        Ok(ContractBuildRunnerOutput {
            exit_code: 0,
            stdout: logs.stdout,
            stderr: logs.stderr,
            duration_ms: elapsed.as_millis().try_into().unwrap_or(u64::MAX),
            runtime_image_digest: input.image.manifest_digest.clone(),
            runner: VersionInfo {
                name: "colibri-docker".into(),
                version: "1".into(),
            },
            capabilities: BuildRunnerCapabilities {
                network_isolation: true,
                read_only_root_filesystem: true,
                cpu_limit: true,
                memory_limit: true,
                pid_limit: true,
                timeout: true,
                hard_disk_limit: false,
            },
        })
    }
}
