use super::*;
use crate::plugins::{CONTRACT_ERROR_MATCHER_PLUGIN_ID, ContractErrorMatcher};
use std::convert::Infallible;

/// Flatten Convee's nested alternative errors at the SDK boundary. The full
/// Convee trace and cleanup failures are preserved by `Pipeline::run_with`.
pub trait StepError: convee::Domain {
    /// Flatten an alternative error while preserving the underlying domain failure.
    fn into_colibri(self) -> ColibriError;
}
impl StepError for ColibriError {
    fn into_colibri(self) -> ColibriError {
        self
    }
}
impl StepError for Infallible {
    fn into_colibri(self) -> ColibriError {
        match self {}
    }
}
impl<A: StepError, B: StepError> StepError for Either<A, B> {
    fn into_colibri(self) -> ColibriError {
        match self {
            Self::Left(a) => a.into_colibri(),
            Self::Right(b) => b.into_colibri(),
        }
    }
}
/// Recover a clean domain error or retain Convee’s infrastructure and cleanup context as
/// a cause.
pub fn domain_error(error: ConveeError<ColibriError>) -> ColibriError {
    if let Some(domain) = error.domain()
        && error.cleanup.is_empty()
    {
        return domain.clone();
    }
    GEN_000.error(error.to_string()).with_cause(error)
}
/// Domain hooks shared by the native pipelines. Low-level Convee plugins may
/// also be attached directly to any individual stage, including connectors.
#[async_trait]
pub trait TransactionPlugin: Send + Sync {
    /// Stable plugin identifier used for lookup and removal.
    fn id(&self) -> &str;
    /// Transform the transaction source, operations or policies before construction.
    async fn input(
        &self,
        input: TransactionInput,
        _context: &PipelineContext,
    ) -> Result<TransactionInput> {
        Ok(input)
    }
    /// Inspect or replace the signed envelope just before its single submission.
    async fn before_send(
        &self,
        input: SendTransactionInput,
        _context: &PipelineContext,
    ) -> Result<SendTransactionInput> {
        Ok(input)
    }
    /// Runs after a successful submission, while the run still owns its resources.
    async fn after_send(
        &self,
        result: Submission,
        _context: &PipelineContext,
    ) -> Result<Submission> {
        Ok(result)
    }
    /// Map a failed simulation into application-specific diagnostics.
    fn simulation_error(&self, error: ColibriError) -> ColibriError {
        error
    }
    /// Release resources after a completed run. Use drop guards for cancellation.
    async fn finally(&self, _context: &PipelineContext) -> Result<()> {
        Ok(())
    }
}
impl TransactionPlugin for ContractErrorMatcher {
    fn id(&self) -> &str {
        CONTRACT_ERROR_MATCHER_PLUGIN_ID
    }
    fn simulation_error(&self, error: ColibriError) -> ColibriError {
        self.map_error(error)
    }
}
/// Immutable dependencies shared by the stages of one run.
#[derive(Clone)]
pub struct PipelineState {
    /// Network and transports available to this graph.
    pub client: Client,
    /// Stable graph ID used for selecting pipeline-specific hooks.
    pub pipeline: &'static str,
    plugins: Vec<Arc<dyn TransactionPlugin>>,
}
/// Native Convee context retaining stage outputs and isolated plugin state.
pub type PipelineContext = Context<PipelineState>;
impl PipelineState {
    /// Iterate the hooks in their configured order.
    pub fn plugins(&self) -> impl Iterator<Item = &dyn TransactionPlugin> {
        self.plugins.iter().map(Arc::as_ref)
    }
}
pub(super) async fn before_input(
    mut input: TransactionInput,
    ctx: PipelineContext,
) -> Result<TransactionInput> {
    for p in ctx.state().plugins() {
        input = p.input(input, &ctx).await?
    }
    Ok(input)
}
pub(super) async fn before_send(
    mut input: SendTransactionInput,
    ctx: PipelineContext,
) -> Result<SendTransactionInput> {
    for p in ctx.state().plugins() {
        input = p.before_send(input, &ctx).await?
    }
    Ok(input)
}
pub(super) async fn after_send(mut result: Submission, ctx: PipelineContext) -> Result<Submission> {
    for plugin in ctx.state().plugins() {
        result = plugin.after_send(result, &ctx).await?;
    }
    Ok(result)
}
pub(super) fn map_simulation_error(
    error: ColibriError,
    _: &SimulateTransactionInput,
    ctx: &PipelineContext,
) -> Result<Simulation> {
    Err(ctx
        .state()
        .plugins()
        .fold(error, |e, p| p.simulation_error(e)))
}
/// Resources kept here are released after finalizers. Pipeline::run_with
/// also releases them if its future is dropped while a caller keeps the trace.
pub fn run_resources(ctx: &PipelineContext) -> convee::Store {
    ctx.plugin_state("stellar-colibri.run-resources")
}
struct Release(convee::Store);
impl Drop for Release {
    fn drop(&mut self) {
        self.0.clear()
    }
}
/// All errors produced by transaction plugins during cleanup, in installation order.
/// For a failed [Pipeline::run_with] call, use
/// `diagnostic.cause::<TransactionCleanup>()` on the Convee cleanup diagnostics.
/// The primary transaction error, if any, remains available through `domain()`.
#[derive(Clone)]
pub struct TransactionCleanup {
    /// Each entry identifies the zero-based position in [Pipeline::plugins] and
    /// retains the complete plugin error. A panicking finalizer produces `GEN_000`.
    pub failures: Vec<(usize, ColibriError)>,
}
impl std::fmt::Debug for TransactionCleanup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Convee displays debug text. Keep private payloads on the typed cause.
        f.debug_list()
            .entries(self.failures.iter().map(|(index, e)| (index, &e.code)))
            .finish()
    }
}

async fn finish(ctx: PipelineContext) -> std::result::Result<(), TransactionCleanup> {
    let _release = Release(run_resources(&ctx));
    let mut failures = Vec::new();
    for (index, plugin) in ctx.state().plugins().enumerate() {
        let result = std::panic::AssertUnwindSafe(async { plugin.finally(&ctx).await })
            .catch_unwind()
            .await
            .unwrap_or_else(|_| Err(GEN_000.error("Transaction plugin panicked during cleanup")));
        if let Err(error) = result {
            failures.push((index, error));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(TransactionCleanup { failures })
    }
}
type Callback<I, O> =
    dyn Fn(I, &PipelineContext) -> BoxFuture<'static, Outcome<O, ColibriError>> + Send + Sync;
/// A typed, replaceable location in a pipeline. Holds an actual Convee step.
/// The input and output remain statically checked even after a plugin changes
/// the step's error type.
#[derive(Clone)]
pub struct Stage<I, O> {
    pub(super) id: Arc<str>,
    pub(super) identity: String,
    pub(super) supervised: bool,
    invoke: Arc<Callback<I, O>>,
}
impl<I: Data, O: Data> Stage<I, O> {
    /// Wrap a named asynchronous Convee step and preserve its identity and supervision
    /// policy.
    pub fn new<D>(step: Step<D>) -> Self
    where
        D: Process<PipelineState, Input = I, Output = O, Mode = Async>,
        D::Error: StepError,
    {
        let name = step.id();
        Self {
            id: name.clone(),
            identity: step.definition().identity(),
            supervised: step.definition().supervises(),
            invoke: Arc::new(move |input, ctx| {
                let scope = observe::ObservationGuard::start(ctx, Some(&name), &input);
                step.run_with(ctx, input)
                    .map_err(|e| e.map(StepError::into_colibri))
                    .map(move |result| scope.finish(result))
                    .boxed()
            }),
        }
    }
    /// Step identifier used by Convee traces and dependent connectors.
    pub fn id(&self) -> &str {
        &self.id
    }
    /// Execute this individual step against a supplied run context.
    pub fn run_with(
        &self,
        ctx: &PipelineContext,
        input: I,
    ) -> BoxFuture<'static, Outcome<O, ColibriError>> {
        (self.invoke)(input, ctx)
    }
    pub(super) fn forward(
        &self,
        ctx: &PipelineContext,
        prior: BoxFuture<'static, Outcome<I, ColibriError>>,
    ) -> BoxFuture<'static, Outcome<O, ColibriError>> {
        let (ctx, invoke) = (ctx.clone(), self.invoke.clone());
        prior.and_then(move |input| invoke(input, &ctx)).boxed()
    }
}
/// Typed Convee chain with per-pipeline configuration diagnostics.
pub trait Graph: Execute<PipelineState, Error = ColibriError, Mode = Async> + Default {
    /// Stable graph identity.
    const NAME: &'static str;
    /// Code for a missing network identity.
    const MISSING: ErrorCode;
    /// Code for a missing RPC endpoint.
    const NO_RPC: ErrorCode;
    /// Code used when client initialization fails.
    const UNEXPECTED: ErrorCode;
}

/// Reusable typed graph with a client and ordered application hooks.
#[derive(Clone)]
pub struct Pipeline<G> {
    /// Replaceable stages. Keep the IDs expected by later connectors.
    pub steps: G,
    pub(super) state: PipelineState,
}
impl<G: Graph> Pipeline<G> {
    /// Build the default stage graph using an existing client.
    pub fn new(client: Client) -> Self {
        Self {
            steps: G::default(),
            state: PipelineState {
                client,
                pipeline: G::NAME,
                plugins: vec![],
            },
        }
    }
    /// Validate pipeline prerequisites and initialize the default transports.
    pub fn from_network(network: NetworkConfig) -> Result<Self> {
        if network.passphrase().is_empty() {
            return Err(G::MISSING.failure());
        }
        if network.rpc_url().is_none() {
            return Err(G::NO_RPC.failure());
        }
        Client::new(network)
            .map(Self::new)
            .map_err(|e| G::UNEXPECTED.caused_by(e))
    }
    /// Return the pipeline’s stable graph ID.
    pub fn id(&self) -> &str {
        G::NAME
    }
    /// Borrow the client retained by this pipeline.
    pub fn client(&self) -> &Client {
        &self.state.client
    }
    /// Iterate installed transaction plugins in order.
    pub fn plugins(&self) -> impl Iterator<Item = &dyn TransactionPlugin> {
        self.state.plugins()
    }
    /// Derive a pipeline with one additional transaction plugin.
    #[must_use]
    pub fn with_plugin(&self, plugin: impl TransactionPlugin + 'static) -> Self {
        self.with_shared_plugin(Arc::new(plugin))
    }
    /// Share a stateful plugin with a new pipeline and retain the original pipeline.
    #[must_use]
    pub fn with_shared_plugin(&self, plugin: Arc<dyn TransactionPlugin>) -> Self {
        let mut derived = self.clone();
        derived.state.plugins.push(plugin);
        derived
    }
    /// Derive a pipeline with all plugins matching the supplied ID removed.
    #[must_use]
    pub fn without_plugin(&self, id: &str) -> Self {
        let mut derived = self.clone();
        derived.state.plugins.retain(|p| p.id() != id);
        derived
    }
    /// Use a fresh context per execution. The named connectors retain outputs.
    pub fn context(&self) -> PipelineContext {
        Context::with_capture(self.state.clone(), observe::capture(&self.state.client))
    }
    /// Access the underlying stage chain without the outer finalizer. Use `convee` for
    /// execution with finalization.
    pub fn graph(&self) -> Step<Pipe<G>> {
        Step::new(Pipe::from_chain(G::NAME, self.steps.clone()))
    }
    /// Native Convee definition including finalization. Extend it with
    /// `with_plugin`, `pipe` or `start` and supply `self.context()` at runtime.
    pub fn convee(
        &self,
    ) -> Step<
        impl Process<
            PipelineState,
            Input = G::Input,
            Output = G::Output,
            Mode = Async,
            BodyError = ColibriError,
            Error = ColibriError,
            Gates = Infallible,
        > + use<G>,
    > {
        self.graph()
            .with_plugin(plugin().named("colibri-finalize").async_finally(finish))
    }
    /// Run against a fresh context and preserve Convee errors, cleanup failures and trace
    /// data.
    pub async fn run_with(
        &self,
        ctx: &PipelineContext,
        input: G::Input,
    ) -> Outcome<G::Output, ColibriError> {
        let _release = Release(run_resources(ctx));
        let scope = observe::ObservationGuard::start(ctx, None, &input);
        scope.finish(self.convee().run_with(ctx, input).await)
    }
    /// Allocate a context, run the complete graph and return a domain-level result.
    pub async fn run(&self, input: G::Input) -> Result<G::Output> {
        self.run_with(&self.context(), input)
            .await
            .map_err(domain_error)
    }
}

// The chain is homogeneous only in its error channel. Each edge is still
// checked by the compiler. The boxed futures keep the 19-step graph small
// without forcing downstream crates to instantiate nested Either types.
macro_rules! graph {
    (
        #[doc = $doc:literal]
        $name:ident, $id:ident, $missing:ident, $no_rpc:ident, $unexpected:ident,
        $input:ty => $output:ty,
        #[doc = $start_doc:literal]
        $first:ident: $first_out:ty = $start:expr,
        $(
            #[doc = $stage_doc:literal]
            $field:ident: $from:ty => $to:ty = $step:expr
        ),+ $(,)?
    ) => {
        #[doc = $doc]
        #[derive(Clone)]
        pub struct $name {
            #[doc = $start_doc]
            pub $first: Stage<$input, $first_out>,
            $(
                #[doc = $stage_doc]
                pub $field: Stage<$from, $to>,
            )+
        }
        impl Default for $name {
            fn default() -> Self {
                Self {
                    $first: Stage::new($start),
                    $($field: Stage::new($step),)+
                }
            }
        }
        impl Chain for $name {
            type Input = $input;
            type Output = $output;
            type Mode = Async;
            type Error = ColibriError;
            const LEN: usize = 1 + [$(stringify!($field)),+].len();

            fn children(&self, ids: &mut Vec<(Arc<str>, String)>) {
                ids.push((self.$first.id.clone(), self.$first.identity.clone()));
                $(ids.push((self.$field.id.clone(), self.$field.identity.clone()));)+
            }
            fn supervises(&self) -> bool {
                [self.$first.supervised, $(self.$field.supervised),+]
                    .into_iter()
                    .any(std::convert::identity)
            }
        }
        impl Execute<PipelineState> for $name {
            fn sequence(
                &self,
                ctx: PipelineContext,
                input: $input,
            ) -> BoxFuture<'static, Outcome<$output, ColibriError>> {
                let next = self.$first.run_with(&ctx, input);
                $(let next = self.$field.forward(&ctx, next);)+
                next
            }
        }
        impl Graph for $name {
            const NAME: &'static str = $id;
            const MISSING: ErrorCode = $missing;
            const NO_RPC: ErrorCode = $no_rpc;
            const UNEXPECTED: ErrorCode = $unexpected;
        }
    };
}
pub(super) use graph;
