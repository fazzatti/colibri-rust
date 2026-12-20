use super::*;
/// Reusable verifier with a customizable Convee pipeline.
#[derive(Clone)]
pub struct ContractBuildVerifier {
    /// Inspect, decorate or replace the verification steps before running.
    pub verification_pipe: BuildVerificationPipeline,
}
impl ContractBuildVerifier {
    /// Validate options, configure adapters and register plugins in order.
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
