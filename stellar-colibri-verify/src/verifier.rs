use super::*;
/// Reusable verifier with a customizable Convee pipeline.
///
/// Initialize the verifier once with the policies and adapters allowed by your
/// application. Validating the pipeline does not execute a build. Calling
/// [Self::verify] can retrieve source and images and run a builder. Check the
/// returned status before treating a completed request as a byte match.
///
/// ```rust
/// use stellar_colibri_verify::{
///     ContractBuildVerifier, ContractBuildVerifierOptions, Result, core::BuildVerificationLimits,
/// };
///
/// fn main() -> Result<()> {
///     let limits = BuildVerificationLimits { max_redirects: 1, ..Default::default() };
///     let verifier = ContractBuildVerifier::new(ContractBuildVerifierOptions {
///         limits, allow_build_network: false, ..Default::default()
///     })?;
///     verifier.verification_pipe.validate()?;
///     Ok(())
/// }
/// ```
#[derive(Clone)]
pub struct ContractBuildVerifier {
    /// Inspect, decorate or replace the verification steps before running.
    pub verification_pipe: BuildVerificationPipeline,
}
impl ContractBuildVerifier {
    /// Validate options, configure adapters and register plugins in order.
    /// All budgets must be positive, including `max_redirects`, `max_log_bytes`
    /// and `max_log_events`. A zero returns `BLDV_000`. Use
    /// [crate::normalize_build_verification_limits] to check a policy offline.
    pub fn new(mut options: ContractBuildVerifierOptions) -> Result<Self> {
        let plugins = std::mem::take(&mut options.plugins);
        let mut verification_pipe = create_default_build_verification_dependencies(options)
            .and_then(create_build_verification_pipeline)?;
        for plugin in plugins {
            verification_pipe.add_plugin(plugin)?;
        }
        Ok(Self { verification_pipe })
    }
    /// Run a typed build verification request.
    pub async fn verify(
        &self,
        input: ContractBuildVerificationInput,
    ) -> Result<ContractBuildVerificationResult> {
        self.verification_pipe.run(input).await
    }
    /// Validate a JSON request before running the same verification pipeline.
    pub async fn verify_json(&self, value: Value) -> Result<ContractBuildVerificationResult> {
        let request = ContractBuildVerificationInput::from_json(value)
            .map_err(|e| e.with_data(json!({"input":{"request":"invalid"},"logs":[]})))?;
        self.verify(request).await
    }
}
/// Create a verifier for a single request and return the resulting report.
pub async fn verify_contract_build(
    input: ContractBuildVerificationInput,
    options: ContractBuildVerifierOptions,
) -> Result<ContractBuildVerificationResult> {
    ContractBuildVerifier::new(options)?.verify(input).await
}
