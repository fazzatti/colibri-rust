use async_trait::async_trait;
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use stellar_colibri::{
    NetworkConfig, wire,
    xdr::{ContractId, Hash, ScMetaEntry, ScMetaV0},
};
use stellar_colibri_verify::{codes::*, steps::*, *};
use tempfile::TempDir;

use ContractBuildVerificationInput as Request;
use ContractBuildVerificationMode as Mode;
use ContractBuildVerificationResult as Report;
use ContractBuildVerifierOptions as Options;
use VerificationProcessInput as Input;
use VerificationState::{Active, Complete};
use VerificationStatus as Status;
type Dependencies = Arc<BuildVerificationPipelineDependencies>;

const V1: &[u8] = include_bytes!("../../../verification/fixtures/build/upgradeable-v1.wasm");
const V2: &[u8] = include_bytes!("../../../verification/fixtures/build/upgradeable-v2.wasm");
const EMPTY: &[u8] = b"\0asm\x01\0\0\0";
const IMAGE: &str = "docker.io/stellar/stellar-cli@sha256:ccdebe3bd4af47e01f275c3da6caeb2752d02b06bc8bc1b3db534432498810c0";
const URI: &str = "https://build.example.org/source.tar";
const OUTPUT: &str = "target/wasm32v1-none/release/demo_account.wasm";

fn strict_module() -> Vec<u8> {
    let mut info = vec![];
    for (name, value) in [
        ("cliver", "26.1"),
        ("bldimg", IMAGE),
        ("bldopt", "--locked"),
        ("bldopt", "--package=demo-account"),
        ("source_sha256", &sha256_hex(b"abc")),
        ("source_uri", URI),
    ] {
        let entry = ScMetaEntry::ScMetaV0(ScMetaV0 {
            key: name.try_into().unwrap(),
            val: value.try_into().unwrap(),
        });
        info.extend(wire::encode(&entry).unwrap());
    }
    let mut wasm = EMPTY.to_vec();
    let size = info.len() + 15;
    assert!((128..16_384).contains(&size));
    wasm.extend([0, (size as u8) | 128, (size >> 7) as u8, 14]);
    wasm.extend(b"contractmetav0");
    wasm.extend(info);
    wasm
}
fn archive() -> VerificationSource {
    VerificationSource::archive("app.tar", b"abc".to_vec())
}
fn recipe() -> OutOfBandBuildRecipe {
    OutOfBandBuildRecipe {
        image: IMAGE.into(),
        options: Some(vec!["--package=demo-account".into()]),
        ..Default::default()
    }
}
fn request() -> Request {
    Request::out_of_band(VerificationTarget::wasm(V1), archive(), recipe())
}
fn strict(bytes: impl Into<Vec<u8>>) -> Request {
    Request::strict(VerificationTarget::wasm(bytes))
}
fn image() -> ContainerImageDetails {
    let parsed = parse_container_image_reference(IMAGE).unwrap();
    ContainerImageDetails {
        reference: IMAGE.into(),
        registry: parsed.registry,
        repository: parsed.repository,
        requested_digest: parsed.digest.clone(),
        manifest_digest: parsed.digest,
        architecture: Some("amd64".into()),
        os: Some("linux".into()),
        entrypoint: Some(vec!["stellar".into()]),
        working_directory: Some("/source".into()),
        environment: vec!["INTERNAL=do-not-log".into()],
        rustup_toolchain: Some("1.95.0".into()),
        ..Default::default()
    }
}
struct Adapters {
    calls: Mutex<Vec<&'static str>>,
    path: Mutex<PathBuf>,
    bytes: Vec<u8>,
    details: ContainerImageDetails,
    exit_code: i32,
    digest: Option<String>,
    error: Option<ColibriError>,
}
impl Default for Adapters {
    fn default() -> Self {
        Self {
            calls: Mutex::default(),
            path: Mutex::default(),
            bytes: V1.to_vec(),
            details: image(),
            exit_code: 0,
            digest: None,
            error: None,
        }
    }
}
impl Adapters {
    fn record(&self, what: &'static str) {
        self.calls.lock().unwrap().push(what);
    }
    fn calls(&self) -> Vec<&'static str> {
        self.calls.lock().unwrap().clone()
    }
    fn workspace(&self) -> PathBuf {
        self.path.lock().unwrap().clone()
    }
    fn options(self: &Arc<Self>) -> Options {
        Options {
            target_resolver: Some(self.clone()),
            source_provider: Some(self.clone()),
            image_resolver: Some(self.clone()),
            archive_extractor: Some(self.clone()),
            runner: Some(self.clone()),
            artifact_collector: Some(self.clone()),
            policy: VerificationPolicy {
                command: self.clone(),
                options: self.clone(),
                image: self.clone(),
                ..Default::default()
            },
            now: Some(Arc::new(|| "2030-01-02T00:00:00Z".into())),
            ..Default::default()
        }
    }
}
#[async_trait]
impl VerificationTargetResolver for Adapters {
    async fn resolve(&self, target: &VerificationTarget) -> Result<ResolvedVerificationTarget> {
        self.record("target");
        DefaultVerificationTargetResolver::default()
            .resolve(target)
            .await
    }
}
#[async_trait]
impl VerificationSourceProvider for Adapters {
    async fn resolve(
        &self,
        input: VerificationSourceProviderInput<'_>,
    ) -> Result<ResolvedVerificationSource> {
        self.record("source");
        match &input.source {
            VerificationSource::Url { url } if input.metadata_url && input.strict && url == URI => {
                ResolvedVerificationSource::archive("source.tar", b"abc".as_slice(), None)
            }
            VerificationSource::Path { path } => Ok(ResolvedVerificationSource::directory(path)),
            _ => {
                DefaultVerificationSourceProvider::default()
                    .resolve(input)
                    .await
            }
        }
    }
}
#[async_trait]
impl BuildCommandPolicy for Adapters {
    async fn evaluate(&self, args: &[String]) -> Result<PolicyDecision> {
        self.record("command");
        DefaultBuildCommandPolicy.evaluate(args).await
    }
}
#[async_trait]
impl BuildOptionPolicy for Adapters {
    async fn evaluate(&self, options: &[String], args: &[String]) -> Result<PolicyDecision> {
        self.record("options");
        DefaultBuildOptionPolicy.evaluate(options, args).await
    }
}
#[async_trait]
impl ContainerImagePolicy for Adapters {
    async fn evaluate_reference(&self, image: &ContainerImageReference) -> Result<PolicyDecision> {
        self.record("reference");
        OfficialStellarImagePolicy::default()
            .evaluate_reference(image)
            .await
    }
    async fn evaluate(&self, image: &ContainerImageDetails) -> Result<PolicyDecision> {
        self.record("approve");
        OfficialStellarImagePolicy::default().evaluate(image).await
    }
}
#[async_trait]
impl ContainerImageResolver for Adapters {
    async fn resolve(&self, _: &str) -> Result<ContainerImageDetails> {
        self.record("image");
        Ok(self.details.clone())
    }
}
#[async_trait]
impl VerificationArchiveExtractor for Adapters {
    async fn extract(
        &self,
        input: VerificationArchiveExtractorInput<'_>,
    ) -> Result<VerificationArchiveExtractorOutput> {
        self.record("extract");
        *self.path.lock().unwrap() = input.workspace_directory.to_owned();
        let source_directory = input.workspace_directory.join("source");
        fs::create_dir(&source_directory).unwrap();
        Ok(VerificationArchiveExtractorOutput {
            source_directory,
            format: input.source.evidence.format,
            files: 1,
            extracted_bytes: 3,
        })
    }
}
#[async_trait]
impl BuildArtifactCollector for Adapters {
    async fn snapshot(
        &self,
        root: &Path,
        limits: &BuildVerificationLimits,
    ) -> Result<BuildArtifactSnapshot> {
        self.record("snapshot");
        DefaultBuildArtifactCollector.snapshot(root, limits).await
    }
    async fn collect(
        &self,
        root: &Path,
        before: &BuildArtifactSnapshot,
        limits: &BuildVerificationLimits,
    ) -> Result<Vec<BuildArtifactCandidate>> {
        self.record("collect");
        DefaultBuildArtifactCollector
            .collect(root, before, limits)
            .await
    }
}
#[async_trait]
impl ContractBuildRunner for Adapters {
    async fn run(&self, plan: &ContractBuildPlan) -> Result<ContractBuildRunnerOutput> {
        self.record("run");
        if let Some(e) = &self.error {
            return Err(e.clone());
        }
        let path = plan.source_directory.join(OUTPUT);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, &self.bytes).unwrap();
        Ok(ContractBuildRunnerOutput {
            exit_code: self.exit_code,
            stdout: "done".into(),
            stderr: String::new(),
            duration_ms: 123,
            runtime_image_digest: self
                .digest
                .clone()
                .unwrap_or_else(|| plan.image.manifest_digest.clone()),
            runner: VersionInfo {
                name: "local".into(),
                version: "1".into(),
            },
            capabilities: Default::default(),
        })
    }
}

fn options() -> Options {
    Arc::new(Adapters::default()).options()
}
fn dependencies(options: Options) -> Dependencies {
    Arc::new(create_default_build_verification_dependencies(options).unwrap())
}
fn deps() -> Dependencies {
    dependencies(options())
}
fn pipe() -> BuildVerificationPipeline {
    ContractBuildVerifier::new(options())
        .unwrap()
        .verification_pipe
}
fn end() -> Report {
    Report::NotApplicable {
        reason: NotApplicableReason::StellarAssetContract,
        target_wasm_hash: None,
        evidence: Box::new(create_verification_evidence(Mode::StrictSep58, "fixed")),
    }
}
fn panic_clock() -> Dependencies {
    dependencies(Options {
        now: Some(Arc::new(|| panic!("clock unavailable"))),
        ..options()
    })
}
fn unexpected() -> ColibriError {
    ColibriError::from_error(std::io::Error::other("provider failure"))
}
fn data<T>(state: &VerificationState<T>) -> &T {
    match state {
        Active { value, .. } => value,
        Complete(_) => panic!("expected an active state"),
    }
}
fn data_mut<T>(state: &mut VerificationState<T>) -> &mut T {
    match state {
        Active { value, .. } => value,
        Complete(_) => panic!("expected an active state"),
    }
}
async fn target(req: Request) -> ResolveVerificationTargetOutput {
    resolve_verification_target(Input::new(deps(), Arc::new(req)))
        .await
        .unwrap()
}
async fn metadata(req: Request) -> ParseContractMetadataOutput {
    parse_contract_metadata(Input::new(deps(), target(req).await))
        .await
        .unwrap()
}
async fn validated(req: Request) -> ValidateBuildRecipeOutput {
    validate_build_recipe(Input::new(deps(), metadata(req).await))
        .await
        .unwrap()
}
async fn source() -> ResolveSourceArchiveOutput {
    resolve_source_archive(Input::new(deps(), validated(request()).await))
        .await
        .unwrap()
}
async fn approved() -> ResolveBuildImageOutput {
    resolve_build_image(Input::new(deps(), source().await))
        .await
        .unwrap()
}
async fn execution() -> ExecuteContractBuildOutput {
    execute_contract_build(Input::new(deps(), approved().await))
        .await
        .unwrap()
}
async fn selected() -> SelectBuildArtifactOutput {
    select_build_artifact(Input::new(deps(), execution().await))
        .await
        .unwrap()
}
struct Broken;
#[async_trait]
impl VerificationLogger for Broken {
    async fn log(&self, _: &VerificationLogEvent) -> Result<()> {
        Err(unexpected())
    }
}
fn strict_logger() -> Dependencies {
    dependencies(Options {
        logger: Some(Arc::new(Broken)),
        strict_logger: true,
        ..options()
    })
}
mod build;
mod compare;
mod hooks;
mod images;
mod metadata;
mod pipeline;
mod resolve;
mod sources;
#[path = "../../../stellar-colibri/tests/support/mod.rs"]
mod support;
mod verifier;
