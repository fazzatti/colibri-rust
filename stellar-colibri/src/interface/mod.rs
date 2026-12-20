//! Structural conformance and independent SEP-47 metadata claims.
//!
//! `spec.analyze_interface(standards::SEP41.latest())` checks parameter names,
//! order, nested types and outputs. Extra methods or user types are allowed.
//! For SEP-57 select a component under `standards::SEP57.reference` or
//! explicitly opt into `standards::SEP57.minimum`.
use crate::{
    Contract, Result, Spec,
    spec::{ContractMetadata, SepClaim},
    xdr::*,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
mod compare;
mod definition;
pub mod standards;
pub use definition::*;

/// A leaf-level difference. Missing keys are omitted, distinct from JSON null.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Difference {
    /// Location of this difference within the compared declaration.
    pub path: String,
    /// Required representation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<Value>,
    /// Observed representation in the contract.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual: Option<Value>,
}
/// Differences in a function that exists under the expected name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FunctionMismatch {
    /// Original function name.
    pub name: String,
    /// Specific differences in parameters or results.
    pub differences: Vec<Difference>,
}
/// Name and category used to identify a user-defined type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TypeId {
    /// Contract type name.
    pub name: String,
    /// Declaration kind.
    pub kind: TypeKind,
}
/// Structural differences in an existing user-defined type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TypeMismatch {
    /// Type expected by the interface.
    #[serde(flatten)]
    pub id: TypeId,
    /// Specific differences in the normalized declaration.
    pub differences: Vec<Difference>,
}
/// Detailed ABI comparison independent of the contract’s own metadata claims.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InterfaceAnalysis {
    /// Whether all required functions and types match. Additional declarations are
    /// allowed.
    pub matches: bool,
    /// Required methods absent from the contract.
    pub missing_functions: Vec<String>,
    /// Present methods with incompatible signatures.
    pub incompatible_functions: Vec<FunctionMismatch>,
    /// Contract methods outside the required interface.
    pub additional_functions: Vec<String>,
    /// Required custom declarations missing from the spec.
    pub missing_types: Vec<TypeId>,
    /// Existing types with incompatible definitions.
    pub incompatible_types: Vec<TypeMismatch>,
    /// Contract types outside the required interface.
    pub additional_types: Vec<TypeId>,
}
/// Contract’s own metadata claim for the inspected standard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClaimInspection {
    /// Whether at least one matching declaration exists.
    pub declared: bool,
    /// Individual matching claims, including duplicates.
    pub declarations: Vec<SepClaim>,
}
/// Identity of the exact standard and interface used for a comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StandardIdentity {
    /// SEP number.
    pub sep: u64,
    /// Standard revision.
    pub version: String,
    /// Machine-readable identifier for this particular interface.
    pub interface_id: String,
    /// Display name of the interface.
    pub interface_name: String,
}
/// Independent metadata and structural findings for one standard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StandardInspection {
    /// Revision and interface that were checked.
    pub standard: StandardIdentity,
    /// Whether the contract says it implements the standard.
    pub claim: ClaimInspection,
    /// Whether the contract’s signatures and types satisfy the interface.
    pub interface: InterfaceAnalysis,
}

impl InterfaceAnalysis {
    fn functions(&mut self, spec: &Spec, requirements: &[Function]) {
        let functions: BTreeMap<_, _> = spec
            .functions()
            .map(|f| (f.name.0.to_utf8_string_lossy(), f))
            .collect();
        let mut bindings = BTreeMap::new();
        for expected in requirements {
            let Some(actual) = functions.get(&expected.name) else {
                self.missing_functions.push(expected.name.clone());
                continue;
            };
            let differences = compare::function(expected, actual, &mut bindings);
            if !differences.is_empty() {
                self.incompatible_functions.push(FunctionMismatch {
                    name: expected.name.clone(),
                    differences,
                })
            }
        }
        let required: BTreeSet<_> = requirements.iter().map(|f| &f.name).collect();
        self.additional_functions = spec
            .functions()
            .map(|f| f.name.0.to_utf8_string_lossy())
            .filter(|name| !required.contains(name))
            .collect();
    }
    fn user_types(&mut self, spec: &Spec, requirements: &[UserType]) {
        let types: Vec<_> = spec
            .entries()
            .iter()
            .filter_map(UserType::from_entry)
            .collect();
        let entries: BTreeMap<_, _> = types.iter().map(|t| (&t.name, t)).collect();
        for expected in requirements {
            let Some(actual) = entries.get(&expected.name) else {
                self.missing_types.push(expected.id());
                continue;
            };
            let differences = if expected.kind != actual.kind {
                compare::values(&json!(expected.kind), &json!(actual.kind), "kind")
            } else {
                compare::values(&expected.definition, &actual.definition, "definition")
            };
            if !differences.is_empty() {
                self.incompatible_types.push(TypeMismatch {
                    id: expected.id(),
                    differences,
                })
            }
        }
        let required: BTreeSet<_> = requirements.iter().map(|t| &t.name).collect();
        self.additional_types = types
            .iter()
            .filter(|t| !required.contains(&t.name))
            .map(UserType::id)
            .collect();
    }
}

impl Spec {
    /// Compare required functions and types and list missing, incompatible and additional
    /// declarations.
    pub fn analyze_interface(&self, standard: &StandardProvider) -> InterfaceAnalysis {
        let mut analysis = InterfaceAnalysis::default();
        analysis.functions(self, &standard.interface.functions);
        analysis.user_types(self, &standard.interface.types);
        analysis.matches = analysis.missing_functions.is_empty()
            && analysis.incompatible_functions.is_empty()
            && analysis.missing_types.is_empty()
            && analysis.incompatible_types.is_empty();
        analysis
    }
    /// Test whether the specification satisfies every required signature and type.
    pub fn matches_interface(&self, standard: &StandardProvider) -> bool {
        self.analyze_interface(standard).matches
    }
}

/// Parse one Wasm snapshot for both metadata and spec. Preserve provider order
/// and duplicate claims. No network or signing is involved.
pub fn inspect_standards(
    wasm: &[u8],
    standards: &[&StandardProvider],
) -> Result<Vec<StandardInspection>> {
    let claims = ContractMetadata::from_wasm(wasm)?.sep_claims();
    let spec = Spec::from_wasm(wasm)?;
    Ok(standards
        .iter()
        .map(|p| {
            let declarations: Vec<_> = claims
                .claims
                .iter()
                .filter(|c| c.sep == p.sep)
                .cloned()
                .collect();
            StandardInspection {
                standard: StandardIdentity {
                    sep: p.sep,
                    version: p.version.clone(),
                    interface_id: p.interface.id.clone(),
                    interface_name: p.interface.name.clone(),
                },
                claim: ClaimInspection {
                    declared: !declarations.is_empty(),
                    declarations,
                },
                interface: spec.analyze_interface(p),
            }
        })
        .collect())
}

impl Contract {
    /// Compare a loaded specification or local Wasm against a standard without a network
    /// request.
    pub fn analyze_interface(&self, standard: &StandardProvider) -> Result<InterfaceAnalysis> {
        match self.configured_spec() {
            Some(spec) => Ok(spec.analyze_interface(standard)),
            None => self
                .wasm()
                .and_then(Spec::from_wasm)
                .map(|s| s.analyze_interface(standard)),
        }
    }
    /// Test whether this contract satisfies the specified interface.
    pub fn matches_interface(&self, standard: &StandardProvider) -> Result<bool> {
        self.analyze_interface(standard).map(|a| a.matches)
    }
    /// Inspect both the claims and the ABI from the same retained Wasm bytes.
    pub fn inspect_standards(
        &self,
        standards: &[&StandardProvider],
    ) -> Result<Vec<StandardInspection>> {
        self.wasm().and_then(|w| inspect_standards(w, standards))
    }
}
