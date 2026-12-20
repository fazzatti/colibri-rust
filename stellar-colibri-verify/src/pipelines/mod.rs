//! A typed, replaceable Convee chain. Replace a step with a decorated
//! definition, or register a plugin by the stable process or connector ID.
use super::*;
use convee::{
    Async, Context, ConveeError, Data, Outcome, Pipe, Process, Step,
    pipe::{Chain, Execute},
    plugin,
};
use futures::{FutureExt, TryFutureExt, future::BoxFuture};
use std::{any::Any, convert::Infallible, sync::Arc};
use stellar_colibri::pipelines::{StepError, domain_error};
use steps::*;
/// Typed adapters between the eight verification processes.
pub mod connectors;
pub use connectors::*;
mod hook;
pub use hook::*;
mod chain;
pub use chain::*;

/// Native input and output hooks contribute independent Convee error alternatives.
pub type BuildVerificationChannel<T> =
    convee::Either<ColibriError, convee::Either<ColibriError, T>>;
/// Root graph identifier accepted by pipeline plugins.
pub const BUILD_VERIFICATION_PIPELINE_ID: &str = "BuildVerificationPipeline";
/// Request type accepted by the verification graph.
pub type BuildVerificationPipelineInput = ContractBuildVerificationInput;

/// Customizable sequence for resolving, building and comparing a contract.
#[derive(Clone)]
pub struct BuildVerificationPipeline {
    /// Public typed steps that callers can decorate or replace.
    pub steps: BuildVerificationSteps,
    state: BuildVerificationRuntime,
}
/// Assemble the default graph over a resolved set of dependencies.
pub fn create_build_verification_pipeline(
    dependencies: BuildVerificationPipelineDependencies,
) -> Result<BuildVerificationPipeline> {
    normalize_build_verification_limits(dependencies.runtime.limits)?;
    let pipe = BuildVerificationPipeline {
        steps: BuildVerificationSteps::default(),
        state: BuildVerificationRuntime {
            dependencies: Arc::new(dependencies),
            plugins: Vec::new(),
        },
    };
    pipe.validate().map(|()| pipe)
}
impl BuildVerificationPipeline {
    /// Return the root identifier for step inspection and plugin targeting.
    pub fn id(&self) -> &'static str {
        BUILD_VERIFICATION_PIPELINE_ID
    }
    /// Borrow the graph's shared dependencies.
    pub fn dependencies(&self) -> &Arc<BuildVerificationPipelineDependencies> {
        &self.state.dependencies
    }
    /// Create a fresh context with the current plugin registrations.
    pub fn context(&self) -> BuildVerificationContext {
        Context::new(self.state.clone())
    }
    /// Return the underlying typed graph for direct Convee inspection.
    pub fn graph(&self) -> Step<Pipe<BuildVerificationSteps>> {
        Step::new(Pipe::from_chain(self.id(), self.steps.clone()))
    }
    /// Validate step identity and structure before execution.
    pub fn validate(&self) -> Result<()> {
        self.graph().validate().map_err(|e| BLDV_075.caused_by(e))
    }
    /// Iterate through registered hooks in execution order.
    pub fn plugins(&self) -> impl Iterator<Item = &dyn BuildVerificationPipelinePlugin> {
        self.state.plugins.iter().map(Arc::as_ref)
    }
    /// Register a uniquely named hook on an existing graph node.
    pub fn add_plugin(&mut self, plugin: Arc<dyn BuildVerificationPipelinePlugin>) -> Result<()> {
        let id = plugin.id();
        let target = plugin.target();
        if target != self.id() && !self.graph().children().iter().any(|s| s.as_ref() == target) {
            return Err(BLDV_075
                .error("Unknown build verification plugin target")
                .with_data(json!({"target":target})));
        }
        if id.is_empty() || self.plugins().any(|p| p.id() == id) {
            return Err(BLDV_075
                .error("Expected a unique plugin name")
                .with_data(json!({"id":id})));
        }
        self.state.plugins.push(plugin);
        Ok(())
    }
    /// Clone the pipeline and register one additional hook on the clone.
    pub fn with_plugin(
        &self,
        plugin: impl BuildVerificationPipelinePlugin + 'static,
    ) -> Result<Self> {
        let mut other = self.clone();
        other.add_plugin(Arc::new(plugin))?;
        Ok(other)
    }
    /// Unregister any hook with this name from future contexts.
    pub fn remove_plugin(&mut self, id: &str) {
        self.state.plugins.retain(|plugin| plugin.id() != id);
    }
    /// Expose the graph as an executable Convee step with root hooks installed.
    pub fn convee(
        &self,
    ) -> Step<
        impl Process<
            BuildVerificationRuntime,
            Input = BuildVerificationPipelineInput,
            Output = ContractBuildVerificationResult,
            Mode = Async,
            BodyError = ColibriError,
            Error = BuildVerificationChannel<ColibriError>,
            Gates = BuildVerificationChannel<Infallible>,
        > + use<>,
    > {
        self.graph()
            .with_plugin(hook::adapter!(BUILD_VERIFICATION_PIPELINE_ID))
    }
    /// Execute in a caller-owned context and retain Convee error information.
    pub async fn run_with(
        &self,
        ctx: &BuildVerificationContext,
        input: BuildVerificationPipelineInput,
    ) -> Outcome<ContractBuildVerificationResult, ColibriError> {
        self.convee()
            .run_with(ctx, input)
            .await
            .map_err(|e| e.map(StepError::into_colibri))
    }
    /// Validate and run in a fresh context, returning domain errors directly.
    pub async fn run(
        &self,
        input: BuildVerificationPipelineInput,
    ) -> Result<ContractBuildVerificationResult> {
        self.validate()?;
        self.run_with(&self.context(), input)
            .await
            .map_err(domain_error)
    }
}
