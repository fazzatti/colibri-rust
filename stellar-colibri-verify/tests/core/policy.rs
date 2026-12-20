use super::*;

#[tokio::test]
async fn only_exact_verb() {
    let d = DefaultBuildCommandPolicy
        .evaluate(&command())
        .await
        .unwrap();
    assert!(d.accepted);
    assert_eq!(d.checks[0].observed, Some(json!(command())));
    assert_eq!(d.version, "1");
}

#[tokio::test]
async fn wrong_order() {
    let d = DefaultBuildCommandPolicy
        .evaluate(&args(&["build", "contract"]))
        .await
        .unwrap();
    assert!(!d.accepted);
    assert_eq!(d.reasons.len(), 1);
}

#[tokio::test]
async fn extra_argument() {
    let d = DefaultBuildCommandPolicy
        .evaluate(&args(&["contract", "build", "--release"]))
        .await
        .unwrap();
    assert!(!d.accepted);
}

#[tokio::test]
async fn documented_switches_and_values() {
    let options = args(&[
        "--all-features",
        "--ignore-checks",
        "--locked",
        "--no-default-features",
        "--offline",
        "--optimize",
        "--release",
        "--wasm32v1-none",
        "--features=a,b",
        "--manifest-path=./token/Cargo.toml",
        "--package=token",
        "--profile=release",
    ]);
    let d = DefaultBuildOptionPolicy
        .evaluate(&options, &command())
        .await
        .unwrap();
    assert!(d.accepted);
    assert_eq!(d.checks.len(), options.len() + 2);
}

#[tokio::test]
async fn rejects_options_for_wrong_command() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&[], &args(&["contract", "deploy"]))
        .await
        .unwrap();
    assert!(!d.accepted);
    assert!(!d.checks[0].passed);
}

#[tokio::test]
async fn unknown_switch() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&args(&["--flag"]), &command())
        .await
        .unwrap();
    assert!(!d.accepted);
}

#[tokio::test]
async fn bare_value() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&args(&["--package"]), &command())
        .await
        .unwrap();
    assert!(!d.accepted);
}

#[tokio::test]
async fn missing_name() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&args(&["=x"]), &command())
        .await
        .unwrap();
    assert!(!d.accepted);
    assert_eq!(d.checks[1].name, "option:unknown");
}

#[tokio::test]
async fn duplicate_singleton() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&args(&["--features=a", "--features=b"]), &command())
        .await
        .unwrap();
    assert!(!d.accepted);
    assert!(!d.checks.last().unwrap().passed);
}

#[tokio::test]
async fn escape_source() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&args(&["--manifest-path=../Cargo.toml"]), &command())
        .await
        .unwrap();
    assert!(!d.accepted);
}

#[tokio::test]
async fn absolute_manifest() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&args(&["--manifest-path=/Cargo.toml"]), &command())
        .await
        .unwrap();
    assert!(!d.accepted);
}

#[tokio::test]
async fn windows_manifest() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&args(&["--manifest-path=C:\\Cargo.toml"]), &command())
        .await
        .unwrap();
    assert!(!d.accepted);
}

#[tokio::test]
async fn normalized_dot() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&args(&["--manifest-path=././"]), &command())
        .await
        .unwrap();
    assert!(!d.accepted);
}

#[tokio::test]
async fn null_byte_in_path() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&args(&["--manifest-path=bad\0name"]), &command())
        .await
        .unwrap();
    assert!(!d.accepted);
}

#[tokio::test]
async fn repeated_delimiters_in_path() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&args(&["--manifest-path=.//token/Cargo.toml"]), &command())
        .await
        .unwrap();
    assert!(d.accepted);
}
struct Custom;
#[async_trait]
impl BuildCommandPolicy for Custom {
    async fn evaluate(&self, _: &[String]) -> Result<PolicyDecision> {
        Ok(PolicyDecision::new("custom", vec![], ""))
    }
}

#[tokio::test]
async fn override_only_one_policy() {
    let p = VerificationPolicy {
        command: Arc::new(Custom),
        ..create_default_verification_policy()
    };
    assert_eq!(
        p.command.evaluate(&command()).await.unwrap().policy,
        "custom"
    );
    assert_eq!(
        p.options.evaluate(&[], &command()).await.unwrap().policy,
        DEFAULT_BUILD_OPTION_POLICY_ID
    );
}

#[test]
fn fallback_without_reason() {
    let d = PolicyDecision::new("custom", vec![PolicyCheck::new("denied", false)], "");
    let e = d
        .require(
            BLDV_053,
            "The effective build command was rejected.",
            json!({}),
        )
        .unwrap_err();
    assert_eq!(
        e.details.as_deref(),
        Some("The effective build command was rejected.")
    );
}

#[tokio::test]
async fn explicit_reason_for_rejection() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&args(&["--unsupported"]), &command())
        .await
        .unwrap();
    let e = d
        .require(BLDV_054, "fallback", json!({"reasons":d.reasons}))
        .unwrap_err();
    assert_eq!(e.details.as_deref(), Some(d.reasons[0].as_str()));
}

#[tokio::test]
async fn accepted_requires_nothing_else() {
    let d = DefaultBuildOptionPolicy
        .evaluate(&[], &command())
        .await
        .unwrap();
    d.require(BLDV_054, "fallback", Value::Null).unwrap();
}

#[tokio::test]
async fn official_single_architecture() {
    let d = OfficialStellarImagePolicy::default()
        .evaluate(&official())
        .await
        .unwrap();
    assert!(d.accepted);
    assert_eq!(d.warnings.len(), 2);
    assert_eq!(d.checks.len(), 9);
}
fn attested() -> ContainerImageDetails {
    let mut image = official();
    image.provenance = ContainerImageProvenance {
        present: true,
        parsed: true,
        signature_verified: false,
        predicate_types: args(&["https://slsa.dev/provenance/v1"]),
        subject_digests: vec!["a".repeat(64)],
        source_repositories: args(&["https://github.com/stellar/stellar-cli-docker/"]),
    };
    image.sbom.present = true;
    image
}

#[tokio::test]
async fn unverified_provenance_disclosed() {
    let d = OfficialStellarImagePolicy::default()
        .evaluate(&attested())
        .await
        .unwrap();
    assert!(d.accepted);
    assert_eq!(d.warnings.len(), 1);
    assert!(d.warnings[0].contains("unverified"));
}

#[tokio::test]
async fn caller_supplied_verified_statement() {
    let mut img = attested();
    img.provenance.signature_verified = true;
    img.provenance.subject_digests = vec![img.manifest_digest.clone()];
    let d = OfficialStellarImagePolicy::default()
        .evaluate(&img)
        .await
        .unwrap();
    assert!(d.accepted);
    assert!(d.warnings.is_empty());
}

#[tokio::test]
async fn reject_wrong_manifest() {
    let mut img = official();
    img.manifest_digest = "sha256:bad".into();
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate(&img)
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn reject_image_index() {
    let mut img = official();
    img.resolved_through_index = true;
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate(&img)
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn require_architecture() {
    let mut img = official();
    img.architecture = None;
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate(&img)
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn require_os() {
    let mut img = official();
    img.os = Some(String::new());
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate(&img)
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn reject_shell_entrypoint() {
    let mut img = official();
    img.entrypoint = Some(args(&["sh", "stellar"]));
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate(&img)
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn require_source_workdir() {
    let mut img = official();
    img.working_directory = None;
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate(&img)
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn reject_unparsed_provenance() {
    let mut img = attested();
    img.provenance.parsed = false;
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate(&img)
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn reject_wrong_subject() {
    let mut img = attested();
    img.provenance.subject_digests = vec!["e".repeat(64)];
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate(&img)
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn require_expected_source() {
    let mut img = attested();
    img.provenance.source_repositories = args(&["https://a.test"]);
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate(&img)
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn custom_registry_and_source() {
    let mut img = attested();
    img.registry = "g.test".into();
    img.repository = "maintainer/build".into();
    img.provenance.source_repositories = args(&["https://a.test/Source"]);
    let policy = OfficialStellarImagePolicy {
        registry: img.registry.clone(),
        repository: img.repository.clone(),
        source_repository: "https://a.test/source/".into(),
    };
    assert!(policy.evaluate(&img).await.unwrap().accepted);
}

#[tokio::test]
async fn preflight_denies_wrong_registry() {
    let mut key = official().image_reference();
    key.registry = "elsewhere.example".into();
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate_reference(&key)
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn preflight_denies_wrong_repository() {
    let mut key = official().image_reference();
    key.repository = "someone/build".into();
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate_reference(&key)
            .await
            .unwrap()
            .accepted
    );
}

#[tokio::test]
async fn preflight_requires_pin() {
    let mut key = official().image_reference();
    key.digest = "latest".into();
    assert!(
        !OfficialStellarImagePolicy::default()
            .evaluate_reference(&key)
            .await
            .unwrap()
            .accepted
    );
}
#[test]
fn explicit_local_registry() {
    let reference =
        parse_container_image_reference(&format!("localhost/repo@sha256:{}", "b".repeat(64)))
            .unwrap();
    assert_eq!(reference.registry, "localhost");
    assert_eq!(reference.repository, "repo");
}

#[test]
fn registry_with_port() {
    let reference = parse_container_image_reference(&format!(
        "myregistry:5000/org/repo@sha256:{}",
        "1".repeat(64)
    ))
    .unwrap();
    assert_eq!(reference.registry, "myregistry:5000");
    assert_eq!(reference.repository, "org/repo");
}

#[test]
fn no_registry_path() {
    assert!(
        parse_container_image_reference("short")
            .unwrap_err()
            .is(BLDV_016)
    );
}

#[test]
fn unexpected_user_info_in_registry() {
    assert!(
        parse_container_image_reference(&format!(
            "user@example.org/test@sha256:{}",
            "1".repeat(64)
        ))
        .unwrap_err()
        .is(BLDV_016)
    );
}

#[test]
fn empty_repository() {
    assert!(
        parse_container_image_reference(&format!("docker.io/@sha256:{}", "1".repeat(64)))
            .unwrap_err()
            .is(BLDV_016)
    );
}
