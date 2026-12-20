//! Stable, inspectable failures for core, plugins and application extensions.
//!
//! `ColibriError` preserves the native error chain in memory. Serialization only
//! includes explicit metadata, never the debug representation of a foreign error.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{error::Error, fmt, ops::Deref, sync::Arc};

pub mod codes;

/// Operation result with structured diagnostic information.
pub type Result<T> = std::result::Result<T, ColibriError>;

struct Advice {
    root_cause: &'static str,
    suggestion: &'static str,
    materials: &'static [&'static str],
}

struct Guidance {
    code: ErrorCode,
    message: Option<&'static str>,
    details: Option<&'static str>,
    diagnostic: Option<Advice>,
}

fn webauth_diagnostic(err: ColibriError) -> ColibriError {
    let (name, protocol) = if err.code.starts_with("SEP10_") {
        ("Sep10Error", Some("sep10"))
    } else if err.code.starts_with("SEP45_") {
        ("Sep45Error", Some("sep45"))
    } else {
        ("WebAuthError", None)
    };
    let class = format!("{name} {}", err.code);
    err.with_name(class).with_meta(json!({"protocol":protocol}))
}

/// A failure family. Custom plugins may define additional constant codes.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Serialize)]
pub struct ErrorCode {
    /// Stable machine-readable identifier such as `BTX_002`.
    pub code: &'static str,
    /// Catalog description of the condition that produces this code.
    pub condition: &'static str,
    /// Subsystem in which this failure originated.
    pub domain: &'static str,
    /// Public package or module that defines this error.
    pub source: &'static str,
}
impl ErrorCode {
    /// Define a static error identity for a reusable class of failures.
    pub const fn new(
        code: &'static str,
        condition: &'static str,
        domain: &'static str,
        source: &'static str,
    ) -> Self {
        Self {
            code,
            condition,
            domain,
            source,
        }
    }
    /// Resolve a stable ID from a previously serialized failure.
    pub fn lookup(id: &str) -> Option<Self> {
        codes::ALL
            .binary_search_by_key(&id, |item| item.code)
            .ok()
            .map(|i| codes::ALL[i])
    }
    // Reused IDs in third-party plugins do not inherit unrelated SDK advice.
    fn guidance(self) -> Option<&'static Guidance> {
        codes::GUIDANCE
            .binary_search_by_key(&self.code, |row| row.code.code)
            .ok()
            .map(|i| &codes::GUIDANCE[i])
            .filter(|row| row.code == self)
    }
    fn describe(self, message: Option<String>) -> ColibriError {
        let guidance = self.guidance();
        let message = message
            .or_else(|| guidance.and_then(|g| g.message).map(String::from))
            .unwrap_or_else(|| self.condition.replace('_', " ").to_lowercase());
        let mut err = ColibriError::new(self.domain, self.source, self.code, message);
        if self.source == "@colibri/webauth" {
            return webauth_diagnostic(err);
        }
        if let Some(details) = guidance.and_then(|g| g.details) {
            err = err.with_details(details);
        }
        if let Some(advice) = guidance.and_then(|g| g.diagnostic.as_ref()) {
            err = err.with_diagnostic(Diagnostic {
                root_cause: advice.root_cause.to_owned(),
                suggestion: advice.suggestion.to_owned(),
                materials: advice.materials.iter().copied().map(String::from).collect(),
            });
        }
        err
    }
    /// Create a diagnostic preserving the family and its guidance.
    pub fn error(self, message: impl Into<String>) -> ColibriError {
        self.describe(Some(message.into()))
    }
    /// Create a diagnostic with the registered message or a readable condition.
    pub fn failure(self) -> ColibriError {
        self.describe(None)
    }
    /// Attach context to a lower-level failure, retaining the original error chain.
    pub fn caused_by(self, cause: impl Error + Send + Sync + 'static) -> ColibriError {
        self.failure().with_cause(cause)
    }
    /// At a fallible adapter boundary, retain existing Colibri failures and
    /// classify foreign ones without losing their original error type.
    pub fn wrap(self, cause: impl Error + Send + Sync + 'static) -> ColibriError {
        ColibriError::from_box(Box::new(cause), self)
    }
    /// Preserve a JSON-compatible payload in `meta.data`.
    pub fn data(self, data: Value) -> ColibriError {
        self.failure().with_data(data)
    }
}

/// Advice for a user who can act on a failure.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    /// Explanation of the likely cause.
    pub root_cause: String,
    /// Suggested action a caller can take.
    pub suggestion: String,
    /// Optional references for further investigation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub materials: Vec<String>,
}

/// Portable fields shared with Colibri client and tooling errors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorInfo {
    /// Portable failure class, including any specialized name.
    pub name: String,
    /// Originating domain, such as the transaction builder or test tools.
    pub domain: String,
    /// Stable identifier suitable for branching in client code.
    pub code: String,
    /// Human-readable summary for this occurrence.
    pub message: String,
    /// Package or API that reported the failure.
    pub source: String,
    /// Additional context for the error message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// Cause, suggested action and references when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostic: Option<Diagnostic>,
    /// Portable JSON context. Review its contents before logging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

#[derive(Clone)]
struct Context {
    info: ErrorInfo,
    cause: Option<Arc<dyn Error + Send + Sync>>,
}

/// Cheaply cloneable failure suitable for sharing among asynchronous callers.
#[derive(Clone)]
pub struct ColibriError(Arc<Context>);

impl ColibriError {
    /// Create a failure from explicit domain, source, identifier and message.
    pub fn new(
        domain: impl Into<String>,
        source: impl Into<String>,
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        let code = code.into();
        Self::from(ErrorInfo {
            name: format!("ColibriError {code}"),
            domain: domain.into(),
            code,
            message: message.into(),
            source: source.into(),
            details: None,
            diagnostic: None,
            meta: None,
        })
    }
    /// Produce the generic `GEN_000` failure for an unknown condition.
    pub fn unexpected() -> Self {
        codes::GEN_000
            .error("Unexpected error")
            .with_details("An unexpected error occurred")
    }
    /// An application supplied a failure without a native error type.
    pub fn from_value(cause: Value) -> Self {
        Self::unexpected().with_meta(json!({"cause": cause}))
    }
    /// Retain typed failures across abstraction boundaries. Foreign errors are
    /// available via `std::error::Error::source`.
    pub fn from_error(error: impl Error + Send + Sync + 'static) -> Self {
        Self::from_box(Box::new(error), codes::GEN_000)
    }
    fn from_box(error: Box<dyn Error + Send + Sync>, code: ErrorCode) -> Self {
        match error.downcast::<Self>() {
            Ok(known) => *known,
            Err(cause) => {
                let mut error = code.error(cause.to_string());
                Arc::make_mut(&mut error.0).cause = Some(Arc::from(cause));
                error
            }
        }
    }
    /// Compare the stable identifier independently of message or cause.
    pub fn is(&self, code: ErrorCode) -> bool {
        self.code == code.code
    }
    /// Retain a typed cause accessible through `std::error::Error::source`.
    pub fn with_cause(mut self, cause: impl Error + Send + Sync + 'static) -> Self {
        Arc::make_mut(&mut self.0).cause = Some(Arc::new(cause));
        self
    }
    /// Override the portable class name for a specialized error family.
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        Arc::make_mut(&mut self.0).info.name = name.into();
        self
    }
    /// Add explanatory text while preserving the code and cause.
    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        Arc::make_mut(&mut self.0).info.details = Some(details.into());
        self
    }
    /// Attach remediation guidance to this occurrence.
    pub fn with_diagnostic(mut self, diagnostic: Diagnostic) -> Self {
        Arc::make_mut(&mut self.0).info.diagnostic = Some(diagnostic);
        self
    }
    /// Attach public application metadata. Never pass credentials or secret keys here.
    pub fn with_meta(mut self, meta: Value) -> Self {
        Arc::make_mut(&mut self.0).info.meta = Some(meta);
        self
    }
    /// Store structured error data under `meta.data`. Only include values safe for the
    /// caller.
    pub fn with_data(self, data: Value) -> Self {
        if self.source == "@colibri/webauth" {
            let mut meta = self.meta.clone().unwrap_or_else(|| json!({}));
            if let Some(map) = meta.as_object_mut() {
                map.insert("data".into(), data);
                return self.with_meta(meta);
            }
        }
        self.with_meta(json!({"data": data, "cause":null}))
    }
    /// Borrow `meta.data` when the error includes it.
    pub fn data(&self) -> Option<&Value> {
        self.meta.as_ref()?.get("data")
    }
    /// Export the portable error fields without traversing native causes.
    pub fn to_json(&self) -> Value {
        serde_json::to_value(&self.0.info).expect("ErrorInfo only contains JSON data")
    }
}
impl From<ErrorInfo> for ColibriError {
    fn from(info: ErrorInfo) -> Self {
        Self(Arc::new(Context { info, cause: None }))
    }
}
impl Deref for ColibriError {
    type Target = ErrorInfo;
    fn deref(&self) -> &Self::Target {
        &self.0.info
    }
}
impl fmt::Debug for ColibriError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.info.fmt(f)
    }
}
impl fmt::Display for ColibriError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl Error for ColibriError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.cause.as_deref().map(|cause| cause as &dyn Error)
    }
}
impl Serialize for ColibriError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        self.0.info.serialize(s)
    }
}
impl From<stellar_xdr::Error> for ColibriError {
    fn from(error: stellar_xdr::Error) -> Self {
        codes::HLP_XDR_09.caused_by(error)
    }
}
