use crate::{
    ColibriError, Result, Spec,
    error::codes::*,
    processes::{FailedSimulation, Issuer},
    xdr::ContractId,
};
use serde_json::json;
use std::collections::BTreeMap;

/// Stable ID of the simulation-error mapping plugin.
pub const CONTRACT_ERROR_MATCHER_PLUGIN_ID: &str = "contract-error-matcher";
/// Simulation stage where the matcher interprets typed errors.
pub const CONTRACT_ERROR_MATCHER_PLUGIN_TARGET: &str = "simulate-transaction";

/// Application diagnostic for a numeric contract error.
#[derive(Clone, Debug, PartialEq, Eq, Default, serde::Serialize)]
pub struct KnownContractError {
    /// Optional symbolic case name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional error enum or application category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Description surfaced to callers on a match.
    pub message: String,
    /// Additional explanation or remediation guidance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}
impl KnownContractError {
    /// Create a message-only definition for an application error code.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Default::default()
        }
    }
}
/// Ordered contract error definitions keyed by numeric code.
pub type ContractErrorMap = BTreeMap<u32, KnownContractError>;
/// Derive an error map from a contract spec, rejecting ambiguous duplicate numbers.
pub fn extract_contract_error_map(spec: &Spec) -> Result<ContractErrorMap> {
    spec.errors()
        .into_iter()
        .map(|(code, definitions)| {
            let [case] = definitions.as_slice() else {
                return Err(PLG_SIM_CEM_002.data(json!({"code":code})));
            };
            let details = case.doc.trim();
            Ok((
                code,
                KnownContractError {
                    name: Some(case.name.clone()),
                    category: Some(case.enum_name.clone()),
                    message: case.name.clone(),
                    details: (!details.is_empty()).then(|| details.to_string()),
                },
            ))
        })
        .collect()
}
/// Load the embedded spec and derive its contract error map.
pub fn extract_contract_error_map_from_wasm(bytes: &[u8]) -> Result<ContractErrorMap> {
    Spec::from_wasm(bytes).and_then(|spec| extract_contract_error_map(&spec))
}
/// Scope in which a numeric error definition may be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchStrategy {
    /// Match the first frame with the surfaced numeric code.
    Any,
    /// Require an exact emitting contract address.
    Contract(ContractId),
    /// Require the root or a nested emitter.
    IssuedFrom(Issuer),
}
impl MatchStrategy {
    /// Portable strategy name for diagnostic evidence.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::Contract(_) => "contract-id",
            Self::IssuedFrom(_) => "issued-from",
        }
    }
    fn matches(&self, id: &ContractId, issuer: Issuer) -> bool {
        match self {
            Self::Any => true,
            Self::Contract(target) => target == id,
            Self::IssuedFrom(target) => *target == issuer,
        }
    }
}
/// A map of known definitions restricted to an emitter scope.
#[derive(Debug, Clone)]
pub struct ErrorMatcher {
    /// Which contract frames may match.
    pub strategy: MatchStrategy,
    /// Available definitions by code.
    pub errors: ContractErrorMap,
}
/// Ordered rules for mapping failures from the simulation stage.
#[derive(Debug, Clone)]
pub struct ContractErrorMatcher {
    /// Rules in precedence order. Specific rules should precede fallbacks.
    pub matchers: Vec<ErrorMatcher>,
}
/// Evidence explaining the selected mapping for a surfaced error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownContractErrorMatch {
    /// Surfaced contract error number.
    pub code: u32,
    /// Matched application definition.
    pub definition: KnownContractError,
    /// Emitting contract from the diagnostic frame.
    pub contract_id: ContractId,
    /// Whether the emitter matches the root contract.
    pub issued_from: Issuer,
    /// Original zero-based diagnostic position.
    pub event_index: usize,
    /// Scope of the winning rule.
    pub strategy: MatchStrategy,
    /// Zero-based rule position.
    pub matcher_index: usize,
}
impl ContractErrorMatcher {
    /// Use a single map without restricting the emitter.
    pub fn new(errors: ContractErrorMap) -> Self {
        Self {
            matchers: vec![ErrorMatcher {
                strategy: MatchStrategy::Any,
                errors,
            }],
        }
    }
    /// Register scoped matchers in priority order.
    pub fn ordered(matchers: impl IntoIterator<Item = ErrorMatcher>) -> Self {
        Self {
            matchers: matchers.into_iter().collect(),
        }
    }
    /// First configured rule wins. Only frames with the surfaced code qualify.
    pub fn find(&self, failure: &FailedSimulation) -> Option<KnownContractErrorMatch> {
        let code = failure.contract_error.as_ref()?.code;
        for (matcher_index, matcher) in self.matchers.iter().enumerate() {
            let Some(definition) = matcher.errors.get(&code) else {
                continue;
            };
            for frame in &failure.contract_error_stack {
                if frame.code == code
                    && matcher
                        .strategy
                        .matches(&frame.contract_id, frame.issued_from)
                {
                    return Some(KnownContractErrorMatch {
                        code,
                        definition: definition.clone(),
                        contract_id: frame.contract_id.clone(),
                        issued_from: frame.issued_from,
                        event_index: frame.event_index,
                        strategy: matcher.strategy.clone(),
                        matcher_index,
                    });
                }
            }
        }
        None
    }
    /// Map only recognized failures, retaining the original simulation error as the
    /// cause.
    pub fn map_error(&self, error: ColibriError) -> ColibriError {
        if !error.is(SIM_004) {
            return error;
        }
        let Some(found) = FailedSimulation::from_error(&error).and_then(|f| self.find(f)) else {
            return error;
        };
        let mut record = json!(&found.definition);
        record["code"] = found.code.into();
        record["contractId"] = found.contract_id.to_string().into();
        record["issuedFrom"] = json!(found.issued_from);
        record["eventIndex"] = found.event_index.into();
        record["strategy"] = found.strategy.name().into();
        record["matcherIndex"] = found.matcher_index.into();
        PLG_SIM_CEM_001
            .error(format!("Contract error: {}", found.definition.message))
            .with_details(format!(
                "The transaction simulation failed with known contract error #{}.",
                found.code
            ))
            .with_diagnostic(crate::error::Diagnostic {
                root_cause: found.definition.details.unwrap_or_else(|| {
                    "A contract-defined error matched the configured mapping.".into()
                }),
                suggestion: "Inspect meta.data.match and the simulation error in the source chain."
                    .into(),
                materials: vec![],
            })
            .with_data(json!({"match":record}))
            .with_cause(error)
    }
}
