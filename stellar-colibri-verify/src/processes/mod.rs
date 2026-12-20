//! Each verification stage is independently callable. It consumes the
//! previous typed state and records only redacted facts. Terminal states
//! flow through later steps without invoking providers or executing builds.
use super::*;
use BuildVerificationStage as Stage;
use ContractBuildVerificationMode as Mode;
use futures::FutureExt;
use std::{ops::Deref, panic::AssertUnwindSafe, sync::Arc};

mod state;
pub use state::*;
mod context;
use context::{Run, active};
mod metadata;
pub use metadata::*;
mod compare;
mod execute;
mod resolve;
pub use compare::*;
pub use execute::*;
pub use resolve::*;
