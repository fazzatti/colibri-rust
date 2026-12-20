use super::*;
use ContractBuildVerificationResult as Report;
fn single(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// Render the verification outcome for human-readable output.
pub fn format_build_verification_result_summary(result: &Report) -> String {
    let evidence = result.evidence();
    let target = evidence
        .target
        .as_ref()
        .and_then(|t| t.wasm_hash.as_deref());
    let rebuilt = evidence.artifact.as_ref().map(|a| a.sha256.as_str());
    match result {
        Report::Verified { .. } => rebuilt
            .or(target)
            .map(|value| format!("VERIFIED {value}"))
            .unwrap_or_else(|| "VERIFIED".into()),
        Report::Mismatch { .. } => format!(
            "MISMATCH target={} rebuilt={}",
            target.unwrap_or("unknown"),
            rebuilt.unwrap_or("unknown")
        ),
        Report::NotApplicable {
            reason,
            target_wasm_hash,
            ..
        } => {
            let why = match reason {
                NotApplicableReason::MissingSep58Metadata => "SEP-58 metadata was not found",
                NotApplicableReason::StellarAssetContract => "target is a Stellar Asset Contract",
            };
            let suffix = target_wasm_hash
                .as_deref()
                .or(target)
                .map(|id| format!(" target={id}"))
                .unwrap_or_default();
            format!("NOT_APPLICABLE {why}{suffix}")
        }
    }
}
/// Render the domain code and failure description for the terminal.
pub fn format_build_verification_error_summary(error: &ColibriError) -> String {
    let details = single(error.details.as_deref().unwrap_or_default());
    let head = format!("ERROR {} {}", error.code, single(&error.message));
    if details.is_empty() {
        head
    } else {
        format!("{head}: {details}")
    }
}
/// Format a progress event for line-oriented output.
pub fn format_build_verification_progress(event: &VerificationLogEvent) -> String {
    let label = json!(event.level).as_str().unwrap().to_ascii_uppercase();
    let stage = json!(event.stage);
    format!(
        "{label} {} {} {}",
        stage.as_str().unwrap(),
        event.code,
        single(&event.message)
    )
}
/// Produce a short status line for an interactive spinner.
pub fn format_build_verification_spinner_status(event: &VerificationLogEvent) -> String {
    use BuildVerificationStage::*;
    let action = match event.stage {
        ResolveVerificationTarget => "Resolving verification target…",
        ParseContractMetadata => "Parsing contract metadata…",
        ValidateBuildRecipe => "Validating build recipe…",
        ResolveSourceArchive => "Resolving source archive…",
        ResolveBuildImage => "Resolving build image…",
        ExecuteContractBuild => "Rebuilding contract…",
        SelectBuildArtifact => "Selecting build artifact…",
        CompareContractWasm => "Comparing contract Wasm…",
    };
    format!("Verifying contract build · {action}")
}
/// Build machine-readable failure output while retaining available verification evidence.
pub fn build_verification_failure_report(
    error: &ColibriError,
    fallback: Option<&ContractBuildVerificationEvidence>,
) -> BuildVerificationFailureReport {
    BuildVerificationFailureReport::with_fallback(error, fallback)
}
