use BuildVerificationCliExitCode as Exit;
use BuildVerificationStage as Stage;
use ContractBuildVerificationInput as Request;
use ContractBuildVerificationResult as Report;
use VerificationLogFormat as Format;
use async_trait::async_trait;
use serde_json::{Value, json};
use std::{
    fs, io,
    path::Path,
    sync::{Arc, Mutex},
};
use stellar_colibri::{
    NetworkConfig,
    xdr::{ContractId, Hash},
};
use stellar_colibri_verify::{cli::*, codes::*, *};
use tempfile::tempdir;
const EMPTY: &[u8] = b"\0asm\x01\0\0\0";
const HASH: &str = "5fdf963895895d6f9420b737172087489681eb45725a6bea32b5802a0f17907e";
const IMAGE: &str = "docker.io/stellar/stellar-cli@sha256:ccdebe3bd4af47e01f275c3da6caeb2752d02b06bc8bc1b3db534432498810c0";
fn id() -> String {
    ContractId(Hash([4; 32])).to_string()
}
fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}
fn flags(items: &[&str]) -> ParsedBuildVerificationFlags {
    parse_build_verification_flags(&args(items)).unwrap()
}

#[derive(Default)]
struct Io {
    out: Mutex<Vec<String>>,
    err: Arc<Mutex<Vec<String>>>,
    interactive: bool,
    raw: bool,
}
impl Io {
    fn standard() -> Arc<Self> {
        Arc::new(Self::default())
    }
    fn interactive() -> Arc<Self> {
        Arc::new(Self {
            interactive: true,
            raw: true,
            ..Default::default()
        })
    }
    fn output(&self) -> String {
        self.out.lock().unwrap().join("\n")
    }
    fn errors(&self) -> String {
        self.err.lock().unwrap().join("\n")
    }
    fn error_json(&self) -> Value {
        serde_json::from_str(&self.errors()).unwrap()
    }
}
#[async_trait]
impl BuildVerificationCliIo for Io {
    fn stdout(&self, s: &str) {
        self.out.lock().unwrap().push(s.into());
    }
    fn stderr(&self, s: &str) {
        self.err.lock().unwrap().push(s.into());
    }
    fn stderr_is_terminal(&self) -> bool {
        self.interactive
    }
    fn raw_writer(&self) -> Option<RawWriter> {
        let values = self.err.clone();
        if self.raw {
            Some(Arc::new(move |s| values.lock().unwrap().push(s.into())))
        } else {
            None
        }
    }
    fn env(&self, name: &str) -> io::Result<Option<String>> {
        match name {
            "KEY" => Ok(Some("explicit-test-token".into())),
            "EMPTY" => Ok(Some(" ".into())),
            "FORBIDDEN" => Err(io::Error::from(io::ErrorKind::PermissionDenied)),
            _ => Ok(None),
        }
    }
    async fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        match path.to_str().unwrap() {
            "local.wasm" => Ok(EMPTY.to_vec()),
            "invalid.wasm" => Ok(vec![1, 2]),
            "recipe.json" => {
                Ok(serde_json::to_vec(&json!({"image":IMAGE,"options":["--locked"]})).unwrap())
            }
            "invalid.json" => Ok(vec![b'{']),
            _ => Err(io::Error::from(io::ErrorKind::NotFound)),
        }
    }
}
fn event(stage: Stage) -> VerificationLogEvent {
    VerificationLogEvent {
        timestamp: "now".into(),
        stage,
        level: Level::Info,
        code: "WORK".into(),
        message: "working".into(),
        data: None,
    }
}
fn evidence() -> ContractBuildVerificationEvidence {
    let mut e = create_verification_evidence(ContractBuildVerificationMode::StrictSep58, "now");
    e.logs.push(event(Stage::ResolveVerificationTarget));
    e
}
fn success() -> Report {
    Report::Verified {
        evidence: Box::new(evidence()),
    }
}
fn mismatch() -> Report {
    Report::Mismatch {
        evidence: Box::new(evidence()),
    }
}
fn na() -> Report {
    Report::NotApplicable {
        reason: NotApplicableReason::StellarAssetContract,
        target_wasm_hash: None,
        evidence: Box::new(evidence()),
    }
}
fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
#[derive(Default)]
struct Recorded {
    options: Mutex<Option<ContractBuildVerifierOptions>>,
    inputs: Mutex<Vec<Request>>,
    documents: Mutex<Vec<Value>>,
    logs: Mutex<Vec<(Vec<VerificationLogEvent>, Format)>>,
}
#[derive(Clone, Copy, Default)]
enum Fail {
    #[default]
    Off,
    Error(ErrorCode),
    Panic,
}
impl Fail {
    fn check(&self) -> Result<()> {
        match self {
            Self::Off => Ok(()),
            Self::Error(e) => Err(e.failure()),
            Self::Panic => panic!("adapter"),
        }
    }
}
#[derive(Clone)]
struct Backend {
    records: Arc<Recorded>,
    init: Fail,
    verify: Fail,
    evidence: Fail,
    logs: Fail,
    outcome: Result<Report>,
}
impl Default for Backend {
    fn default() -> Self {
        Self {
            records: Arc::default(),
            init: Fail::Off,
            verify: Fail::Off,
            evidence: Fail::Off,
            logs: Fail::Off,
            outcome: Ok(success()),
        }
    }
}
#[async_trait]
impl BuildVerificationCliDependencies for Backend {
    fn create_verifier(&self, opts: ContractBuildVerifierOptions) -> Result<Box<dyn CliVerifier>> {
        self.init.check()?;
        *self.records.options.lock().unwrap() = Some(opts);
        Ok(Box::new(self.clone()))
    }
    async fn write_evidence(&self, _: &Path, doc: &dyn VerificationEvidenceDocument) -> Result<()> {
        self.records.documents.lock().unwrap().push(doc.document());
        self.evidence.check()
    }
    async fn write_logs(
        &self,
        _: &Path,
        events: &[VerificationLogEvent],
        format: Format,
    ) -> Result<()> {
        self.records
            .logs
            .lock()
            .unwrap()
            .push((events.to_vec(), format));
        self.logs.check()
    }
}
#[async_trait]
impl CliVerifier for Backend {
    async fn verify(&self, input: Request) -> Result<Report> {
        self.records.inputs.lock().unwrap().push(input);
        let logger = self
            .records
            .options
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .logger
            .clone();
        if let Some(l) = logger {
            l.log(&event(Stage::ExecuteContractBuild)).await?;
        }
        self.verify.check()?;
        self.outcome.clone()
    }
}
mod display;
mod failure;
mod flags;
mod network;
mod progress;
mod run;
mod sources;
mod terminal;
