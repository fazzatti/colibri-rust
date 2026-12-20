//! Progress and filesystem settings common to both reproducible builds.
use std::{
    env,
    path::{Path, PathBuf},
};
use stellar_colibri_verify::{
    DockerBuildRunnerConfig, PullPolicy, Result, VerificationLogEvent, VerificationLogger,
    cli::format_build_verification_progress,
};

pub struct Progress;
#[async_trait::async_trait]
impl VerificationLogger for Progress {
    async fn log(&self, event: &VerificationLogEvent) -> Result<()> {
        eprintln!("{}", format_build_verification_progress(event));
        Ok(())
    }
}

pub fn output() -> std::io::Result<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".local/verification");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn docker() -> DockerBuildRunnerConfig {
    let pull = if env::args().any(|arg| arg == "--cached") {
        PullPolicy::Cached
    } else {
        PullPolicy::Always
    };
    DockerBuildRunnerConfig {
        pull,
        ..Default::default()
    }
}
/// Report elapsed time while Docker runs a build, even during quiet compiler phases.
pub struct Elapsed(tokio::task::JoinHandle<()>);

impl Elapsed {
    pub fn start() -> Self {
        Self(tokio::spawn(async {
            let start = std::time::Instant::now();
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(15)).await;
                eprintln!(
                    "Verification in progress ({}s elapsed)…",
                    start.elapsed().as_secs()
                );
            }
        }))
    }
}
impl Drop for Elapsed {
    fn drop(&mut self) {
        self.0.abort();
    }
}
