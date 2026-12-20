use super::*;
type Callback<I, O> = dyn Fn(I, &BuildVerificationContext) -> BoxFuture<'static, Outcome<O, ColibriError>>
    + Send
    + Sync;
/// Replaceable Convee step with fixed input and output types.
#[derive(Clone)]
pub struct VerificationStep<I, O> {
    id: Arc<str>,
    identity: String,
    supervised: bool,
    invoke: Arc<Callback<I, O>>,
}
impl<I: Data, O: Data> VerificationStep<I, O> {
    /// Preserve the step's identity and convert its errors to the verifier's domain.
    pub fn new<D>(step: Step<D>) -> Self
    where
        D: Process<BuildVerificationRuntime, Input = I, Output = O, Mode = Async>,
        D::Error: StepError,
    {
        Self {
            id: step.id(),
            identity: step.definition().identity(),
            supervised: step.definition().supervises(),
            invoke: Arc::new(move |input, ctx| {
                step.run_with(ctx, input)
                    .map_err(|e| e.map(StepError::into_colibri))
                    .boxed()
            }),
        }
    }
    /// Return the step identifier used in the graph and execution context.
    pub fn id(&self) -> &str {
        &self.id
    }
    /// Execute the underlying step using an existing verification context.
    pub fn run_with(
        &self,
        ctx: &BuildVerificationContext,
        input: I,
    ) -> BoxFuture<'static, Outcome<O, ColibriError>> {
        (self.invoke)(input, ctx)
    }
    fn forward(
        &self,
        ctx: &BuildVerificationContext,
        prior: BoxFuture<'static, Outcome<I, ColibriError>>,
    ) -> BoxFuture<'static, Outcome<O, ColibriError>> {
        let (ctx, invoke) = (ctx.clone(), self.invoke.clone());
        prior.and_then(move |input| invoke(input, &ctx)).boxed()
    }
}
macro_rules! graph {
    ($(
        #[doc = $doc:literal]
        $field:ident: $input:ty => $output:ty = $f:ident, $id:ident;
    )+) => {
        /// Replaceable Convee steps and connectors in execution order.
        #[derive(Clone)]
        pub struct BuildVerificationSteps {
            /// Pair the original request with execution dependencies.
            pub input: VerificationStep<BuildVerificationPipelineInput, ResolveVerificationTargetInput>,
            $(
                #[doc = $doc]
                pub $field: VerificationStep<$input, $output>,
            )+
        }
        impl Default for BuildVerificationSteps {
            fn default() -> Self {
                Self {
                    input: VerificationStep::new(
                        build_verification_input_to_resolve_target()
                            .with_plugin(hook::adapter!(INPUT_TO_RESOLVE_TARGET_CONNECTOR_ID)),
                    ),
                    $($field: VerificationStep::new($f().with_plugin(hook::adapter!($id))),)+
                }
            }
        }
        impl Chain for BuildVerificationSteps {
            type Input = BuildVerificationPipelineInput;
            type Output = ContractBuildVerificationResult;
            type Mode = Async;
            type Error = ColibriError;
            const LEN: usize = 1 + [$(stringify!($field)),+].len();

            fn children(&self, ids: &mut Vec<(Arc<str>, String)>) {
                ids.push((self.input.id.clone(), self.input.identity.clone()));
                $(ids.push((self.$field.id.clone(), self.$field.identity.clone()));)+
            }
            fn supervises(&self) -> bool {
                [self.input.supervised, $(self.$field.supervised),+]
                    .into_iter()
                    .any(std::convert::identity)
            }
        }
        impl Execute<BuildVerificationRuntime> for BuildVerificationSteps {
            fn sequence(
                &self,
                ctx: BuildVerificationContext,
                input: Self::Input,
            ) -> BoxFuture<'static, Outcome<Self::Output, Self::Error>> {
                let next = self.input.run_with(&ctx, input);
                $(let next = self.$field.forward(&ctx, next);)+
                next
            }
        }
    };
}
graph! {
    /// Resolve a deployed target or record the supplied module.
    resolve_verification_target: ResolveVerificationTargetInput => ResolveVerificationTargetOutput =
        create_resolve_verification_target_step, RESOLVE_VERIFICATION_TARGET_STEP_ID;
    /// Provide the resolved target to the metadata reader.
    target_to_metadata: ResolveVerificationTargetOutput => ParseContractMetadataInput =
        build_verification_target_to_metadata, TARGET_TO_METADATA_CONNECTOR_ID;
    /// Read build metadata from the target.
    parse_contract_metadata: ParseContractMetadataInput => ParseContractMetadataOutput =
        create_parse_contract_metadata_step, PARSE_CONTRACT_METADATA_STEP_ID;
    /// Provide parsed metadata to the recipe validator.
    metadata_to_recipe: ParseContractMetadataOutput => ValidateBuildRecipeInput =
        build_verification_metadata_to_recipe, METADATA_TO_RECIPE_CONNECTOR_ID;
    /// Parse and approve the build recipe.
    validate_build_recipe: ValidateBuildRecipeInput => ValidateBuildRecipeOutput =
        create_validate_build_recipe_step, VALIDATE_BUILD_RECIPE_STEP_ID;
    /// Pass the approved source request to its provider.
    recipe_to_source: ValidateBuildRecipeOutput => ResolveSourceArchiveInput =
        build_verification_recipe_to_source, RECIPE_TO_SOURCE_CONNECTOR_ID;
    /// Load the requested source with provenance.
    resolve_source_archive: ResolveSourceArchiveInput => ResolveSourceArchiveOutput =
        create_resolve_source_archive_step, RESOLVE_SOURCE_ARCHIVE_STEP_ID;
    /// Supply the builder reference and source evidence for image resolution.
    source_to_image: ResolveSourceArchiveOutput => ResolveBuildImageInput =
        build_verification_source_to_image, SOURCE_TO_IMAGE_CONNECTOR_ID;
    /// Resolve and approve the builder image.
    resolve_build_image: ResolveBuildImageInput => ResolveBuildImageOutput =
        create_resolve_build_image_step, RESOLVE_BUILD_IMAGE_STEP_ID;
    /// Combine the resolved builder, source and runtime for execution.
    image_to_execution: ResolveBuildImageOutput => ExecuteContractBuildInput =
        build_verification_image_to_execution, IMAGE_TO_EXECUTION_CONNECTOR_ID;
    /// Prepare a workspace, execute the build and collect artifacts.
    execute_contract_build: ExecuteContractBuildInput => ExecuteContractBuildOutput =
        create_execute_contract_build_step, EXECUTE_CONTRACT_BUILD_STEP_ID;
    /// Pass changed Wasm modules to the selector.
    execution_to_artifact: ExecuteContractBuildOutput => SelectBuildArtifactInput =
        build_verification_execution_to_artifact, EXECUTION_TO_ARTIFACT_CONNECTOR_ID;
    /// Choose the unique matching package and profile.
    select_build_artifact: SelectBuildArtifactInput => SelectBuildArtifactOutput =
        create_select_build_artifact_step, SELECT_BUILD_ARTIFACT_STEP_ID;
    /// Bind the target and the chosen build artifact for comparison.
    artifact_to_comparison: SelectBuildArtifactOutput => CompareContractWasmInput =
        build_verification_artifact_to_comparison, ARTIFACT_TO_COMPARISON_CONNECTOR_ID;
    /// Compare the modules and finalize the evidence.
    compare_contract_wasm: CompareContractWasmInput => CompareContractWasmOutput =
        create_compare_contract_wasm_step, COMPARE_CONTRACT_WASM_STEP_ID;
}
