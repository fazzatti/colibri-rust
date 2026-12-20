use super::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn sensitive(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    [
        "secret",
        "private",
        "seed",
        "password",
        "token",
        "signer",
        "credential",
        "signature",
        "authorization",
        "xdr",
        "api_key",
        "apikey",
        "api-key",
    ]
    .iter()
    .any(|s| lower.contains(s))
}
fn bounded(text: &str, limit: usize) -> Value {
    match text.char_indices().nth(limit) {
        None => Value::String(text.into()),
        Some((end, _)) => Value::String(format!("{}…[truncated]", &text[..end])),
    }
}
fn visit(item: &Value, limits: EvidenceLimits, level: usize) -> Value {
    let n = limits.entries;
    match item {
        Value::String(s) => bounded(s, limits.string_length),
        Value::Array(_) | Value::Object(_) if level >= limits.depth.min(128) => {
            json!("[depth limit]")
        }
        Value::Array(items) => {
            let mut result = items
                .iter()
                .take(n)
                .map(|v| visit(v, limits, level + 1))
                .collect::<Vec<_>>();
            if items.len() > n {
                result.push(json!(format!("[{} entries omitted]", items.len() - n)))
            }
            Value::Array(result)
        }
        Value::Object(items) => {
            let mut result = serde_json::Map::new();
            for (key, v) in items.iter().take(n) {
                let value = if sensitive(key) {
                    json!("[redacted]")
                } else {
                    visit(v, limits, level + 1)
                };
                result.insert(key.clone(), value);
            }
            if items.len() > n {
                result.insert("[truncated]".into(), json!(items.len() - n));
            }
            Value::Object(result)
        }
        _ => item.clone(),
    }
}
/// Examine owned JSON data only. No accessors, network handles, signers or
/// object graphs are traversed. Byte arrays may be represented with [byte_summary].
pub fn snapshot(value: &Value, limits: EvidenceLimits) -> Value {
    visit(value, limits, 0)
}
/// Return only the byte count, suitable for binary fields excluded from detailed reports.
pub fn byte_summary(bytes: &[u8]) -> Value {
    Value::String(format!("[bytes: {}]", bytes.len()))
}
/// A readable failure chain without backtraces or arbitrary debug output.
pub fn error_snapshot(error: &(dyn std::error::Error + 'static), limits: EvidenceLimits) -> Value {
    let mut result = if let Some(e) = error.downcast_ref::<ColibriError>() {
        e.to_json()
    } else {
        json!({"name":"Error","message":error.to_string()})
    };
    if let Some(cause) = error.source() {
        result["cause"] = json!({"message":cause.to_string()});
    }
    snapshot(&result, limits)
}
impl RecorderOptions {
    /// Apply built-in limits and redaction, run any application sanitizer and bound its
    /// output again.
    pub fn sanitize(&self, value: &Value) -> Result<Value> {
        let redacted = snapshot(value, self.limits);
        let Some(hook) = &self.sanitize else {
            return Ok(redacted);
        };
        catch_unwind(AssertUnwindSafe(|| hook(redacted)))
            .map_err(|_| invalid("Evidence sanitizer panicked"))?
            .map(|cleaned| snapshot(&cleaned, self.limits))
    }
}
