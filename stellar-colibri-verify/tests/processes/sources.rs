use super::*;

#[tokio::test]
async fn terminal_state_skips_the_source_provider() {
    let state = resolve_source_archive(Input::new(panic_clock(), Complete(end())))
        .await
        .unwrap();
    let Complete(report) = state else { panic!() };
    assert_eq!(report, end());
}

#[tokio::test]
async fn caller_archive_is_hashed_and_evidence_is_retained() {
    let state = resolve_source_archive(Input::new(deps(), validated(request()).await))
        .await
        .unwrap();
    let info = &data(&state).source.evidence;
    assert_eq!(state.evidence().source.as_ref(), Some(info));
    assert_eq!(info.size, Some(3));
    assert_eq!(info.sha256, Some(sha256_hex(b"abc")));
    assert_eq!(info.format, Some(VerificationArchiveFormat::Tar));
    assert_eq!(
        state.evidence().logs[4].code,
        "BLDV_SOURCE_ARCHIVE_RESOLVED"
    );
}

#[tokio::test]
async fn metadata_uri_is_resolved_with_origin_information() {
    let state =
        resolve_source_archive(Input::new(deps(), validated(strict(strict_module())).await))
            .await
            .unwrap();
    let ResolvedSourceContent::Archive { name, .. } = &data(&state).source.content else {
        panic!()
    };
    assert_eq!(name, "source.tar");
    assert_eq!(data(&state).recipe.source_uri.as_deref(), Some(URI));
}

#[tokio::test]
async fn explicit_archive_takes_precedence_over_metadata_uri() {
    let req = strict(strict_module()).with_source(archive());
    let state = resolve_source_archive(Input::new(deps(), validated(req).await))
        .await
        .unwrap();
    let ResolvedSourceContent::Archive { name, .. } = &data(&state).source.content else {
        panic!()
    };
    assert_eq!(name, "app.tar");
}

#[tokio::test]
async fn directory_evidence_omits_archive_fields() {
    let req = request().with_source(VerificationSource::path("app"));
    let state = resolve_source_archive(Input::new(deps(), validated(req).await))
        .await
        .unwrap();
    let info = state.evidence().source.as_ref().unwrap();
    assert_eq!(info.content, SourceContent::Directory);
    assert_eq!(info.requested_locator, info.resolved_locator);
    assert!(info.sha256.is_none() && info.size.is_none() && info.format.is_none());
    assert_eq!(
        state.evidence().logs[4].code,
        "BLDV_SOURCE_DIRECTORY_RESOLVED"
    );
}

#[tokio::test]
async fn missing_both_caller_archive_and_metadata_uri() {
    let e = resolve_source_archive(Input::new(deps(), validated(strict(V1)).await))
        .await
        .unwrap_err();
    assert!(e.is(BLDV_008));
}

#[tokio::test]
async fn mismatch_blocks_extraction() {
    let a = Arc::new(Adapters::default());
    let e = resolve_source_archive(Input::new(
        dependencies(a.options()),
        validated(strict(V1).with_source(archive())).await,
    ))
    .await
    .unwrap_err();
    assert!(e.is(BLDV_010));
    assert_eq!(e.data().unwrap()["actual"], sha256_hex(b"abc"));
    assert_eq!(a.calls(), ["source"]);
}
#[async_trait]
impl VerificationSourceProvider for Broken {
    async fn resolve(
        &self,
        _: VerificationSourceProviderInput<'_>,
    ) -> Result<ResolvedVerificationSource> {
        Err(unexpected())
    }
}

#[tokio::test]
async fn source_error_maps_once() {
    let d = dependencies(Options {
        source_provider: Some(Arc::new(Broken)),
        ..options()
    });
    let err = resolve_source_archive(Input::new(d, validated(request()).await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_080));
}

#[tokio::test]
async fn injected_directory_is_also_rejected_for_strict_builds() {
    let req = strict(V1).with_source(VerificationSource::path("folder"));
    let err = resolve_source_archive(Input::new(deps(), validated(req).await))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_011));
}

#[tokio::test]
async fn oversized_archive_from_an_injected_provider() {
    let mut o = options();
    o.limits.max_archive_bytes = 1;
    let err = resolve_source_archive(Input::new(
        dependencies(o),
        validated(strict(strict_module())).await,
    ))
    .await
    .unwrap_err();
    assert!(err.is(BLDV_014));
}
