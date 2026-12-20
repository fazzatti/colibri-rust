use super::*;
/// Resolve the requested target, recording its origin or a terminal outcome.
pub async fn resolve_verification_target(
    input: ResolveVerificationTargetInput,
) -> Result<ResolveVerificationTargetOutput> {
    let mut evidence = create_verification_evidence(input.state.mode(), "");
    evidence.facts.network = input.dependencies.network_evidence.clone();
    let mut run = Run {
        request: input.state,
        dependencies: input.dependencies,
        evidence: Box::new(evidence),
        stage: Stage::ResolveVerificationTarget,
    };
    let target = run
        .boundary(async |run| {
            run.evidence.observed_at = run.timestamp();
            run.event(
                Level::Info,
                "BLDV_TARGET_RESOLUTION_STARTED",
                "Resolving exact verification target bytes.",
                None,
            )
            .await?;
            let target = run
                .dependencies
                .target_resolver
                .resolve(run.request.target())
                .await?;
            let mut facts = target.evidence().clone();
            if let Some(bytes) = target.wasm() {
                let actual = sha256_hex(bytes);
                if facts.wasm_hash.as_ref() != Some(&actual) {
                    return Err(BLDV_049.data(json!({"expected":facts.wasm_hash,"actual":actual})));
                }
                facts.wasm_length = Some(bytes.len());
            }
            run.evidence.facts.target = Some(facts);
            match target {
                ResolvedVerificationTarget::Wasm { wasm, evidence } => {
                    run.event(
                        Level::Info,
                        "BLDV_TARGET_RESOLVED",
                        "Resolved exact target Wasm and hash.",
                        None,
                    )
                    .await?;
                    Ok(Some(VerificationTargetData {
                        request: run.request.clone(),
                        wasm,
                        wasm_hash: evidence.wasm_hash.expect("target hash checked"),
                    }))
                }
                ResolvedVerificationTarget::StellarAssetContract { .. } => {
                    run.event(
                        Level::Info,
                        "BLDV_TARGET_IS_SAC",
                        "Target executable is a Stellar Asset Contract.",
                        None,
                    )
                    .await?;
                    Ok(None)
                }
            }
        })
        .await?;
    Ok(match target {
        Some(data) => run.active(data),
        None => run.finish(NotApplicableReason::StellarAssetContract),
    })
}
/// Extract build metadata from a resolved module.
pub async fn parse_contract_metadata(
    input: ParseContractMetadataInput,
) -> Result<ParseContractMetadataOutput> {
    let (mut run, value) = active!(input, ParseContractMetadata);
    let metadata = run
        .boundary(async |run| {
            let metadata = extract_contract_metadata_sections(&value.wasm)?;
            run.evidence.facts.metadata = Some(VerificationMetadataEvidence {
                section_count: metadata.sections.len(),
                selected_section: metadata.selected_section,
                entries: metadata_entries_for_evidence(&metadata.entries),
                source: "contractmetav0".into(),
            });
            let found = has_sep58_metadata(&metadata.entries);
            let (level, code, msg) = if found {
                (
                    Level::Info,
                    "BLDV_METADATA_PARSED",
                    "Decoded ordered contract metadata and found SEP-58 fields.",
                )
            } else {
                (
                    Level::Warning,
                    "BLDV_SEP58_METADATA_MISSING",
                    "Decoded contract metadata without SEP-58 build fields.",
                )
            };
            run.event(
                level,
                code,
                msg,
                Some(json!({"sectionCount":metadata.sections.len()})),
            )
            .await?;
            Ok((found, metadata))
        })
        .await?;
    if !metadata.0 && value.request.mode() == Mode::StrictSep58 {
        return Ok(run.finish(NotApplicableReason::MissingSep58Metadata));
    }
    Ok(run.active(ParsedMetadata {
        prior: Arc::new(value),
        metadata: metadata.1,
    }))
}
/// Parse the recipe for the requested mode, allowing absent strict metadata.
pub fn requested_recipe(
    mode: Mode,
    entries: &[ContractMetadataEntry],
    provided: Option<&OutOfBandBuildRecipe>,
) -> Result<Option<ContractBuildRecipe>> {
    match mode {
        Mode::StrictSep58 => parse_sep58_recipe(entries),
        Mode::OutOfBand => provided
            .ok_or_else(|| BLDV_007.failure())
            .and_then(parse_out_of_band_recipe)
            .map(Some),
    }
}
async fn policies(
    recipe: &ContractBuildRecipe,
    policy: &VerificationPolicy,
) -> Result<(PolicyDecision, PolicyDecision)> {
    let command = policy.command.evaluate(&recipe.arguments).await?;
    command.require(
        BLDV_053,
        "Rejected build command",
        json!({"arguments":recipe.arguments,"reasons":command.reasons}),
    )?;
    let options = policy
        .options
        .evaluate(&recipe.options, &recipe.arguments)
        .await?;
    options.require(
        BLDV_054,
        "Rejected build options",
        json!({"options":recipe.options,"reasons":options.reasons}),
    )?;
    Ok((command, options))
}
async fn recipe(run: &mut Run, value: &ParsedMetadata) -> Result<Option<ContractBuildRecipe>> {
    let supplied = match run.request.as_ref() {
        ContractBuildVerificationInput::StrictSep58 { .. } => None,
        ContractBuildVerificationInput::OutOfBand { recipe, .. } => Some(recipe),
    };
    let Some(recipe) = requested_recipe(run.request.mode(), &value.metadata.entries, supplied)?
    else {
        run.event(
            Level::Warning,
            "BLDV_SEP58_RECIPE_MISSING",
            "Strict metadata did not define a build recipe.",
            None,
        )
        .await?;
        return Ok(None);
    };
    let (command_policy, option_policy) = policies(&recipe, &run.dependencies.policy).await?;
    let (provenance, code) = match run.request.mode() {
        Mode::StrictSep58 => (
            RecipeProvenance::OnChainSep58Metadata,
            "BLDV_SEP58_RECIPE_VALIDATED",
        ),
        Mode::OutOfBand => (
            RecipeProvenance::CallerSupplied,
            "BLDV_OUT_OF_BAND_RECIPE_VALIDATED",
        ),
    };
    let mut redacted = recipe.clone();
    redacted.metadata = metadata_entries_for_evidence(&recipe.metadata);
    redacted.source_uri = recipe.source_uri.as_deref().map(locator);
    run.evidence.facts.recipe_provenance = Some(provenance);
    run.evidence.facts.recipe = Some(VerificationRecipeEvidence {
        provenance,
        recipe: redacted,
        command_policy,
        option_policy,
    });
    run.event(
        Level::Info,
        code,
        "Validated the exact build recipe and execution policies.",
        None,
    )
    .await?;
    Ok(Some(recipe))
}
/// Validate recipe and policy, completing early when SEP-58 metadata is absent.
pub async fn validate_build_recipe(
    input: ValidateBuildRecipeInput,
) -> Result<ValidateBuildRecipeOutput> {
    let (mut run, value) = active!(input, ValidateBuildRecipe);
    let recipe = run.boundary(async |run| recipe(run, &value).await).await?;
    Ok(match recipe {
        None => run.finish(NotApplicableReason::MissingSep58Metadata),
        Some(recipe) => run.active(ValidatedRecipe {
            prior: Arc::new(value),
            recipe,
        }),
    })
}
