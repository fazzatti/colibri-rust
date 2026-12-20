//! [`ContractBuildVerifier`] · [`VerificationTarget`] · [`ContractBuildVerificationInput`] · [`VerificationStatus`] · [`cli`]
//!
#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

use codes::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use serde_with::skip_serializing_none;
pub use stellar_colibri::{ColibriError, ErrorCode, Result, error::codes};
pub mod core;
pub use core::*;
/// Shared domain error with build-specific `BLDV` codes.
pub type BuildVerificationError = ColibriError;
pub mod archive;
pub use archive::*;
pub mod artifacts;
pub use artifacts::*;

/// Run bounded CPU and filesystem work away from the asynchronous executor.
async fn blocking<T: Send + 'static>(
    code: ErrorCode,
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| worker_error(code, e))
        .and_then(|r| r)
}
fn worker_error(code: ErrorCode, e: tokio::task::JoinError) -> ColibriError {
    code.error("A background worker stopped before returning a result")
        .with_cause(e)
}
pub mod providers;
#[cfg(test)]
#[path = "../tests/unit/blocking.rs"]
mod tests;
pub use providers::*;
/// Supply a deterministic RFC 3339 timestamp source to providers and processes.
pub type VerificationClock = std::sync::Arc<dyn Fn() -> String + Send + Sync>;
/// Return the current UTC time in RFC 3339 format.
pub fn verification_timestamp() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .expect("current UTC date fits RFC 3339")
}
pub mod runners;
pub use runners::*;
pub mod reporting;
pub use reporting::*;
pub mod processes;
pub use processes::*;
mod dependencies;
pub use dependencies::*;
pub mod pipelines;
pub mod steps;
pub use pipelines::*;
mod verifier;
pub use verifier::*;
pub mod cli;
