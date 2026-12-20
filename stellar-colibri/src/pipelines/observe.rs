//! In-process telemetry for transaction and read pipelines. Installing an
//! observer is optional. It cannot return a replacement result or recover an
//! error. Only attach observers trusted to inspect the values in this run.
use super::*;
use std::{
    any::Any,
    panic::{AssertUnwindSafe, catch_unwind},
};

/// Values are borrowed only while delivering a notification. Downcast them to
/// the input or output of the corresponding public stage. Cancelled includes
/// futures dropped by their owner.
#[derive(Clone, Copy)]
pub enum Observation<'a> {
    /// The stage received the supplied input.
    Started(&'a dyn Any),
    /// The stage produced the supplied output.
    Succeeded(&'a dyn Any),
    /// Execution failed, including any Convee cleanup evidence.
    Failed(&'a ConveeError<ColibriError>),
    /// The future was dropped before a result became available.
    Cancelled,
}
/// One notification for a whole pipeline or one stage within it.
#[derive(Clone, Copy)]
pub struct PipelineEvent<'a> {
    /// Context shared by stages of the same execution.
    pub context: &'a PipelineContext,
    /// Named step ID, or `None` for a notification about the whole run.
    pub stage: Option<&'a str>,
    /// Current lifecycle event borrowing the actual input, output or failure.
    pub observation: Observation<'a>,
}
/// Read-only synchronous listener for pipeline lifecycle events.
pub trait PipelineObserver: Send + Sync {
    /// Stable per observer, used to avoid double attachment to cloned clients.
    fn id(&self) -> &str;
    /// Request Convee's in-memory input and error history for this run. These
    /// inputs may include signer handles. Normal runs retain outputs only.
    fn capture_inputs(&self) -> bool {
        false
    }
    /// Inspect this event immediately. Clone only the data needed after returning.
    fn observe(&self, event: PipelineEvent<'_>);
}

pub(super) fn capture(client: &Client) -> convee::Capture {
    if client
        .observers
        .iter()
        .any(|o| catch_unwind(AssertUnwindSafe(|| o.capture_inputs())).unwrap_or(false))
    {
        convee::Capture::All
    } else {
        convee::Capture::Outputs
    }
}

impl Client {
    /// Observe pipelines created from this client, including by contract wrappers.
    pub fn observe(&mut self, observer: Arc<dyn PipelineObserver>) {
        if !self.observers.iter().any(|o| o.id() == observer.id()) {
            self.observers.push(observer);
        }
    }
}
impl<G: Graph> Pipeline<G> {
    /// Attach to this pipeline without mutating separate copies of it.
    pub fn observe(&mut self, observer: Arc<dyn PipelineObserver>) {
        self.state.client.observe(observer)
    }
}

struct Active {
    ctx: PipelineContext,
    step: Option<Arc<str>>,
}
impl Active {
    fn emit(&self, observation: Observation<'_>) {
        let event = PipelineEvent {
            context: &self.ctx,
            stage: self.step.as_deref(),
            observation,
        };
        for observer in &self.ctx.state().client.observers {
            // A non-critical observer must not replace a domain failure or
            // prevent resource finalizers from running.
            let _ = catch_unwind(AssertUnwindSafe(|| observer.observe(event)));
        }
    }
}
pub(super) struct ObservationGuard(Option<Active>);
impl ObservationGuard {
    pub fn start(ctx: &PipelineContext, step: Option<&Arc<str>>, value: &dyn Any) -> Self {
        if ctx.state().client.observers.is_empty() {
            return Self(None);
        }
        let active = Active {
            ctx: ctx.clone(),
            step: step.cloned(),
        };
        active.emit(Observation::Started(value));
        Self(Some(active))
    }
    pub fn finish<T: 'static>(self, result: Outcome<T, ColibriError>) -> Outcome<T, ColibriError> {
        self.complete(result.as_ref().map(|v| v as &dyn Any));
        result
    }
    fn complete(mut self, result: std::result::Result<&dyn Any, &ConveeError<ColibriError>>) {
        if let Some(active) = self.0.take() {
            active.emit(match result {
                Ok(value) => Observation::Succeeded(value),
                Err(error) => Observation::Failed(error),
            })
        }
    }
}
impl Drop for ObservationGuard {
    fn drop(&mut self) {
        if let Some(active) = self.0.take() {
            active.emit(Observation::Cancelled)
        }
    }
}
