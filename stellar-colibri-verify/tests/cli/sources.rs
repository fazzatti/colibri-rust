use super::*;

#[test]
fn local_source() {
    assert_eq!(
        verification_source_from_flags(&flags(&["--source", "./source"])).unwrap(),
        Some(VerificationSource::path("./source"))
    );
}

#[test]
fn remote_source() {
    let url = "https://example.org/archive.zip?token=secret";
    let source = verification_source_from_flags(&flags(&["--source-url", url]))
        .unwrap()
        .unwrap();
    assert_eq!(source, VerificationSource::url(url));
    assert!(!format!("{source:?}").contains("secret"));
}

#[test]
fn github_default_format() {
    let f = flags(&[
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-revision",
        "main",
    ]);
    assert_eq!(
        verification_source_from_flags(&f).unwrap(),
        Some(VerificationSource::GithubArchive {
            owner: "org".into(),
            repository: "repo".into(),
            revision: "main".into(),
            format: Some(GitHubArchiveFormat::TarGzip)
        })
    );
}

#[test]
fn github_tar_gz() {
    let f = flags(&[
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-revision",
        "tag",
        "--github-format",
        "tar.gz",
    ]);
    assert!(matches!(
        verification_source_from_flags(&f).unwrap(),
        Some(VerificationSource::GithubArchive {
            format: Some(GitHubArchiveFormat::TarGzip),
            ..
        })
    ));
}

#[test]
fn github_zip() {
    let f = flags(&[
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-revision",
        "tag",
        "--github-format",
        "zip",
    ]);
    assert!(matches!(
        verification_source_from_flags(&f).unwrap(),
        Some(VerificationSource::GithubArchive {
            format: Some(GitHubArchiveFormat::Zip),
            ..
        })
    ));
}

#[test]
fn github_release() {
    let f = flags(&[
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-release-tag",
        "v1",
        "--github-release-asset",
        "src.tgz",
    ]);
    assert_eq!(
        verification_source_from_flags(&f).unwrap(),
        Some(VerificationSource::GithubReleaseAsset {
            owner: "org".into(),
            repository: "repo".into(),
            tag: "v1".into(),
            asset: "src.tgz".into()
        })
    );
}

#[test]
fn two_explicit_groups() {
    let f = flags(&["--source", "here", "--source-url", "https://example.org"]);
    assert!(verification_source_from_flags(&f).unwrap_err().is(BLDV_119));
}

#[test]
fn local_path_conflicts_with_github() {
    let f = flags(&["--source", "local", "--github-owner", "org"]);
    assert!(verification_source_from_flags(&f).unwrap_err().is(BLDV_119));
}

#[test]
fn url_conflicts_with_github() {
    let f = flags(&[
        "--source-url",
        "https://example.org",
        "--github-repository",
        "repo",
    ]);
    assert!(verification_source_from_flags(&f).unwrap_err().is(BLDV_119));
}

#[test]
fn missing_owner() {
    let f = flags(&["--github-repository", "repo"]);
    assert!(verification_source_from_flags(&f).unwrap_err().is(BLDV_120));
}

#[test]
fn missing_repository() {
    let f = flags(&["--github-owner", "org"]);
    assert!(verification_source_from_flags(&f).unwrap_err().is(BLDV_120));
}

#[test]
fn cannot_mix_revision_and_asset() {
    let f = flags(&[
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-revision",
        "main",
        "--github-release-asset",
        "src.tar",
    ]);
    assert!(verification_source_from_flags(&f).unwrap_err().is(BLDV_121));
}

#[test]
fn cannot_mix_revision_and_tag() {
    let f = flags(&[
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-revision",
        "main",
        "--github-release-tag",
        "v2",
    ]);
    assert!(verification_source_from_flags(&f).unwrap_err().is(BLDV_121));
}

#[test]
fn unknown_format() {
    let f = flags(&[
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-revision",
        "main",
        "--github-format",
        "tar",
    ]);
    assert!(verification_source_from_flags(&f).unwrap_err().is(BLDV_122));
}

#[test]
fn missing_release_tag() {
    let f = flags(&[
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-release-asset",
        "src.tar",
    ]);
    assert!(verification_source_from_flags(&f).unwrap_err().is(BLDV_123));
}

#[test]
fn missing_release_asset() {
    let f = flags(&[
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-release-tag",
        "v2",
    ]);
    assert!(verification_source_from_flags(&f).unwrap_err().is(BLDV_123));
}

#[test]
fn release_does_not_support_archive_format() {
    let f = flags(&[
        "--github-owner",
        "org",
        "--github-repository",
        "repo",
        "--github-release-tag",
        "v2",
        "--github-release-asset",
        "src.tar",
        "--github-format",
        "zip",
    ]);
    assert!(verification_source_from_flags(&f).unwrap_err().is(BLDV_123));
}

#[tokio::test]
async fn strict_local_wasm() {
    let req = verification_input_from_flags(&flags(&["--wasm", "local.wasm"]), &Io::default())
        .await
        .unwrap();
    assert_eq!(req.mode(), ContractBuildVerificationMode::StrictSep58);
    assert_eq!(req.target().label(), Some("local.wasm"));
    assert!(req.source().is_none());
    assert!(format!("{:?}", req.target()).contains("wasmLength"));
}

#[tokio::test]
async fn caller_supplied_recipe() {
    let f = flags(&[
        "--wasm",
        "local.wasm",
        "--recipe",
        "recipe.json",
        "--source",
        "src",
    ]);
    let Request::OutOfBand { recipe, source, .. } =
        verification_input_from_flags(&f, &Io::default())
            .await
            .unwrap()
    else {
        panic!()
    };
    assert_eq!(recipe.image, IMAGE);
    assert_eq!(recipe.options.unwrap(), ["--locked"]);
    assert_eq!(source, VerificationSource::path("src"));
}

#[tokio::test]
async fn explicit_recipe_requires_a_source() {
    let f = flags(&["--wasm", "local.wasm", "--recipe", "recipe.json"]);
    assert!(
        verification_input_from_flags(&f, &Io::default())
            .await
            .unwrap_err()
            .is(BLDV_124)
    );
}

#[tokio::test]
async fn missing_recipe_file() {
    let f = flags(&[
        "--wasm",
        "local.wasm",
        "--recipe",
        "unknown.json",
        "--source",
        "src",
    ]);
    assert!(
        verification_input_from_flags(&f, &Io::default())
            .await
            .unwrap_err()
            .is(BLDV_125)
    );
}

#[tokio::test]
async fn malformed_recipe_file() {
    let f = flags(&[
        "--wasm",
        "local.wasm",
        "--recipe",
        "invalid.json",
        "--source",
        "src",
    ]);
    assert!(
        verification_input_from_flags(&f, &Io::default())
            .await
            .unwrap_err()
            .is(BLDV_126)
    );
}

#[tokio::test]
async fn invalid_source_stops_before_recipe_read() {
    let f = flags(&[
        "--wasm",
        "local.wasm",
        "--source",
        "path",
        "--source-url",
        "https://other.test",
        "--recipe",
        "unknown.json",
    ]);
    assert!(
        verification_input_from_flags(&f, &Io::default())
            .await
            .unwrap_err()
            .is(BLDV_119)
    );
}

#[test]
fn ignores_tokens_without_request() {
    assert!(
        verification_github_token_from_flags(
            &flags(&["--github-revision", "main"]),
            &Io::default()
        )
        .unwrap()
        .is_none()
    );
}

#[test]
fn reads_named_token() {
    let f = flags(&["--github-revision", "main", "--github-token-env", "KEY"]);
    let token = verification_github_token_from_flags(&f, &Io::default())
        .unwrap()
        .unwrap();
    assert_eq!(token.as_str(), "explicit-test-token");
}

#[test]
fn disallow_non_github_token_request() {
    let f = flags(&[
        "--source-url",
        "https://other.test",
        "--github-token-env",
        "KEY",
    ]);
    assert!(
        verification_github_token_from_flags(&f, &Io::default())
            .unwrap_err()
            .is(BLDV_129)
    );
}

#[test]
fn environment_missing() {
    let f = flags(&["--github-revision", "x", "--github-token-env", "UNKNOWN"]);
    assert!(
        verification_github_token_from_flags(&f, &Io::default())
            .unwrap_err()
            .is(BLDV_128)
    );
}

#[test]
fn environment_empty() {
    let f = flags(&["--github-revision", "x", "--github-token-env", "EMPTY"]);
    assert!(
        verification_github_token_from_flags(&f, &Io::default())
            .unwrap_err()
            .is(BLDV_128)
    );
}

#[test]
fn environment_access_denied() {
    let f = flags(&["--github-revision", "x", "--github-token-env", "FORBIDDEN"]);
    assert!(
        verification_github_token_from_flags(&f, &Io::default())
            .unwrap_err()
            .is(BLDV_127)
    );
}
