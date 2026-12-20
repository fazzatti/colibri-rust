use super::*;
pub(super) struct Run {
    pub dependencies: Arc<BuildVerificationPipelineDependencies>,
    pub request: Arc<ContractBuildVerificationInput>,
    pub evidence: Box<ContractBuildVerificationEvidence>,
    pub stage: Stage,
}
fn unexpected(stage: Stage) -> ErrorCode {
    match stage {
        Stage::ResolveVerificationTarget => BLDV_077,
        Stage::ParseContractMetadata => BLDV_078,
        Stage::ValidateBuildRecipe => BLDV_079,
        Stage::ResolveSourceArchive => BLDV_080,
        Stage::ResolveBuildImage => BLDV_081,
        Stage::ExecuteContractBuild => BLDV_082,
        Stage::SelectBuildArtifact => BLDV_083,
        Stage::CompareContractWasm => BLDV_084,
    }
}

impl Run {
    pub async fn boundary<T>(
        &mut self,
        action: impl AsyncFnOnce(&mut Self) -> Result<T>,
    ) -> Result<T> {
        let code = unexpected(self.stage);
        let result = AssertUnwindSafe(action(self)).catch_unwind().await;
        let failure = match result {
            Ok(Ok(out)) => return Ok(out),
            Ok(Err(e)) if e.code.starts_with("BLDV_") => e,
            Ok(Err(e)) => code.caused_by(e),
            Err(_) => code.error("A verification adapter panicked"),
        };
        Err(attach_build_verification_error_context(
            failure,
            Some(&self.request),
            Some(&self.evidence),
            Some(&self.evidence.logs),
        ))
    }
    pub fn timestamp(&self) -> String {
        (self.dependencies.runtime.now)()
    }
    pub async fn event(
        &mut self,
        level: Level,
        code: &str,
        message: &str,
        data: Option<Value>,
    ) -> Result<()> {
        let runtime = &self.dependencies.runtime;
        let event = VerificationLogEvent {
            timestamp: self.timestamp(),
            stage: self.stage,
            level,
            code: code.into(),
            message: message.into(),
            data,
        };
        runtime
            .logging
            .record(&mut self.evidence.logs, event, &runtime.limits)
            .await
    }
    pub fn active<T>(self, value: T) -> VerificationState<T> {
        VerificationState::Active {
            value,
            evidence: self.evidence,
        }
    }
    pub fn finish<T>(self, reason: NotApplicableReason) -> VerificationState<T> {
        let target_wasm_hash = self
            .evidence
            .target
            .as_ref()
            .and_then(|t| t.wasm_hash.clone());
        VerificationState::Complete(ContractBuildVerificationResult::NotApplicable {
            reason,
            target_wasm_hash,
            evidence: self.evidence,
        })
    }
}

macro_rules! active {
    ($input:ident,$stage:ident) => {
        match $input.state {
            VerificationState::Complete(output) => return Ok(VerificationState::Complete(output)),
            VerificationState::Active { value, evidence } => (
                Run {
                    request: value.request.clone(),
                    dependencies: $input.dependencies,
                    evidence,
                    stage: Stage::$stage,
                },
                value,
            ),
        }
    };
}
pub(super) use active;
