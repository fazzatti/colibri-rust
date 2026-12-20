use super::*;
use async_trait::async_trait;
use std::sync::Arc;
mod command;
mod image;
mod source;
pub use command::*;
pub use image::*;
pub use source::*;

/// One named condition supporting a policy decision.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyCheck {
    /// Stable key describing the condition.
    pub name: String,
    /// Whether this condition held.
    pub passed: bool,
    /// Optional observed value suitable for evidence.
    pub observed: Option<Value>,
}
impl PolicyCheck {
    /// Record a named check without the underlying value.
    pub fn new(name: impl Into<String>, passed: bool) -> Self {
        Self {
            name: name.into(),
            passed,
            observed: None,
        }
    }
    /// Include the observed value in the report. Exclude sensitive values.
    #[must_use]
    pub fn observed(mut self, value: Value) -> Self {
        self.observed = Some(value);
        self
    }
}
/// Evidence for an acceptance or rejection by a versioned policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyDecision {
    /// Whether verification may continue past this check.
    pub accepted: bool,
    /// Stable policy identifier.
    pub policy: String,
    /// Revision of the decision rules.
    pub version: String,
    /// Individual evaluated conditions.
    pub checks: Vec<PolicyCheck>,
    /// Explanations for rejection.
    pub reasons: Vec<String>,
    /// Nonfatal observations, including missing provenance.
    pub warnings: Vec<String>,
}
impl PolicyDecision {
    /// Accept only when all checks pass and record the supplied reason otherwise.
    pub fn new(policy: impl Into<String>, checks: Vec<PolicyCheck>, rejection: &str) -> Self {
        let accepted = checks.iter().all(|c| c.passed);
        Self {
            accepted,
            checks,
            policy: policy.into(),
            version: "1".into(),
            reasons: if accepted {
                vec![]
            } else {
                vec![rejection.into()]
            },
            warnings: vec![],
        }
    }
    /// Convert a rejection into the stage-specific error with diagnostic context.
    pub fn require(&self, code: ErrorCode, fallback: &str, data: Value) -> Result<()> {
        if self.accepted {
            return Ok(());
        }
        let mut details = self.reasons.join(" ");
        if details.is_empty() {
            details = fallback.into();
        }
        Err(code.data(data).with_details(details))
    }
}

/// Policies can consult external trust services asynchronously. Defaults only
/// examine supplied values. Each policy is independently replaceable.
#[derive(Clone)]
pub struct VerificationPolicy {
    /// Command argument acceptance rule.
    pub command: Arc<dyn BuildCommandPolicy>,
    /// Build flags and their relationship to the accepted command.
    pub options: Arc<dyn BuildOptionPolicy>,
    /// OCI reference and resolved image approval rules.
    pub image: Arc<dyn ContainerImagePolicy>,
    /// Per-request source retrieval rule.
    pub source: Arc<dyn SourceRetrievalPolicy>,
}
impl Default for VerificationPolicy {
    fn default() -> Self {
        Self {
            command: Arc::new(DefaultBuildCommandPolicy),
            options: Arc::new(DefaultBuildOptionPolicy),
            image: Arc::new(OfficialStellarImagePolicy::default()),
            source: Arc::new(DefaultSourceRetrievalPolicy::default()),
        }
    }
}
/// Create the standard set of command, option, image and source policies.
pub fn create_default_verification_policy() -> VerificationPolicy {
    VerificationPolicy::default()
}
