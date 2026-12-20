//! [`StellarQuickstart`] · [`QuickstartOptions`] · [`ExecutionRecorder`] · [`TestObserver`] · [`recorder::cli`]
//!
#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

mod config;
mod docker;
mod logs;
mod quickstart;
mod readiness;
pub use logs::{DockerLogDecoder, stream_container_logs};
pub use stellar_colibri::error::codes::{
    TTO_QKS_001, TTO_QKS_002, TTO_QKS_003, TTO_QKS_004, TTO_QKS_005,
};
/// Stable Quickstart diagnostics, ordered by error code.
pub const QUICKSTART_ERRORS: [stellar_colibri::ErrorCode; 5] = [
    TTO_QKS_001,
    TTO_QKS_002,
    TTO_QKS_003,
    TTO_QKS_004,
    TTO_QKS_005,
];

pub use config::*;
pub use docker::{
    ContainerConfig, ContainerInspectInfo, ContainerState, Docker, DockerCommand, DockerConnection,
};
pub use quickstart::{ManagedContainer, QuickstartNetwork, StellarQuickstart};

/// A failure at a specific Quickstart boundary.
#[derive(Debug, thiserror::Error)]
pub enum QuickstartError {
    /// An option or combination is invalid.
    #[error("TTO_QKS_001: {0}")]
    InvalidConfiguration(String),
    /// The Docker endpoint could not be determined.
    #[error("TTO_QKS_002: {0}")]
    DockerConfiguration(String),
    /// Container state, port mapping, or a Docker operation failed.
    #[error("TTO_QKS_003: {0}")]
    Container(String),
    /// Pulling a requested image failed.
    #[error("TTO_QKS_004: {0}")]
    Image(String),
    /// The required Stellar services did not become ready.
    #[error("TTO_QKS_005: {0}")]
    Readiness(String),
}

impl QuickstartError {
    /// Stable code shared with Colibri's test tooling.
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidConfiguration(_) => "TTO_QKS_001",
            Self::DockerConfiguration(_) => "TTO_QKS_002",
            Self::Container(_) => "TTO_QKS_003",
            Self::Image(_) => "TTO_QKS_004",
            Self::Readiness(_) => "TTO_QKS_005",
        }
    }
}
/// Result of a Quickstart operation.
pub type QuickstartResult<T> = std::result::Result<T, QuickstartError>;
/// Log thresholds with the same numeric order as the TypeScript testkit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum LogLevel {
    /// Most detailed lifecycle trace.
    Trace,
    /// Diagnostic messages and more urgent events.
    Debug,
    /// Normal progress, including image pulls and readiness.
    Info,
    /// Recoverable issues and warnings.
    Warn,
    /// Failures only.
    Error,
    /// Suppress normal lifecycle output.
    Silent,
}
impl From<u8> for LogLevel {
    fn from(level: u8) -> Self {
        match level {
            0 => Self::Trace,
            1 => Self::Debug,
            2 => Self::Info,
            4 => Self::Error,
            5 => Self::Silent,
            _ => Self::Warn,
        }
    }
}
impl From<&str> for LogLevel {
    fn from(level: &str) -> Self {
        match level.to_ascii_lowercase().as_str() {
            "trace" => Self::Trace,
            "debug" => Self::Debug,
            "info" => Self::Info,
            "error" => Self::Error,
            "silent" => Self::Silent,
            _ => Self::Warn,
        }
    }
}
/// Receives lifecycle messages after threshold filtering.
pub trait Logger: Send + Sync {
    /// Deliver a lifecycle message at the specified severity.
    fn log(&self, level: LogLevel, text: &str);
}
/// Write labeled Quickstart progress to standard error.
pub struct ConsoleLogger;
impl Logger for ConsoleLogger {
    fn log(&self, level: LogLevel, text: &str) {
        eprintln!("[StellarQuickstart {level:?}] {text}");
    }
}
impl QuickstartError {
    /// The human-readable message without the code prefix used by `Display`.
    pub fn message(&self) -> &str {
        match self {
            Self::InvalidConfiguration(s)
            | Self::DockerConfiguration(s)
            | Self::Container(s)
            | Self::Image(s)
            | Self::Readiness(s) => s,
        }
    }

    /// Build a portable problem report for tools and CI. The caller can fill in
    /// `details` and `diagnostic` with application guidance before serialization.
    /// Foreign errors contribute only their display message. Rust stack traces
    /// may contain private filesystem paths and are never captured implicitly.
    pub fn report(
        &self,
        data: serde_json::Value,
        cause: Option<&dyn std::error::Error>,
    ) -> stellar_colibri::error::ErrorInfo {
        let cause = cause.map(|e| serde_json::json!({"name":"Error","message":e.to_string()}));
        stellar_colibri::error::ErrorInfo {
            name: format!("QuickstartError {}", self.code()),
            code: self.code().into(),
            domain: "tools".into(),
            source: "@colibri/test-tooling/quickstart".into(),
            message: self.message().into(),
            details: Some(self.message().into()),
            diagnostic: None,
            meta: Some(serde_json::json!({"data":data,"cause":cause})),
        }
    }

    /// Serialize additional diagnostic fields without losing the stable error identity.
    pub fn diagnostic(
        &self,
        data: serde_json::Value,
        cause: Option<&dyn std::error::Error>,
    ) -> serde_json::Value {
        serde_json::to_value(self.report(data, cause))
            .expect("Quickstart reports contain only JSON data")
    }
}
impl serde::Serialize for QuickstartError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.report(serde_json::json!({}), None)
            .serialize(serializer)
    }
}

pub mod recorder;
pub use recorder::{ExecutionRecorder, TestObserver, TestRecorder};
