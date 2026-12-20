use async_trait::async_trait;
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use stellar_colibri_verify::{codes::*, *};
use tempfile::tempdir;
fn digest() -> String {
    format!("sha256:{}", "a".repeat(64))
}
fn reference() -> String {
    format!("docker.io/stellar/stellar-cli@{}", digest())
}
fn plan(dir: &Path) -> ContractBuildPlan {
    ContractBuildPlan {
        source_directory: dir.into(),
        image: ContainerImageDetails {
            reference: reference(),
            requested_digest: digest(),
            manifest_digest: digest(),
            registry: "docker.io".into(),
            repository: "stellar/stellar-cli".into(),
            architecture: Some("amd64".into()),
            os: Some("linux".into()),
            ..Default::default()
        },
        arguments: vec!["contract".into(), "build".into(), "--package=hello".into()],
        rustup_toolchain: "1.95.0".into(),
        allow_network: false,
        limits: Default::default(),
    }
}
fn id() -> String {
    "f".repeat(64)
}
fn inspection() -> serde_json::Value {
    json!({"RepoDigests":[reference()],"Config":{"Entrypoint":["stellar"],"WorkingDir":"/source"}})
}
#[derive(Default)]
struct Engine {
    calls: Mutex<Vec<Vec<String>>>,
    fail: Option<&'static str>,
    start: Option<ColibriError>,
    wait: Option<ColibriError>,
    raw: Option<String>,
    reply: Option<String>,
    exit: i32,
    cleanup_error: bool,
    create_pause: bool,
    delay_ms: u64,
    started: tokio::sync::Notify,
    create: tokio::sync::Notify,
    removed: tokio::sync::Notify,
}
impl Engine {
    fn runner(self: &Arc<Self>) -> DockerBuildRunner {
        DockerBuildRunner::from_docker_client(Default::default(), self.clone()).unwrap()
    }
    fn calls(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .map(|row| row[0].clone())
            .collect()
    }
}
#[async_trait]
impl DockerBuildClient for Engine {
    async fn execute(&self, args: &[&str]) -> Result<String> {
        self.calls
            .lock()
            .unwrap()
            .push(args.iter().map(|s| s.to_string()).collect());
        if Some(args[0]) == self.fail {
            return Err(ColibriError::unexpected());
        }
        match args[0] {
            "create" => {
                if self.fail == Some("panic") {
                    panic!("driver lost during create");
                }
                self.create.notify_one();
                if self.create_pause {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                Ok(self.reply.clone().unwrap_or_else(id))
            }
            "image" => Ok(self.raw.clone().unwrap_or_else(|| inspection().to_string())),
            "rm" => {
                self.removed.notify_one();
                if self.cleanup_error {
                    Err(ColibriError::unexpected())
                } else {
                    Ok(id())
                }
            }
            "pull" if self.fail == Some("stream") => Err(BLDV_032.failure()),
            "pull" if self.fail == Some("progress") => Err(BLDV_033.failure()),

            _ => Ok(String::new()),
        }
    }
    async fn start(&self, selected: &str, _: usize) -> Result<AttachedContainer> {
        assert_eq!(selected, id());
        self.started.notify_one();
        if let Some(e) = self.start.clone() {
            return Err(e);
        }
        let status = self.exit;
        let wait = self.wait.clone();
        let ms = self.delay_ms;
        Ok(Box::pin(async move {
            if ms > 0 {
                tokio::time::sleep(Duration::from_millis(ms)).await;
            }
            if let Some(e) = wait {
                return Err(e);
            }
            Ok(ContainerExit {
                status,
                logs: DockerLogs {
                    stdout: "compiler output".into(),
                    stderr: "diagnostic".into(),
                },
            })
        }))
    }
}
mod cli;
mod connection;
mod lifecycle;
mod logs;
mod plan;
