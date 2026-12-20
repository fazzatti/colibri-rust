use stellar_colibri_verify::*;
const COMMIT: &str = "13b9f51d184aabde23dec820e44eed056cf9690f";
const IMAGE: &str = "docker.io/stellar/stellar-cli@sha256:ccdebe3bd4af47e01f275c3da6caeb2752d02b06bc8bc1b3db534432498810c0";
const LIMITS: BuildVerificationLimits = DEFAULT_BUILD_VERIFICATION_LIMITS;
fn github_token() -> Option<zeroize::Zeroizing<String>> {
    std::env::var("COLIBRI_TEST_GITHUB_TOKEN")
        .ok()
        .map(Into::into)
}
fn input(source: &VerificationSource) -> VerificationSourceProviderInput<'_> {
    VerificationSourceProviderInput {
        source,
        limits: &LIMITS,
        strict: false,
        metadata_url: false,
    }
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn resolves_pinned_stellar_cli_and_confirms_image_policy() -> Result<()> {
    let image = OciContainerImageResolver::default().resolve(IMAGE).await?;
    assert!(IMAGE.ends_with(&image.manifest_digest));
    assert_eq!(image.rustup_toolchain.as_deref(), Some("1.95.0"));
    let decision = OfficialStellarImagePolicy::default()
        .evaluate(&image)
        .await?;
    assert!(decision.accepted, "{decision:?}");
    assert!(!image.provenance.signature_verified);
    Ok(())
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn retrieves_exact_release_asset_with_redacted_evidence() -> Result<()> {
    let provider = GitHubVerificationSourceProvider {
        token: github_token(),
        ..Default::default()
    };
    let source = VerificationSource::GithubReleaseAsset {
        owner: "BurntSushi".into(),
        repository: "ripgrep".into(),
        tag: "14.1.1".into(),
        asset: "ripgrep-14.1.1-x86_64-unknown-linux-musl.tar.gz".into(),
    };
    let archive = provider.resolve(input(&source)).await?;
    assert_eq!(
        archive.evidence.sha256.as_deref(),
        Some("4cf9f2741e6c465ffdb7c26f38056a59e2a2544b51f7cc128ef28337eeae4d8e")
    );
    assert_eq!(archive.evidence.size, Some(2_566_310));
    assert_eq!(
        archive.evidence.format,
        Some(VerificationArchiveFormat::TarGzip)
    );
    let locator = archive.evidence.resolved_locator.unwrap();
    assert!(locator.contains("release-assets.githubusercontent.com"));
    assert!(locator.contains("%3Credacted%3E"));
    Ok(())
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn resolves_normal_archive_through_extensionless_url() -> Result<()> {
    let source = VerificationSource::url(format!(
        "https://github.com/stellar/soroban-examples/archive/{COMMIT}.tar.gz"
    ));
    let archive = HttpVerificationSourceProvider::default()
        .resolve(input(&source))
        .await?;
    assert_eq!(
        archive.evidence.sha256.as_deref(),
        Some("9da330a0820e2a65c2d178c953d473cc8d20d2763b10e6f0e0b354312681965b")
    );
    assert_eq!(archive.evidence.size, Some(1_294_428));
    assert_eq!(
        archive.evidence.format,
        Some(VerificationArchiveFormat::TarGzip)
    );
    assert_eq!(
        archive.evidence.resolved_locator,
        Some(format!(
            "https://codeload.github.com/stellar/soroban-examples/tar.gz/{COMMIT}"
        ))
    );
    Ok(())
}
#[ignore = "reads a public network endpoint"]
#[tokio::test]
async fn retrieves_exact_github_commit_archive() -> Result<()> {
    let provider = GitHubVerificationSourceProvider {
        token: github_token(),
        ..Default::default()
    };
    let source = VerificationSource::GithubArchive {
        owner: "stellar".into(),
        repository: "soroban-examples".into(),
        revision: COMMIT.into(),
        format: None,
    };
    let archive = provider.resolve(input(&source)).await?;
    assert_eq!(
        archive.evidence.sha256.as_deref(),
        Some("99914f1ae0c24483e5269026954be74532976cf3182ff4a30c196f826f53aa5d")
    );
    assert_eq!(archive.evidence.resolved_revision.as_deref(), Some(COMMIT));
    Ok(())
}
