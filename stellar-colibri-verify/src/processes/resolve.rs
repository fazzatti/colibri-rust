use super::*;
async fn select_source(
    run: &Run,
    recipe: &ContractBuildRecipe,
) -> Result<ResolvedVerificationSource> {
    let direct = run.request.source();
    let metadata = recipe.source_uri.as_ref().map(VerificationSource::url);
    let source = direct
        .or(metadata.as_ref())
        .ok_or_else(|| BLDV_008.failure())?;
    let input = VerificationSourceProviderInput {
        source,
        metadata_url: direct.is_none(),
        strict: run.request.mode() == Mode::StrictSep58,
        limits: &run.dependencies.runtime.limits,
    };
    run.dependencies.source_provider.resolve(input).await
}
fn validate_source(
    source: &mut ResolvedVerificationSource,
    expected: Option<&str>,
    mode: Mode,
    limits: &BuildVerificationLimits,
) -> Result<()> {
    let evidence = &mut source.evidence;
    match &source.content {
        ResolvedSourceContent::Archive { bytes, format, .. } => {
            assert_archive_limit("archive byte", bytes.len(), limits.max_archive_bytes)?;
            let actual = sha256_hex(bytes);
            if expected.is_some_and(|digest| digest != actual) {
                return Err(BLDV_010.data(json!({"expected":expected,"actual":actual})));
            }
            evidence.content = SourceContent::Archive;
            evidence.sha256 = Some(actual);
            evidence.size = Some(bytes.len());
            evidence.format = Some(*format);
        }
        ResolvedSourceContent::Directory(path) => {
            if mode == Mode::StrictSep58 {
                return Err(BLDV_011.error("Strict verification needs an exact source archive"));
            }
            *evidence = ResolvedVerificationSource::directory(path).evidence;
            evidence.resolved_locator = evidence.requested_locator.clone();
        }
    }
    Ok(())
}
async fn resolve_source(
    run: &mut Run,
    recipe: &ContractBuildRecipe,
) -> Result<ResolvedVerificationSource> {
    let mut source = select_source(run, recipe).await?;
    validate_source(
        &mut source,
        recipe.source_sha256.as_deref(),
        run.request.mode(),
        &run.dependencies.runtime.limits,
    )?;
    let info = &source.evidence;
    let (code, msg, data) = match info.content {
        SourceContent::Archive => (
            "BLDV_SOURCE_ARCHIVE_RESOLVED",
            "Resolved exact source archive bytes.",
            Some(json!({"size":info.size,"sha256":info.sha256})),
        ),
        SourceContent::Directory => (
            "BLDV_SOURCE_DIRECTORY_RESOLVED",
            "Resolved an out-of-band local source directory.",
            None,
        ),
    };
    run.evidence.facts.source = Some(info.clone());
    run.event(Level::Info, code, msg, data)
        .await
        .map(|()| source)
}
/// Resolve the selected source and record its provenance.
pub async fn resolve_source_archive(
    input: ResolveSourceArchiveInput,
) -> Result<ResolveSourceArchiveOutput> {
    let (mut run, value) = active!(input, ResolveSourceArchive);
    let source = run
        .boundary(async |r| resolve_source(r, &value.recipe).await)
        .await?;
    Ok(run.active(ResolvedSource {
        prior: Arc::new(value),
        source,
    }))
}
async fn approve(
    run: &Run,
    reference: &str,
) -> Result<(ContainerImageDetails, PolicyDecision, String)> {
    let parsed = parse_container_image_reference(reference)?;
    let policy = &run.dependencies.policy.image;
    policy.evaluate_reference(&parsed).await?.require(
        BLDV_099,
        "The selected image reference was rejected.",
        json!({"reference":reference}),
    )?;
    let image = run.dependencies.image_resolver.resolve(reference).await?;
    if image.reference != reference || image.manifest_digest != parsed.digest {
        return Err(BLDV_089.data(json!({"expected":parsed.digest,"actual":image.manifest_digest})));
    }
    let decision = policy.evaluate(&image).await?;
    decision.require(
        BLDV_017,
        "The selected image was rejected.",
        json!({"reference":reference}),
    )?;
    let toolchain = image
        .rustup_toolchain
        .clone()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| BLDV_071.data(json!({"reference":reference})))?;
    Ok((image, decision, toolchain))
}
/// Check the requested container image and resolve its identity and Rust toolchain.
pub async fn resolve_build_image(input: ResolveBuildImageInput) -> Result<ResolveBuildImageOutput> {
    let (mut run, value) = active!(input, ResolveBuildImage);
    let (image,image_policy,rustup_toolchain)=run.boundary(async |r|{
        let (image,policy,toolchain)=approve(r,&value.recipe.image).await?;
        let level=if policy.warnings.is_empty(){Level::Info}else{Level::Warning};
        r.evidence.facts.image=Some(VerificationImageEvidence{details:image_details_for_evidence(&image),policy:policy.clone()});
        let data=json!({"manifestDigest":image.manifest_digest,"architecture":image.architecture.as_deref().unwrap_or("unknown"),"os":image.os.as_deref().unwrap_or("unknown")});
        r.event(level,"BLDV_BUILD_IMAGE_APPROVED","Resolved exact OCI image facts and accepted the image policy.",Some(data)).await?;
        Ok((Arc::new(image),policy,toolchain))
    }).await?;
    Ok(run.active(ResolvedBuildImage {
        prior: Arc::new(value),
        image,
        image_policy,
        rustup_toolchain,
    }))
}
