//! Pluggable providers for targets, sources and container manifests.
use super::*;
use async_trait::async_trait;
use std::sync::Arc;
/// Resolve local and ledger-backed verification targets.
pub mod target;
pub use target::*;
pub mod source;
pub use source::*;
pub mod image;
pub use image::*;
