use super::*;
/// Choose the uniquely matching artifact and record its selection.
pub async fn select_build_artifact(
    input: SelectBuildArtifactInput,
) -> Result<SelectBuildArtifactOutput> {
    let (mut run, value) = active!(input, SelectBuildArtifact);
    let artifact = run
        .boundary(async |r| {
            let item = select_build_artifact_candidate(&value.candidates, &value.recipe)?;
            let facts = item.evidence();
            let data = json!(facts);
            r.evidence.facts.artifact = Some(facts);
            r.event(
                Level::Info,
                "BLDV_BUILD_ARTIFACT_SELECTED",
                "Selected one rebuilt Wasm matching the recipe.",
                Some(data),
            )
            .await?;
            Ok(item.clone())
        })
        .await?;
    Ok(run.active(SelectedBuildArtifact {
        prior: Arc::new(value),
        artifact,
    }))
}
/// Compare the selected artifact with the target and finalize the verification report.
pub async fn compare_contract_wasm(
    input: CompareContractWasmInput,
) -> Result<CompareContractWasmOutput> {
    let (value, evidence) = match input.state {
        VerificationState::Complete(result) => return Ok(result),
        VerificationState::Active { value, evidence } => (value, evidence),
    };
    let mut run = Run {
        dependencies: input.dependencies,
        request: value.request.clone(),
        stage: Stage::CompareContractWasm,
        evidence,
    };
    let equal = run
        .boundary(async |r| {
            let target = &value.wasm;
            let artifact = &value.artifact.bytes;
            let equal = compare_wasm_bytes(target, artifact);
            r.evidence.facts.comparison = Some(WasmComparison {
                equal,
                target_length: target.len(),
                rebuilt_length: artifact.len(),
            });
            r.evidence.observed_at = r.timestamp();
            let (level, code, message) = if equal {
                (
                    Level::Info,
                    "BLDV_WASM_VERIFIED",
                    "Rebuilt and target Wasm bytes are exactly equal.",
                )
            } else {
                (
                    Level::Warning,
                    "BLDV_WASM_MISMATCH",
                    "Rebuilt and target Wasm bytes differ.",
                )
            };
            let lengths = json!({"targetLength":target.len(),"rebuiltLength":artifact.len()});
            r.event(level, code, message, Some(lengths)).await?;
            Ok(equal)
        })
        .await?;
    Ok(if equal {
        ContractBuildVerificationResult::Verified {
            evidence: run.evidence,
        }
    } else {
        ContractBuildVerificationResult::Mismatch {
            evidence: run.evidence,
        }
    })
}
