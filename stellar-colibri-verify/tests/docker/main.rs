use std::{
    fs,
    path::{Path, PathBuf},
};
use stellar_colibri_verify::*;
use tokio::sync::OnceCell;
type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;
type Setup<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const V1: &[u8] = include_bytes!("../../../verification/fixtures/build/upgradeable-v1.wasm");
const ARCHIVE: &str = "upgradeable-source.tar.gz";
const PROBE: &str = "upgradeable-network-required-source.tar";
const IMAGE: &str = "docker.io/stellar/stellar-cli@sha256:ccdebe3bd4af47e01f275c3da6caeb2752d02b06bc8bc1b3db534432498810c0";
const LIMITS: BuildVerificationLimits = DEFAULT_BUILD_VERIFICATION_LIMITS;
const V1_HASH: &str = "5fdf963895895d6f9420b737172087489681eb45725a6bea32b5802a0f17907e";
fn path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../.local/build")
        .join(name)
}
fn source(name: &str) -> Setup<ResolvedVerificationSource> {
    let bytes = fs::read(path(name)).map_err(|e| format!("Run make prepare-builds first. {e}"))?;
    let values: serde_json::Value = serde_json::from_str(include_str!(
        "../../../verification/fixtures/build/manifest.json"
    ))?;
    let field = if name == PROBE {
        "networkProbeSourceSha256"
    } else {
        "sourceSha256"
    };
    assert_eq!(sha256_hex(&bytes), values[field].as_str().unwrap());
    Ok(ResolvedVerificationSource::archive(name, bytes, None)?)
}
fn prefix() -> String {
    format!("colibri-verify-suite-{}", std::process::id())
}
fn config() -> DockerBuildRunnerConfig {
    DockerBuildRunnerConfig {
        pull: if std::env::var_os("COLIBRI_VERIFIER_CACHED").is_some() {
            PullPolicy::Cached
        } else {
            PullPolicy::Always
        },
        container_name_prefix: Some(prefix()),
        ..Default::default()
    }
}
async fn ensure_removed() -> Result<()> {
    let cli = DockerCommand::new(config().connection.discover()?);
    let rows = cli
        .execute(&[
            "ps",
            "--all",
            "--filter",
            "label=dev.colibri.build-verification.runner=1",
            "--filter",
            &format!("name={}", prefix()),
            "--format",
            "{{.ID}}",
        ])
        .await?;
    assert!(
        rows.is_empty(),
        "Unexpected remaining suite containers {rows}"
    );
    Ok(())
}
async fn image() -> Result<ContainerImageDetails> {
    static INFO: OnceCell<ContainerImageDetails> = OnceCell::const_new();
    INFO.get_or_try_init(|| async { OciContainerImageResolver::default().resolve(IMAGE).await })
        .await
        .cloned()
}
async fn exact_plan(name: &str, workspace: &Path) -> Setup<ContractBuildPlan> {
    let source = source(name)?;
    let out = DefaultVerificationArchiveExtractor
        .extract(VerificationArchiveExtractorInput {
            source: &source,
            workspace_directory: workspace,
            limits: &LIMITS,
        })
        .await?;
    let recipe = parse_sep58_recipe(&extract_contract_metadata(V1)?)?.unwrap();
    let image = image().await?;
    assert_eq!(recipe.image, image.reference);
    assert_eq!(image.rustup_toolchain.as_deref(), Some("1.95.0"));
    Ok(ContractBuildPlan {
        source_directory: out.source_directory,
        image,
        arguments: create_contract_build_arguments(&recipe),
        rustup_toolchain: "1.95.0".into(),
        allow_network: false,
        limits: LIMITS,
    })
}
#[ignore = "requires the pinned build fixtures and Docker"]
#[tokio::test]
async fn extracts_the_pinned_vendor_tree() -> TestResult {
    let root = tempfile::tempdir()?;
    let source = source(ARCHIVE)?;
    let dir = DefaultVerificationArchiveExtractor
        .extract(VerificationArchiveExtractorInput {
            source: &source,
            workspace_directory: root.path(),
            limits: &LIMITS,
        })
        .await?;
    assert!(dir.source_directory.join("vendor").is_dir());
    assert!(dir.source_directory.join("Cargo.lock").is_file());
    assert!(dir.files > 10000);
    let before = DefaultBuildArtifactCollector
        .snapshot(&dir.source_directory, &LIMITS)
        .await?;
    assert!(before.is_empty());
    Ok(())
}
#[ignore = "requires the pinned build fixtures and Docker"]
#[tokio::test]
async fn no_network_by_default_and_bounded_failure_logs() -> TestResult {
    let root = tempfile::tempdir()?;
    let mut plan = exact_plan(PROBE, root.path()).await?;
    plan.limits.max_log_bytes = 8192;
    let error = DockerBuildRunner::new(config())?
        .run(&plan)
        .await
        .unwrap_err();
    ensure_removed().await?;
    assert!(error.is(codes::BLDV_025), "{error:?}");
    let data = error.data().unwrap();
    assert!(data["exitCode"].as_i64().unwrap() > 0);
    let stderr = data["stderr"].as_str().unwrap();
    assert!(
        stderr.contains("failed to download")
            || stderr.contains("Could not resolve")
            || stderr.contains("network is unreachable")
            || stderr.contains("failed to get"),
        "{stderr}"
    );
    assert!(stderr.len() < 8250);
    Ok(())
}
#[ignore = "requires the pinned build fixtures and Docker"]
#[tokio::test]
async fn failed_build_is_not_a_mismatch() -> TestResult {
    let root = tempfile::tempdir()?;
    let mut plan = exact_plan(ARCHIVE, root.path()).await?;
    plan.arguments = vec![
        "contract".into(),
        "build".into(),
        "--package=not-present".into(),
    ];
    let error = DockerBuildRunner::new(config())?
        .run(&plan)
        .await
        .unwrap_err();
    ensure_removed().await?;
    assert!(error.is(codes::BLDV_025), "{error:?}");
    assert!(!error.data().unwrap()["stderr"].as_str().unwrap().is_empty());
    Ok(())
}
#[ignore = "requires the pinned build fixtures and Docker"]
#[tokio::test]
async fn one_millisecond_timeout_terminates_and_cleans_container() -> TestResult {
    let root = tempfile::tempdir()?;
    let mut plan = exact_plan(ARCHIVE, root.path()).await?;
    plan.limits.timeout_ms = 1;
    let error = DockerBuildRunner::new(config())?
        .run(&plan)
        .await
        .unwrap_err();
    ensure_removed().await?;
    assert!(error.is(codes::BLDV_024), "{error:?}");
    assert_eq!(error.data().unwrap()["timeoutMs"], 1);
    Ok(())
}
#[ignore = "requires the pinned build fixtures and Docker"]
#[tokio::test]
async fn exact_vendored_build_works_with_network_disabled() -> TestResult {
    let root = tempfile::tempdir()?;
    let plan = exact_plan(ARCHIVE, root.path()).await?;
    let files = DefaultBuildArtifactCollector;
    let before = files.snapshot(&plan.source_directory, &plan.limits).await?;
    let output = DockerBuildRunner::new(config())?.run(&plan).await?;
    ensure_removed().await?;
    assert_eq!(output.exit_code, 0);
    assert!(!output.stderr.is_empty());
    let candidates = files
        .collect(&plan.source_directory, &before, &plan.limits)
        .await?;
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].sha256, V1_HASH);
    assert_eq!(&*candidates[0].bytes, V1);
    Ok(())
}
const V2: &[u8] = include_bytes!("../../../verification/fixtures/build/upgradeable-v2.wasm");
const V2_HASH: &str = "bb32277027fa9a4370b907cd33fbd6aea48ed8864e6e87ca3643c8f5e4c1c136";
fn network_options() -> ContractBuildVerifierOptions {
    ContractBuildVerifierOptions {
        allow_build_network: true,
        docker: config(),
        ..Default::default()
    }
}
#[ignore = "requires the pinned build fixtures and Docker"]
#[tokio::test]
async fn pipeline_verifies_strict_target_and_exact_argv() -> TestResult {
    let target = VerificationTarget::Wasm {
        wasm: V1.into(),
        label: Some("upgradeable fixture v1".into()),
    };
    let input = ContractBuildVerificationInput::strict(target).with_source(
        VerificationSource::archive(ARCHIVE, fs::read(path(ARCHIVE))?),
    );
    let outcome = verify_contract_build(input, network_options()).await;
    ensure_removed().await?;
    let result = outcome?;
    assert_eq!(result.status(), VerificationStatus::Verified);
    let evidence = result.evidence();
    let execution = evidence.execution.as_ref().unwrap();
    let recipe = parse_sep58_recipe(&extract_contract_metadata(V1)?)?.unwrap();
    assert_eq!(
        execution.arguments,
        create_contract_build_arguments(&recipe)
    );
    assert!(execution.network_enabled);
    assert_eq!(execution.candidates.len(), 1);
    assert_eq!(
        execution.candidates[0].path,
        "target/wasm32v1-none/release/build_verification_upgradeable_contract.wasm"
    );
    assert!(!execution.stderr.is_empty());
    assert_eq!(evidence.artifact.as_ref().unwrap().sha256, V1_HASH);
    assert_eq!(
        evidence.target.as_ref().unwrap().wasm_hash.as_deref(),
        Some(V1_HASH)
    );
    assert!(evidence.comparison.as_ref().unwrap().equal);
    assert_eq!(evidence.logs.last().unwrap().code, "BLDV_WASM_VERIFIED");
    Ok(())
}
#[ignore = "requires the pinned build fixtures and Docker"]
#[tokio::test]
async fn pipeline_rebuilds_v2_and_reports_mismatch_against_v1() -> TestResult {
    let recipe = parse_sep58_recipe(&extract_contract_metadata(V2)?)?.unwrap();
    let alternative = OutOfBandBuildRecipe {
        image: recipe.image,
        arguments: Some(recipe.arguments),
        options: Some(recipe.options),
        metadata: Some(recipe.metadata),
        source_sha256: recipe.source_sha256,
    };
    let input = ContractBuildVerificationInput::out_of_band(
        VerificationTarget::wasm(V1),
        VerificationSource::path(path(ARCHIVE)),
        alternative,
    );
    let outcome = ContractBuildVerifier::new(network_options())?
        .verify(input)
        .await;
    ensure_removed().await?;
    let result = outcome?;
    assert_eq!(result.status(), VerificationStatus::Mismatch);
    let evidence = result.evidence();
    assert!(!evidence.comparison.as_ref().unwrap().equal);
    assert_eq!(evidence.artifact.as_ref().unwrap().sha256, V2_HASH);
    assert_eq!(
        evidence.target.as_ref().unwrap().wasm_hash.as_deref(),
        Some(V1_HASH)
    );
    assert_eq!(evidence.logs.last().unwrap().code, "BLDV_WASM_MISMATCH");
    Ok(())
}
#[ignore = "requires the pinned build fixtures and Docker"]
#[tokio::test]
async fn public_github_source_rebuilds_exact_hello_world() -> TestResult {
    let commit = "13b9f51d184aabde23dec820e44eed056cf9690f";
    let source_hash = "99914f1ae0c24483e5269026954be74532976cf3182ff4a30c196f826f53aa5d";
    let target =
        include_bytes!("../../../verification/fixtures/build/public-source-hello-world.wasm");
    let source = VerificationSource::GithubArchive {
        owner: "stellar".into(),
        repository: "soroban-examples".into(),
        revision: commit.into(),
        format: Some(GitHubArchiveFormat::TarGzip),
    };
    let recipe = OutOfBandBuildRecipe {
        image: IMAGE.into(),
        options: Some(vec![
            "--locked".into(),
            "--manifest-path=hello_world/Cargo.toml".into(),
            "--package=soroban-hello-world-contract".into(),
            "--optimize".into(),
        ]),
        source_sha256: Some(source_hash.into()),
        ..Default::default()
    };
    let input = ContractBuildVerificationInput::out_of_band(
        VerificationTarget::wasm(target),
        source,
        recipe,
    );
    let options = ContractBuildVerifierOptions {
        github_token: std::env::var("COLIBRI_TEST_GITHUB_TOKEN")
            .ok()
            .map(Into::into),
        ..network_options()
    };
    let outcome = verify_contract_build(input, options).await;
    ensure_removed().await?;
    let result = outcome?;
    assert_eq!(result.status(), VerificationStatus::Verified);
    let evidence = result.evidence();
    let source = evidence.source.as_ref().unwrap();
    assert_eq!(source.kind, SourceKind::GithubArchive);
    assert_eq!(source.requested_revision.as_deref(), Some(commit));
    assert_eq!(source.resolved_revision.as_deref(), Some(commit));
    assert_eq!(source.sha256.as_deref(), Some(source_hash));
    assert_eq!(
        evidence.artifact.as_ref().unwrap().sha256,
        "ba789fe6627de52ebfbd5353f5eb6b7efef23d7e8633ab59051c1a22b2f00a88"
    );
    assert!(evidence.execution.as_ref().unwrap().network_enabled);
    Ok(())
}
