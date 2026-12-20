use colibri_examples::ExampleResult;
use colibri_examples_build_verification::{Elapsed, Progress, docker, output};
use std::{process::ExitCode, sync::Arc};
use stellar_colibri_verify::{
    BuildVerificationLimits, ContractBuildVerificationInput, ContractBuildVerificationResult,
    ContractBuildVerifier, ContractBuildVerifierOptions, GitHubArchiveFormat, OutOfBandBuildRecipe,
    VerificationLogFormat, VerificationSource, VerificationTarget, write_verification_evidence,
    write_verification_logs,
};

#[tokio::main]
async fn main() -> ExampleResult<ExitCode> {
    // Pin the target bytes and the exact upstream commit. This contract needs an external recipe.
    let target = VerificationTarget::Wasm {
        wasm: include_bytes!("contract/hello-world.wasm").to_vec(),
        label: Some("Soroban examples Hello World fixture".into()),
    };
    let revision = "13b9f51d184aabde23dec820e44eed056cf9690f";
    println!("Resolving stellar/soroban-examples at {revision}…");
    let source = VerificationSource::GithubArchive {
        owner: "stellar".into(),
        repository: "soroban-examples".into(),
        revision: revision.into(),
        format: Some(GitHubArchiveFormat::TarGzip),
    };

    // The source digest and OCI image digest live alongside the exact Stellar CLI arguments.
    let recipe: OutOfBandBuildRecipe = serde_json::from_str(include_str!("recipe.json"))?;
    let input = ContractBuildVerificationInput::out_of_band(target, source, recipe);

    // Only enable network access for a reviewed source. This pinned build downloads crates.
    let verifier = ContractBuildVerifier::new(ContractBuildVerifierOptions {
        allow_build_network: true,
        limits: BuildVerificationLimits {
            timeout_ms: 600_000,
            ..Default::default()
        },
        docker: docker(),
        logger: Some(Arc::new(Progress)),
        ..Default::default()
    })?;
    println!("Rebuilding the Hello World contract in Docker…");
    let _elapsed = Elapsed::start();
    let result = verifier.verify(input).await?;

    // Retain evidence for a mismatch as well as a successful comparison.
    let dir = output()?;
    write_verification_evidence(&dir.join("github-evidence.json"), &result).await?;
    write_verification_logs(
        &dir.join("github-logs.jsonl"),
        &result.evidence().logs,
        VerificationLogFormat::Jsonl,
    )
    .await?;
    println!("Evidence and logs saved in {}", dir.display());

    // Verification means an exact byte comparison succeeded.
    match result {
        ContractBuildVerificationResult::Verified { evidence } => {
            let artifact = evidence.artifact.as_ref().ok_or("No verified artifact")?;
            println!("Rebuilt identical Wasm with SHA-256 {}", artifact.sha256);
            Ok(ExitCode::SUCCESS)
        }
        ContractBuildVerificationResult::Mismatch { .. } => {
            eprintln!("The rebuilt Wasm differs from the target.");
            Ok(ExitCode::from(2))
        }
        ContractBuildVerificationResult::NotApplicable { reason, .. } => {
            println!("Verification does not apply here ({reason:?}).");
            Ok(ExitCode::SUCCESS)
        }
    }
}
