use std::fs;
use stellar_colibri_verify::{codes::*, *};
use tempfile::{TempDir, tempdir};
const RUST: &str = "target/wasm32v1-none/release";
const CUSTOM: &str = "target/wasm32-unknown-unknown/custom";
const LIMITS: BuildVerificationLimits = DEFAULT_BUILD_VERIFICATION_LIMITS;
const FILES: DefaultBuildArtifactCollector = DefaultBuildArtifactCollector;
fn workspace() -> TempDir {
    let root = tempdir().unwrap();
    fs::create_dir_all(root.path().join(RUST).join("deps")).unwrap();
    fs::create_dir_all(root.path().join(CUSTOM)).unwrap();
    root
}
fn recipe(options: &[&str]) -> ContractBuildRecipe {
    ContractBuildRecipe {
        image: "image".into(),
        arguments: vec!["contract".into(), "build".into()],
        options: options.iter().map(|v| v.to_string()).collect(),
        metadata: vec![],
        source_sha256: None,
        source_uri: None,
    }
}

#[tokio::test]
async fn retains_immutable_bytes_for_new_and_changed_outputs_only() {
    let root = workspace();
    let root = root.path();
    let hello = root.join(RUST).join("hello.wasm");
    fs::write(&hello, [1]).unwrap();
    fs::write(root.join(RUST).join("deps/dependency.wasm"), [9]).unwrap();
    fs::write(root.join(RUST).join("readme"), "x").unwrap();
    let before = FILES.snapshot(root, &LIMITS).await.unwrap();
    assert_eq!(before.len(), 1);
    assert_eq!(before[&format!("{RUST}/hello.wasm")], sha256_hex(&[1]));
    fs::write(&hello, [2]).unwrap();
    fs::write(root.join(CUSTOM).join("other.wasm"), [3]).unwrap();
    let candidates = FILES.collect(root, &before, &LIMITS).await.unwrap();
    fs::write(&hello, [4]).unwrap();
    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0].path, format!("{CUSTOM}/other.wasm"));
    assert_eq!(candidates[1].path, format!("{RUST}/hello.wasm"));
    assert_eq!(&*candidates[1].bytes, &[2]);
    assert_eq!(candidates[1].evidence().size, 1);
    assert_eq!(candidates[1].evidence().sha256, sha256_hex(&[2]));
}

#[tokio::test]
async fn ignores_existing_unchanged_wasm() {
    let root = workspace();
    let release = root.path().join(RUST).join("hello.wasm");
    fs::write(&release, [1]).unwrap();
    let before = FILES.snapshot(root.path(), &LIMITS).await.unwrap();
    fs::write(release, [1]).unwrap();
    assert!(
        FILES
            .collect(root.path(), &before, &LIMITS)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn caps_individual_output_size_before_snapshot() {
    let root = workspace();
    fs::write(root.path().join(RUST).join("a.wasm"), [1, 2]).unwrap();
    let limits = BuildVerificationLimits {
        max_artifact_bytes: 1,
        ..LIMITS
    };
    let error = FILES.snapshot(root.path(), &limits).await.unwrap_err();
    assert!(error.is(BLDV_066));
}

#[tokio::test]
async fn caps_combined_output_size_at_collection() {
    let root = workspace();
    fs::write(root.path().join(RUST).join("a.wasm"), [1, 2]).unwrap();
    fs::write(root.path().join(RUST).join("b.wasm"), [3, 4]).unwrap();
    let limits = BuildVerificationLimits {
        max_artifact_bytes: 3,
        ..LIMITS
    };
    let error = FILES
        .collect(root.path(), &Default::default(), &limits)
        .await
        .unwrap_err();
    assert!(error.is(BLDV_066));
    assert_eq!(error.data().unwrap()["path"], "<all-candidates>");
}

#[tokio::test]
async fn snapshot_reports_inaccessible_root() {
    let root = workspace();
    let missing = root.path().join("absent");
    assert!(
        FILES
            .snapshot(&missing, &LIMITS)
            .await
            .unwrap_err()
            .is(BLDV_035)
    );
}

#[tokio::test]
async fn collection_distinguishes_missing_source_root() {
    let root = workspace();
    let missing = root.path().join("absent");
    assert!(
        FILES
            .collect(&missing, &Default::default(), &LIMITS)
            .await
            .unwrap_err()
            .is(BLDV_087)
    );
}
#[cfg(unix)]
#[tokio::test]
async fn snapshot_rejects_dangling_link() {
    let root = workspace();
    std::os::unix::fs::symlink(
        root.path().join("missing"),
        root.path().join(RUST).join("link.wasm"),
    )
    .unwrap();
    assert!(
        FILES
            .snapshot(root.path(), &LIMITS)
            .await
            .unwrap_err()
            .is(BLDV_067)
    );
}
#[cfg(unix)]
#[tokio::test]
async fn collection_rejects_link_to_valid_file() {
    let root = workspace();
    let outside = root.path().join("hidden");
    fs::write(&outside, [1]).unwrap();
    std::os::unix::fs::symlink(outside, root.path().join(RUST).join("link.wasm")).unwrap();
    assert!(
        FILES
            .collect(root.path(), &Default::default(), &LIMITS)
            .await
            .unwrap_err()
            .is(BLDV_067)
    );
}
#[cfg(unix)]
#[tokio::test]
async fn ignores_socket_without_opening_it() {
    let root = workspace();
    let _listener =
        std::os::unix::net::UnixListener::bind(root.path().join("ignored.socket")).unwrap();
    assert!(
        FILES
            .snapshot(root.path(), &LIMITS)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn skips_unrelated_wasm() {
    let root = workspace();
    fs::write(root.path().join("example.wasm"), [2]).unwrap();
    fs::write(root.path().join(RUST).join(".wasm"), [2]).unwrap();
    fs::create_dir_all(root.path().join("target/deps").join(RUST)).unwrap();
    fs::write(
        root.path().join("target/deps").join(RUST).join("x.wasm"),
        [2],
    )
    .unwrap();
    assert!(
        FILES
            .snapshot(root.path(), &LIMITS)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn enforces_path_budget_in_generated_output() {
    let root = workspace();
    let limits = BuildVerificationLimits {
        max_path_length: 5,
        ..LIMITS
    };
    assert!(
        FILES
            .snapshot(root.path(), &limits)
            .await
            .unwrap_err()
            .is(BLDV_067)
    );
}

#[test]
fn rejects_empty_path() {
    assert!(
        assert_safe_artifact_relative_path("")
            .unwrap_err()
            .is(BLDV_067)
    );
}

#[test]
fn rejects_parent_segment() {
    assert!(
        assert_safe_artifact_relative_path("../evil.wasm")
            .unwrap_err()
            .is(BLDV_067)
    );
}

#[test]
fn rejects_nul_in_path() {
    assert!(
        assert_safe_artifact_relative_path("hi\0x")
            .unwrap_err()
            .is(BLDV_067)
    );
}

#[test]
fn rejects_absolute_path() {
    assert!(
        assert_safe_artifact_relative_path("/out.wasm")
            .unwrap_err()
            .is(BLDV_067)
    );
}

#[test]
fn accepts_normalized_relative_path() {
    assert_safe_artifact_relative_path("target/release/contract.wasm").unwrap();
}

#[test]
fn identifies_stat_failure() {
    let root = workspace();
    assert!(
        read_build_artifact_candidate(&root.path().join("absent"), "file.wasm", &LIMITS)
            .unwrap_err()
            .is(BLDV_029)
    );
}

#[test]
fn rejects_direct_directory_read() {
    let root = workspace();
    assert!(
        read_build_artifact_candidate(root.path(), "file.wasm", &LIMITS)
            .unwrap_err()
            .is(BLDV_029)
    );
}

#[test]
fn checks_relative_name_before_read() {
    let root = workspace();
    assert!(
        read_build_artifact_candidate(root.path(), "dir/../file.wasm", &LIMITS)
            .unwrap_err()
            .is(BLDV_067)
    );
}
#[cfg(unix)]
#[test]
fn identifies_read_failure() {
    use std::os::unix::fs::PermissionsExt;
    let root = workspace();
    let path = root.path().join(RUST).join("unreadable.wasm");
    fs::write(&path, [1]).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::File::open(&path).is_err() {
        assert!(
            read_build_artifact_candidate(&path, "unreadable.wasm", &LIMITS)
                .unwrap_err()
                .is(BLDV_029)
        );
    }
}

#[test]
fn selects_package_by_normalized_crate_name() {
    let candidates = [
        BuildArtifactCandidate::new(format!("{RUST}/my_contract.wasm"), vec![1]),
        BuildArtifactCandidate::new(format!("{RUST}/unrelated.wasm"), vec![2]),
    ];
    let selected =
        select_build_artifact_candidate(&candidates, &recipe(&["--package=my-contract"])).unwrap();
    assert_eq!(selected, &candidates[0]);
}

#[test]
fn uses_explicit_profile() {
    let candidates = [
        BuildArtifactCandidate::new(format!("{RUST}/my_contract.wasm"), vec![1]),
        BuildArtifactCandidate::new(format!("{CUSTOM}/my_contract.wasm"), vec![2]),
    ];
    let selected = select_build_artifact_candidate(
        &candidates,
        &recipe(&["--package=my-contract", "--profile=custom"]),
    )
    .unwrap();
    assert_eq!(selected, &candidates[1]);
}

#[test]
fn rejects_missing_matches() {
    assert!(
        select_build_artifact_candidate(&[], &recipe(&[]))
            .unwrap_err()
            .is(BLDV_027)
    );
}

#[test]
fn never_guesses_between_two_matches() {
    let candidates = [
        BuildArtifactCandidate::new(format!("{RUST}/first.wasm"), vec![1]),
        BuildArtifactCandidate::new(format!("{RUST}/second.wasm"), vec![2]),
    ];
    let error = select_build_artifact_candidate(&candidates, &recipe(&[])).unwrap_err();
    assert!(error.is(BLDV_028));
    assert_eq!(error.data().unwrap()["paths"][1], candidates[1].path);
}
