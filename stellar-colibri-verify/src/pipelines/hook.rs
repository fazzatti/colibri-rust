use super::*;
/// Per-execution Convee context containing step inputs, outputs and shared state.
pub type BuildVerificationContext = Context<BuildVerificationRuntime>;
/// Adapters and hooks bound to a verification run.
#[derive(Clone)]
pub struct BuildVerificationRuntime {
    /// Shared provider and policy configuration for the current verification.
    pub dependencies: Arc<BuildVerificationPipelineDependencies>,
    pub(super) plugins: Vec<Arc<dyn BuildVerificationPipelinePlugin>>,
}

/// Shared registrations can inspect or adjust a typed payload via
/// `downcast_mut`. For static input and output types, decorate a
/// `steps::create_*_step` directly with a native Convee plugin instead.
#[async_trait::async_trait]
pub trait BuildVerificationPipelinePlugin: Send + Sync {
    /// Unique registration name within the pipeline.
    fn id(&self) -> &str;
    /// Graph or step ID on which to run this hook.
    fn target(&self) -> &str;
    /// Inspect or mutate the selected step's input before execution.
    async fn on_input(
        &self,
        _: &mut (dyn Any + Send + Sync),
        _: &BuildVerificationContext,
    ) -> Result<()> {
        Ok(())
    }
    /// Inspect or mutate the selected step's output before forwarding it.
    async fn on_output(
        &self,
        _: &mut (dyn Any + Send + Sync),
        _: &BuildVerificationContext,
    ) -> Result<()> {
        Ok(())
    }
    /// Observe a failed execution without replacing its error.
    async fn on_error(&self, _: &ConveeError<ColibriError>, _: &BuildVerificationContext) {}
    /// Perform final cleanup, including after a failed invocation.
    async fn finally(&self, _: &BuildVerificationContext) -> Result<()> {
        Ok(())
    }
}
fn selected<'a>(
    id: &'a str,
    ctx: &'a BuildVerificationContext,
) -> impl Iterator<Item = &'a Arc<dyn BuildVerificationPipelinePlugin>> {
    ctx.state().plugins.iter().filter(move |p| p.target() == id)
}
pub(super) async fn input<T: Data>(
    id: &str,
    mut value: T,
    ctx: BuildVerificationContext,
) -> Result<T> {
    for hook in selected(id, &ctx) {
        hook.on_input(&mut value, &ctx).await?;
    }
    Ok(value)
}
pub(super) async fn output<T: Data>(
    id: &str,
    mut value: T,
    ctx: BuildVerificationContext,
) -> Result<T> {
    for hook in selected(id, &ctx) {
        hook.on_output(&mut value, &ctx).await?;
    }
    Ok(value)
}
pub(super) async fn error<T: Data>(
    id: &str,
    error: ConveeError<ColibriError>,
    ctx: BuildVerificationContext,
) -> Outcome<T, ColibriError> {
    for hook in selected(id, &ctx) {
        hook.on_error(&error, &ctx).await;
    }
    Err(error)
}
pub(super) async fn finish(id: &str, ctx: BuildVerificationContext) -> Result<()> {
    let mut result = Ok(());
    for hook in selected(id, &ctx) {
        result = result.and(hook.finally(&ctx).await);
    }
    result
}
macro_rules! adapter {
    ($id:expr) => {
        plugin()
            .named(format!("colibri-hooks-{}", $id))
            .async_input(|v, ctx| hook::input($id, v, ctx))
            .async_output(|v, ctx| hook::output($id, v, ctx))
            .async_error_with(|e, _, ctx| hook::error($id, e, ctx))
            .async_finally(|ctx| hook::finish($id, ctx))
    };
}
pub(super) use adapter;
