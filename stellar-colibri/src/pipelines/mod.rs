//! Named, composable transaction pipelines. Use the client shortcuts for a single
//! call. For customization, replace a typed field in `pipeline.steps` with a
//! decorated Convee step or use `Pipeline::with_plugin`. A fresh context isolates
//! each call. Use `Pipeline::context` and `Pipeline::run_with` to keep a trace.
use crate::{
    Assembly, Client, ColibriError, ErrorCode, LocalSigner, NetworkConfig, Result,
    TransactionBuilder, TransactionFee, TransactionPreconditions, TransactionResources,
    async_trait,
    error::codes::*,
    processes::{
        AuthOptions, ClassicOutcome, EnvelopeRequirement, SendOptions, Simulation,
        SimulationOptions, Submission,
    },
    signer::Signers,
    steps::{self, *},
    transaction as tx,
    xdr::*,
};
use convee::{
    Async, Context, ConveeError, Data, Either, Outcome, Pipe, Process, Step, async_step,
    pipe::{Chain, Execute},
    plugin, try_step_with,
};
use futures::{FutureExt, TryFutureExt, future::BoxFuture};
use std::sync::Arc;
mod config;
/// Typed transformations that pass step outputs and context to the next stage.
pub mod connectors;
mod graphs;
mod runtime;
pub use config::*;
pub use graphs::*;
pub use runtime::*;

mod observe;
pub use observe::*;
