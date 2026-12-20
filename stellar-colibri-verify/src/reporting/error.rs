use super::*;
use std::error::Error;

/// Serde values are owned, acyclic trees. Collapse unknown causes before
/// exporting and cap nesting even for application-provided metadata.
fn printable(value: &Value, depth: usize) -> Value {
    if depth >= 32 && matches!(value, Value::Array(_) | Value::Object(_)) {
        return Value::String("[Maximum serialization depth exceeded]".into());
    }
    match value {
        Value::Array(row) => Value::Array(row.iter().map(|v| printable(v, depth + 1)).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .map(|(key, v)| {
                    let item = match (key.as_str(), v) {
                        ("cause", Value::Object(_)) => json!({"type":"Object"}),
                        ("cause", Value::Array(_)) => json!({"type":"Array"}),
                        _ => printable(v, depth + 1),
                    };
                    (key.clone(), item)
                })
                .collect(),
        ),
        _ => value.clone(),
    }
}
fn cause_summary(error: &(dyn Error + 'static)) -> Value {
    if let Some(e) = error.downcast_ref::<ColibriError>() {
        json!({"name":e.name,"code":e.code,"message":e.message})
    } else if let Some(io) = error.downcast_ref::<std::io::Error>() {
        json!({"type":"io::Error","kind":format!("{:?}",io.kind()),"code":io.raw_os_error()})
    } else {
        json!({"type":"Error"})
    }
}
/// Convert a verification error to a structured JSON diagnostic.
pub fn serialize_build_verification_error(error: &ColibriError) -> Value {
    let mut snapshot = json!({"name":error.name,"code":error.code,"domain":error.domain,"message":error.message,"source":error.source});
    if let Some(details) = &error.details {
        snapshot["details"] = json!(details);
    }
    if let Some(diagnostic) = &error.diagnostic {
        snapshot["diagnostic"] = json!(diagnostic);
    }
    if let Some(meta) = &error.meta {
        snapshot["meta"] = printable(meta, 1);
    }
    if let Some(e) = error.source() {
        if !snapshot["meta"].is_object() {
            snapshot["meta"] = json!({});
        }
        snapshot["meta"]["cause"] = cause_summary(e);
    }
    snapshot
}

/// Failure discriminator used in serialized reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FailureStatus {
    /// Verification terminated before obtaining a comparison result.
    Failed,
}
/// Diagnostic with any evidence and log entries preserved by the failing stage.
#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BuildVerificationFailureReport {
    /// Machine-readable failure discriminator.
    pub status: FailureStatus,
    /// Serialized domain error.
    pub error: Value,
    /// Partial evidence if the run reached an evidence-producing stage.
    pub evidence: Option<ContractBuildVerificationEvidence>,
    /// Structured events retained by the failing run.
    pub logs: Vec<VerificationLogEvent>,
}
impl BuildVerificationFailureReport {
    /// Recover available report fields from a domain error.
    pub fn from_error(error: &ColibriError) -> Self {
        Self::with_fallback(error, None)
    }

    /// Keep large context in one place when exporting a failure. When a
    /// successful verification could not be written, keep its evidence too.
    pub fn with_fallback(
        error: &ColibriError,
        fallback: Option<&ContractBuildVerificationEvidence>,
    ) -> Self {
        let mut snapshot = serialize_build_verification_error(error);
        let details = &snapshot["meta"]["data"];
        let evidence = serde_json::from_value::<ContractBuildVerificationEvidence>(
            details["evidence"].clone(),
        )
        .ok()
        .or_else(|| fallback.cloned());
        let logs = serde_json::from_value(details["logs"].clone())
            .ok()
            .or_else(|| evidence.as_ref().map(|v| v.logs.clone()))
            .unwrap_or_default();
        if let Some(fields) = snapshot
            .pointer_mut("/meta/data")
            .and_then(Value::as_object_mut)
        {
            fields.remove("evidence");
            fields.remove("logs");
        }
        Self {
            status: FailureStatus::Failed,
            error: snapshot,
            evidence,
            logs,
        }
    }
}
