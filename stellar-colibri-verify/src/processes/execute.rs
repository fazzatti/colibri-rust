use super::*;
use std::path::Path;
async fn plan(run: &Run, value: &ResolvedBuildImage, root: &Path) -> Result<ContractBuildPlan> {
    let dependencies = &run.dependencies;
    let limits = dependencies.runtime.limits;
    let extracted = dependencies
        .archive_extractor
        .extract(VerificationArchiveExtractorInput {
            source: &value.source,
            workspace_directory: root,
            limits: &limits,
        })
        .await?;
    Ok(ContractBuildPlan {
        source_directory: extracted.source_directory,
        image: (*value.image).clone(),
        arguments: create_contract_build_arguments(&value.recipe),
        rustup_toolchain: value.rustup_toolchain.clone(),
        allow_network: dependencies.allow_build_network,
        limits,
    })
}
fn verify_execution(output: &ContractBuildRunnerOutput, plan: &ContractBuildPlan) -> Result<()> {
    if output.exit_code != 0 {
        return Err(BLDV_025.data(
            json!({"exitCode":output.exit_code,"stdout":output.stdout,"stderr":output.stderr}),
        ));
    }
    if output.runtime_image_digest != plan.image.manifest_digest {
        return Err(BLDV_072.data(json!({"approvedDigest":plan.image.manifest_digest,"actual":output.runtime_image_digest})));
    }
    Ok(())
}
async fn build(run: &mut Run, value: &ResolvedBuildImage, root: &Path) -> Result<ExecutedBuild> {
    let plan = plan(run, value, root).await?;
    let collector = &run.dependencies.artifact_collector;
    let before = collector
        .snapshot(&plan.source_directory, &plan.limits)
        .await?;
    let execution = run.dependencies.runner.run(&plan).await?;
    verify_execution(&execution, &plan)?;
    let candidates = collector
        .collect(&plan.source_directory, &before, &plan.limits)
        .await?;
    run.evidence.facts.execution = Some(VerificationExecutionEvidence {
        image: plan.image.reference,
        arguments: plan.arguments.clone(),
        rustup_toolchain: plan.rustup_toolchain,
        network_enabled: plan.allow_network,
        limits: plan.limits,
        runner: execution.runner.clone(),
        capabilities: execution.capabilities.clone(),
        runtime_image_digest: execution.runtime_image_digest.clone(),
        exit_code: execution.exit_code,
        duration_ms: execution.duration_ms,
        stdout: execution.stdout.clone(),
        stderr: execution.stderr.clone(),
        candidates: candidates
            .iter()
            .map(BuildArtifactCandidate::evidence)
            .collect(),
    });
    run.event(Level::Info,"BLDV_CONTRACT_BUILD_EXECUTED","Executed the isolated build and captured bounded Wasm candidates.",
        Some(json!({"candidateCount":candidates.len(),"networkEnabled":plan.allow_network,"durationMs":execution.duration_ms}))).await?;
    Ok(ExecutedBuild {
        prior: Arc::new(value.clone()),
        build_arguments: plan.arguments,
        execution: Arc::new(execution),
        candidates: candidates.into(),
    })
}
/// Extract source, run the build, collect changed artifacts and reclaim the workspace.
pub async fn execute_contract_build(
    input: ExecuteContractBuildInput,
) -> Result<ExecuteContractBuildOutput> {
    let (mut run, value) = active!(input, ExecuteContractBuild);
    let directory = run
        .boundary(async |r| {
            r.dependencies
                .workspace
                .make_temp_dir()
                .await
                .map_err(|e| BLDV_064.caused_by(e))
        })
        .await?;
    let output = run
        .boundary(async |r| build(r, &value, directory.path()).await)
        .await;
    let cleanup = run
        .boundary(async |r| {
            r.dependencies
                .workspace
                .remove(directory)
                .await
                .map_err(|e| BLDV_086.caused_by(e))
        })
        .await;
    match (output, cleanup) {
        (Ok(execution), Ok(())) => Ok(run.active(execution)),
        (Err(primary), Err(cleanup)) => {
            let mut data = primary.data().cloned().unwrap_or_default();
            data["cleanupFailure"] = serialize_build_verification_error(&cleanup);
            Err(primary.with_data(data))
        }
        (Err(e), _) | (_, Err(e)) => Err(e),
    }
}
