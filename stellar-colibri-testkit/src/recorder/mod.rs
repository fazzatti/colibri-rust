//! Structured observations of Rust tests and Colibri pipelines.
//!
//! Recording is opt-in and memory-only unless a journal directory is configured.
//! The recorder uses task-local attribution, so simultaneous cases never rely on
//! a mutable global "current test". Test results and observation failures remain
//! independent. JSON journals and standalone reports use schema version 1.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use serde_with::skip_serializing_none;
use std::{collections::BTreeMap, sync::Arc};
use stellar_colibri::{ColibriError, Result};

mod schema;
pub use schema::*;
mod evidence;
pub use evidence::*;
mod report;
pub use report::*;
mod runtime;
pub use runtime::*;

/// Journal and report schema version understood by this implementation.
pub const SCHEMA_VERSION: u8 = 1;
/// Recorder failures use the same error codes and source chains as the SDK.
pub type RecorderError = ColibriError;
/// Portable JSON evidence after applying capture limits.
pub type Evidence = Value;
fn invalid(message: &str) -> RecorderError {
    TTO_REC_002.error(message)
}
fn id() -> String {
    hex::encode(stellar_colibri::generate_random_salt())
}
fn now() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .expect("current time in RFC3339 range")
}

pub use stellar_colibri::error::codes::{TTO_REC_001, TTO_REC_002};
mod changes;
mod events;
mod listener;
mod profiling;
pub use listener::Observable;
mod runner;
pub use runner::{
    RunManifest, RunnerKind, reconcile_junit, reconcile_node_results, reconcile_rust_results,
};
mod artifacts;
pub use artifacts::{aggregate, render_report};
pub mod cli;
