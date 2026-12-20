use super::*;
use BuildVerificationCliExitCode as Exit;
use ContractBuildVerificationResult as Report;
use ParsedBuildVerificationFlags as Flags;
use futures::FutureExt;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Process outcomes for scripts invoking `colibri-verify`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BuildVerificationCliExitCode {
    /// The selected build artifact matched the target.
    Verified = 0,
    /// Verification could not complete.
    Failed = 1,
    /// The artifact was rebuilt but differs from the target.
    Mismatch = 2,
    /// The target does not support verification.
    NotApplicable = 3,
}

/// Minimal verifier interface for the command runner.
#[async_trait]
pub trait CliVerifier: Send + Sync {
    /// Verify the requested target using the configured dependencies.
    async fn verify(&self, input: ContractBuildVerificationInput) -> Result<Report>;
}
#[async_trait]
impl CliVerifier for ContractBuildVerifier {
    async fn verify(&self, input: ContractBuildVerificationInput) -> Result<Report> {
        self.verify(input).await
    }
}
/// Replace construction and output persistence when embedding the CLI.
#[async_trait]
pub trait BuildVerificationCliDependencies: Send + Sync {
    /// Construct a verifier from command options.
    fn create_verifier(
        &self,
        options: ContractBuildVerifierOptions,
    ) -> Result<Box<dyn CliVerifier>> {
        ContractBuildVerifier::new(options).map(|v| Box::new(v) as Box<dyn CliVerifier>)
    }
    /// Persist evidence to the requested destination.
    async fn write_evidence(
        &self,
        path: &Path,
        document: &dyn VerificationEvidenceDocument,
    ) -> Result<()> {
        write_verification_evidence(path, document).await
    }
    /// Write captured build logs and return the corresponding output.
    async fn write_logs(
        &self,
        path: &Path,
        events: &[VerificationLogEvent],
        format: VerificationLogFormat,
    ) -> Result<()> {
        write_verification_logs(path, events, format).await
    }
}
/// CLI dependencies backed by the native verifier and filesystem writers.
#[derive(Clone, Copy, Default)]
pub struct DefaultCliDependencies;
impl BuildVerificationCliDependencies for DefaultCliDependencies {}

fn normalize(e: ColibriError, fallback: ErrorCode) -> ColibriError {
    if e.is(GEN_000) {
        fallback.caused_by(e)
    } else {
        e
    }
}
fn log_format(flags: &Flags) -> Result<VerificationLogFormat> {
    let format = match flags.value("log-format") {
        None => return Ok(VerificationLogFormat::Jsonl),
        Some("jsonl") => VerificationLogFormat::Jsonl,
        Some("text") => VerificationLogFormat::Text,
        _ => return Err(BLDV_111.error("Choose jsonl or text for --log-format")),
    };
    if !flags.has("logs") {
        return Err(BLDV_112.error("Provide --logs with --log-format"));
    }
    Ok(format)
}
fn options(flags: &Flags, io: &dyn BuildVerificationCliIo) -> Result<ContractBuildVerifierOptions> {
    let network = verification_network_from_flags(flags)?;
    let github_token = verification_github_token_from_flags(flags, io)?;
    Ok(ContractBuildVerifierOptions {
        network,
        github_token,
        allow_build_network: flags.has("allow-build-network"),
        docker: DockerBuildRunnerConfig {
            container_name_prefix: flags.value("container-name-prefix").map(String::from),
            ..Default::default()
        },
        ..Default::default()
    })
}
fn initialize(
    deps: &dyn BuildVerificationCliDependencies,
    options: ContractBuildVerifierOptions,
) -> Result<Box<dyn CliVerifier>> {
    catch_unwind(AssertUnwindSafe(|| deps.create_verifier(options)))
        .unwrap_or_else(|_| Err(BLDV_131.failure()))
        .map_err(|e| normalize(e, BLDV_131))
}
// Verifier factories may retain the logger. Cancel the visual indicator
// independently when this run finishes, is cancelled or unwinds.
struct ProgressGuard(Arc<Progress>);
impl Drop for ProgressGuard {
    fn drop(&mut self) {
        self.0.finish();
    }
}
struct Run<'a> {
    io: Arc<dyn BuildVerificationCliIo>,
    deps: &'a dyn BuildVerificationCliDependencies,
    json: bool,
    evidence: Option<PathBuf>,
    logs: Option<PathBuf>,
    format: VerificationLogFormat,
    completed: Option<ContractBuildVerificationEvidence>,
}
impl Run<'_> {
    async fn verify(&self, flags: &Flags, input: ContractBuildVerificationInput) -> Result<Report> {
        let mut options = options(flags, self.io.as_ref())?;
        let progress = (!self.json && !flags.has("quiet") && self.io.stderr_is_terminal())
            .then(|| Arc::new(Progress::new(self.io.clone())));
        options.logger = progress.clone().map(|p| p as Arc<dyn VerificationLogger>);
        let _guard = progress.map(ProgressGuard);
        let verifier = initialize(self.deps, options)?;
        verifier.verify(input).await
    }
    async fn evidence(&mut self, doc: &dyn VerificationEvidenceDocument) -> Result<()> {
        let Some(path) = self.evidence.take() else {
            return Ok(());
        };
        AssertUnwindSafe(self.deps.write_evidence(&path, doc))
            .catch_unwind()
            .await
            .unwrap_or_else(|_| Err(BLDV_030.failure()))
            .map_err(|e| normalize(e, BLDV_030))
    }
    async fn logs(&mut self, events: &[VerificationLogEvent]) -> Result<()> {
        let Some(path) = self.logs.take() else {
            return Ok(());
        };
        AssertUnwindSafe(self.deps.write_logs(&path, events, self.format))
            .catch_unwind()
            .await
            .unwrap_or_else(|_| Err(BLDV_073.failure()))
            .map_err(|e| normalize(e, BLDV_073))
    }
    async fn execute(&mut self, args: &[String]) -> Result<Exit> {
        let flags = parse_build_verification_flags(args)?;
        if args.is_empty() || flags.help()? {
            self.io.stdout(BUILD_VERIFICATION_CLI_HELP);
            return Ok(Exit::Verified);
        }
        self.evidence = flags.value("evidence").map(PathBuf::from);
        self.logs = flags.value("logs").map(PathBuf::from);
        self.format = log_format(&flags)?;
        let input = verification_input_from_flags(&flags, self.io.as_ref()).await?;
        let result = self.verify(&flags, input).await?;
        self.completed = Some(result.evidence().clone());
        self.evidence(&result).await?;
        self.logs(&result.evidence().logs).await?;
        Ok(self.success(&result))
    }
    fn success(&self, result: &Report) -> Exit {
        let text = if self.json {
            pretty(result)
        } else {
            format_build_verification_result_summary(result)
        };
        self.io.stdout(&text);
        match result.status() {
            VerificationStatus::Verified => Exit::Verified,
            VerificationStatus::Mismatch => Exit::Mismatch,
            VerificationStatus::NotApplicable => Exit::NotApplicable,
        }
    }
    async fn failure(&mut self, error: ColibriError) -> Exit {
        let mut report = build_verification_failure_report(&error, self.completed.as_ref());
        let mut other = vec![];
        if !error.is(BLDV_030)
            && let Err(e) = self.evidence(&report).await
        {
            other.push(e);
        }
        if !error.is(BLDV_073)
            && let Err(e) = self.logs(&report.logs).await
        {
            other.push(e);
        }
        if self.json {
            if !other.is_empty() {
                report.error["reportingErrors"] = Value::Array(
                    other
                        .iter()
                        .map(serialize_build_verification_error)
                        .collect(),
                );
            }
            self.io.stderr(&pretty(&report.error));
        } else {
            self.io
                .stderr(&format_build_verification_error_summary(&error));
            for e in other {
                self.io.stderr(&format_build_verification_error_summary(&e));
            }
        }
        Exit::Failed
    }
}
fn pretty(value: &impl Serialize) -> String {
    serde_json::to_string_pretty(value).expect("verification output contains only JSON data")
}

/// Run with injected I/O and dependencies, mapping errors to the command's exit codes.
pub async fn run_build_verification_cli_with(
    args: &[String],
    io: Arc<dyn BuildVerificationCliIo>,
    deps: &dyn BuildVerificationCliDependencies,
) -> Exit {
    let mut run = Run {
        io,
        deps,
        json: args.iter().any(|arg| arg == "--json"),
        evidence: None,
        logs: None,
        format: Default::default(),
        completed: None,
    };
    match AssertUnwindSafe(run.execute(args)).catch_unwind().await {
        Ok(Ok(exit)) => exit,
        Ok(Err(e)) => run.failure(normalize(e, BLDV_130)).await,
        Err(_) => run.failure(BLDV_130.failure()).await,
    }
}
/// Run from arguments after the executable name using native terminal output.
pub async fn run_build_verification_cli(args: &[String]) -> Exit {
    run_build_verification_cli_with(args, Arc::new(Terminal), &DefaultCliDependencies).await
}
