use super::*;

/// Final semantic result of a completed verification attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VerificationStatus {
    /// Every rebuilt Wasm byte matched the target.
    Verified,
    /// The selected artifact differs from the target.
    Mismatch,
    /// The target does not support this verification mode.
    NotApplicable,
}
/// Reason a target cannot be reproduced by this verification path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NotApplicableReason {
    /// Built-in asset contracts have no Wasm artifact.
    StellarAssetContract,
    /// No applicable build recipe was found in strict mode.
    MissingSep58Metadata,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
/// Terminal conclusion with evidence. Operational failures are returned separately as
/// errors.
pub enum ContractBuildVerificationResult {
    /// The selected rebuilt module matches the target exactly.
    Verified {
        /// Complete verification evidence, including the recipe authority.
        evidence: Box<ContractBuildVerificationEvidence>,
    },
    /// At least one byte or the length differs.
    Mismatch {
        /// Complete verification evidence, including the recipe authority.
        evidence: Box<ContractBuildVerificationEvidence>,
    },
    /// Verification stopped before a build was applicable.
    NotApplicable {
        /// Why no exact byte comparison was possible.
        reason: NotApplicableReason,
        /// Observed target hash when an executable was available.
        target_wasm_hash: Option<String>,
        /// Evidence accumulated before the early conclusion.
        evidence: Box<ContractBuildVerificationEvidence>,
    },
}
impl ContractBuildVerificationResult {
    /// Inspect the outcome without consuming the evidence.
    pub fn status(&self) -> VerificationStatus {
        match self {
            Self::Verified { .. } => VerificationStatus::Verified,
            Self::Mismatch { .. } => VerificationStatus::Mismatch,
            Self::NotApplicable { .. } => VerificationStatus::NotApplicable,
        }
    }
    /// Borrow the complete evidence accompanying any outcome.
    pub fn evidence(&self) -> &ContractBuildVerificationEvidence {
        match self {
            Self::Verified { evidence }
            | Self::Mismatch { evidence }
            | Self::NotApplicable { evidence, .. } => evidence,
        }
    }
}
/// Once the verifier determines that verification does not apply, subsequent
/// stages forward the conclusion without touching a source, image or runner.
#[derive(Clone, Debug)]
pub enum VerificationState<T> {
    /// A value ready for the next stage.
    Active {
        /// Current process output.
        value: T,
        /// Findings collected through this stage.
        evidence: Box<ContractBuildVerificationEvidence>,
    },
    /// Terminal decision that later stages forward without additional work.
    Complete(ContractBuildVerificationResult),
}
impl<T> VerificationState<T> {
    /// Whether the pipeline already has a terminal decision.
    pub fn is_complete(&self) -> bool {
        matches!(self, Self::Complete(_))
    }
    /// Borrow evidence from an active or completed state.
    pub fn evidence(&self) -> &ContractBuildVerificationEvidence {
        match self {
            Self::Active { evidence, .. } => evidence,
            Self::Complete(result) => result.evidence(),
        }
    }
}
/// Test whether an intermediate value is already terminal.
pub fn is_complete_verification_state<T>(state: &VerificationState<T>) -> bool {
    state.is_complete()
}

/// Merge diagnostic evidence without discarding a provider's data or the
/// original error chain. Only redacted inputs are retained here.
pub fn attach_build_verification_error_context(
    error: ColibriError,
    input: Option<&ContractBuildVerificationInput>,
    evidence: Option<&ContractBuildVerificationEvidence>,
    logs: Option<&[VerificationLogEvent]>,
) -> ColibriError {
    let mut data = error
        .data()
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if let Some(request) = input {
        data.insert("input".into(), request.redacted());
    }
    if let Some(snapshot) = evidence {
        data.insert("evidence".into(), json!(snapshot));
    }
    if let Some(events) = logs {
        data.insert("logs".into(), json!(events));
    }
    error.with_data(Value::Object(data))
}
