use super::*;
fn revision(rev: &str) -> VerificationSource {
    VerificationSource::GithubArchive {
        owner: "org".into(),
        repository: "repo".into(),
        revision: rev.into(),
        format: None,
    }
}
fn release(tag: &str, asset: &str) -> VerificationSource {
    VerificationSource::GithubReleaseAsset {
        owner: "org".into(),
        repository: "repo".into(),
        asset: asset.into(),
        tag: tag.into(),
    }
}
fn commit() -> SourceHttpResponse {
    json_response(json!({"sha":"012ab".repeat(8)}))
}
fn asset(endpoint: &str) -> SourceHttpResponse {
    json_response(
        json!({"assets":[{"name":"ignore.zip","url":"wrong"},{"name":"src.zip","url":endpoint}]}),
    )
}

#[test]
fn distinguishes_malformed_commit_payload() {
    let err = decode_github_revision(b"[", "org/repo", "main").unwrap_err();
    assert!(err.is(BLDV_059));
}

#[test]
fn distinguishes_missing_commit_digest() {
    let err = decode_github_revision(b"{}", "org/repo", "main").unwrap_err();
    assert!(err.is(BLDV_136));
}

#[test]
fn rejects_non_hex_object_hash() {
    let bytes = json!({"sha":"z".repeat(40)}).to_string();
    let err = decode_github_revision(bytes.as_bytes(), "org/repo", "main").unwrap_err();
    assert!(err.is(BLDV_136));
}

#[test]
fn rejects_abbreviated_commit_hash() {
    let bytes = json!({"sha":"abc1234"}).to_string();
    let err = decode_github_revision(bytes.as_bytes(), "org/repo", "main").unwrap_err();
    assert!(err.is(BLDV_136));
}

#[test]
fn accepts_full_sha256_revision_for_new_repository_format() {
    let sha = "c012".repeat(16);
    let bytes = json!({"sha":sha}).to_string();
    assert_eq!(
        decode_github_revision(bytes.as_bytes(), "org/repo", "main").unwrap(),
        sha
    );
}

#[test]
fn distinguishes_malformed_release_payload() {
    let err = decode_github_release_asset(b"not json", "org/repo", "v1", "src.zip").unwrap_err();
    assert!(err.is(BLDV_060));
}

#[test]
fn distinguishes_missing_named_asset() {
    let bytes = json!({"assets":[{"name":"other","url":"url"}]}).to_string();
    let err =
        decode_github_release_asset(bytes.as_bytes(), "org/repo", "v1", "src.zip").unwrap_err();
    assert!(err.is(BLDV_137));
}

#[test]
fn requires_nonempty_release_locator() {
    let err =
        decode_github_release_asset(&asset("").bytes, "org/repo", "v1", "src.zip").unwrap_err();
    assert!(err.is(BLDV_137));
}

#[tokio::test]
async fn resolves_revision_to_immutable_archive_and_scopes_token_to_api() {
    let queue = Queue::new([
        commit(),
        redirect("https://codeload.github.com/org/repo/sha"),
        ok(b"source"),
    ]);
    let mut provider = queue.provider();
    provider.github_token = Some("test-only".to_owned().into());
    let result = provider
        .resolve(input(&revision("feat/file")))
        .await
        .unwrap();
    assert_eq!(result.evidence.kind, SourceKind::GithubArchive);
    assert_eq!(
        result.evidence.format,
        Some(VerificationArchiveFormat::TarGzip)
    );
    assert_eq!(
        result.evidence.requested_revision.as_deref(),
        Some("feat/file")
    );
    assert_eq!(result.evidence.resolved_revision, Some("012ab".repeat(8)));
    assert_eq!(
        result.evidence.requested_locator.unwrap(),
        "https://github.com/org/repo/tree/feat%2Ffile"
    );
    assert_eq!(
        queue.call(0).url.path(),
        "/repos/org/repo/commits/feat%2Ffile"
    );
    assert_eq!(queue.call(0).max_bytes, 2 * 1024 * 1024);
    assert_eq!(queue.call(0).headers["authorization"], "Bearer test-only");
    assert_eq!(
        queue.call(1).headers["accept"],
        "application/vnd.github+json"
    );
    assert_eq!(
        queue.call(1).url.path(),
        format!("/repos/org/repo/tarball/{}", "012ab".repeat(8))
    );
    assert!(!queue.call(2).headers.contains_key("authorization"));
    assert!(!queue.call(2).headers.contains_key("accept"));
}

#[tokio::test]
async fn resolves_specific_release_asset_as_octet_stream() {
    let queue = Queue::new([
        asset("https://api.github.com/repos/org/repo/releases/assets/7"),
        ok(b"archive"),
    ]);
    let result = queue
        .provider()
        .resolve(input(&release("v1", "src.zip")))
        .await
        .unwrap();
    assert_eq!(result.evidence.kind, SourceKind::GithubReleaseAsset);
    assert_eq!(
        result.evidence.requested_locator.unwrap(),
        "https://github.com/org/repo/releases/tag/v1"
    );
    assert_eq!(result.evidence.sha256, Some(sha256_hex(b"archive")));
    assert_eq!(queue.call(0).max_bytes, 4 * 1024 * 1024);
    assert_eq!(queue.call(0).url.path(), "/repos/org/repo/releases/tags/v1");
    assert_eq!(queue.call(1).headers["accept"], "application/octet-stream");
    assert_eq!(
        queue.call(1).url.path(),
        "/repos/org/repo/releases/assets/7"
    );
}

#[tokio::test]
async fn github_provider_rejects_other_variants() {
    let err = GitHubVerificationSourceProvider::default()
        .resolve(input(&VerificationSource::url(
            "https://github.com/file.zip",
        )))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_103));
}

#[tokio::test]
async fn rejects_empty_revision() {
    let err = Queue::new([])
        .provider()
        .resolve(input(&revision("")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_011));
}

#[tokio::test]
async fn rejects_dot_segments_in_github_owner() {
    let mut request = revision("main");
    if let VerificationSource::GithubArchive { owner, .. } = &mut request {
        *owner = "..".into();
    }
    assert!(
        Queue::new([])
            .provider()
            .resolve(input(&request))
            .await
            .unwrap_err()
            .is(BLDV_011)
    );
}

#[tokio::test]
async fn rejects_empty_owner() {
    let mut request = revision("main");
    if let VerificationSource::GithubArchive { owner, .. } = &mut request {
        owner.clear();
    }
    assert!(
        Queue::new([])
            .provider()
            .resolve(input(&request))
            .await
            .unwrap_err()
            .is(BLDV_011)
    );
}

#[tokio::test]
async fn rejects_single_dot_repository() {
    let mut request = release("v1", "src.zip");
    if let VerificationSource::GithubReleaseAsset { repository, .. } = &mut request {
        *repository = ".".into();
    }
    assert!(
        Queue::new([])
            .provider()
            .resolve(input(&request))
            .await
            .unwrap_err()
            .is(BLDV_011)
    );
}

#[tokio::test]
async fn rejects_invalid_repository_path() {
    let mut request = release("v1", "src.zip");
    if let VerificationSource::GithubReleaseAsset { repository, .. } = &mut request {
        *repository = "other/dir".into();
    }
    assert!(
        Queue::new([])
            .provider()
            .resolve(input(&request))
            .await
            .unwrap_err()
            .is(BLDV_011)
    );
}

#[tokio::test]
async fn rejects_empty_release_tag() {
    let err = Queue::new([])
        .provider()
        .resolve(input(&release("", "src.zip")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_011));
}

#[tokio::test]
async fn rejects_empty_asset() {
    let err = Queue::new([])
        .provider()
        .resolve(input(&release("v1", "")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_011));
}

#[tokio::test]
async fn rejects_path_as_asset_name() {
    let err = Queue::new([])
        .provider()
        .resolve(input(&release("v1", "nested/source.zip")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_011));
}

#[tokio::test]
async fn refuses_unresolved_revision() {
    let queue = Queue::new([ok(b"{}")]);
    let err = queue
        .provider()
        .resolve(input(&revision("main")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_136));
    assert_eq!(queue.len(), 1);
}

#[tokio::test]
async fn refuses_release_missing_named_asset() {
    let queue = Queue::new([ok(b"{}")]);
    let err = queue
        .provider()
        .resolve(input(&release("v1", "src.zip")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_137));
    assert_eq!(queue.len(), 1);
}

#[tokio::test]
async fn propagates_commits_endpoint_failure() {
    let err = Queue::new([response(500, &[], b"")])
        .provider()
        .resolve(input(&revision("main")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_009));
}

#[tokio::test]
async fn propagates_release_endpoint_failure() {
    let err = Queue::new([response(503, &[], b"")])
        .provider()
        .resolve(input(&release("v1", "src.zip")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_009));
}

#[tokio::test]
async fn propagates_archive_download_error() {
    let err = Queue::new([commit(), response(404, &[], b"")])
        .provider()
        .resolve(input(&revision("main")))
        .await
        .unwrap_err();
    assert!(err.is(BLDV_009));
}

#[tokio::test]
async fn propagates_asset_download_error() {
    let err = Queue::new([
        asset("https://api.github.com/file"),
        response(403, &[], b""),
    ])
    .provider()
    .resolve(input(&release("v1", "src.zip")))
    .await
    .unwrap_err();
    assert!(err.is(BLDV_009));
}

#[tokio::test]
async fn explicit_zip_revision() {
    let queue = Queue::new([commit(), ok(b"archive")]);
    let mut src = revision("main");
    if let VerificationSource::GithubArchive { format, .. } = &mut src {
        *format = Some(GitHubArchiveFormat::Zip);
    }
    let result = queue.provider().resolve(input(&src)).await.unwrap();
    assert!(queue.call(1).url.path().contains("/zipball/"));
    assert_eq!(result.evidence.format, Some(VerificationArchiveFormat::Zip));
}

#[tokio::test]
async fn asset_download_outside_api_uses_only_public_headers() {
    let queue = Queue::new([asset("https://cdn.example.org/asset"), ok(b"file")]);
    let mut provider = queue.provider();
    provider.github_token = Some("test-only".to_owned().into());
    provider
        .resolve(input(&release("v1", "src.zip")))
        .await
        .unwrap();
    assert_eq!(
        queue.call(1).headers,
        SourceHeaders::from([("user-agent".into(), "colibri-build-verification".into())])
    );
}
