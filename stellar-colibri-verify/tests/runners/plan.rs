use super::*;

#[test]
fn preserves_argv_with_spaces_without_shell_parsing() {
    let mut input = plan(Path::new("."));
    input
        .arguments
        .extend(["--meta".into(), "name=two words".into()]);
    let args = build_docker_command(&input).unwrap();
    assert_eq!(
        args,
        [
            "contract",
            "build",
            "--package=hello",
            "--meta",
            "name=two words"
        ]
    );
    let command = build_container_arguments(&input, "prefix").unwrap();
    assert_eq!(command[command.len() - 5..], args);
    assert_eq!(command[command.len() - 6], reference());
}

#[test]
fn rejects_empty_command() {
    let mut input = plan(Path::new("."));
    input.arguments.clear();
    assert!(build_docker_command(&input).unwrap_err().is(BLDV_088));
}

#[test]
fn rejects_empty_argument() {
    let mut input = plan(Path::new("."));
    input.arguments.push("".into());
    assert!(build_docker_command(&input).unwrap_err().is(BLDV_088));
}

#[test]
fn rejects_nul_in_argv() {
    let mut input = plan(Path::new("."));
    input.arguments.push("a\0b".into());
    assert!(build_docker_command(&input).unwrap_err().is(BLDV_088));
}

#[test]
fn posix_owner() {
    assert_eq!(
        get_docker_user_from_source_owner(Some(1001), Some(1002)).unwrap(),
        "1001:1002"
    );
}

#[test]
fn absent_uid_uses_image_default() {
    assert!(get_docker_user_from_source_owner(None, Some(1002)).is_none());
}

#[test]
fn absent_gid_uses_image_default() {
    assert!(get_docker_user_from_source_owner(Some(501), None).is_none());
}

#[tokio::test]
async fn rejects_empty_source_path_before_daemon_contact() {
    let engine = Arc::new(Engine::default());
    let error = engine.runner().run(&plan(Path::new(""))).await.unwrap_err();
    assert!(error.is(BLDV_088));
    assert!(engine.calls().is_empty());
}

#[tokio::test]
async fn rejects_missing_image_toolchain() {
    let engine = Arc::new(Engine::default());
    let mut input = plan(Path::new("."));
    input.rustup_toolchain.clear();
    assert!(engine.runner().run(&input).await.unwrap_err().is(BLDV_088));
    assert!(engine.calls().is_empty());
}

#[tokio::test]
async fn rejects_unapproved_image_identifier() {
    let mut input = plan(Path::new("."));
    input.image.reference = "docker.io/wrong".into();
    let error = Arc::new(Engine::default())
        .runner()
        .run(&input)
        .await
        .unwrap_err();
    assert!(error.is(BLDV_088));
}

#[tokio::test]
async fn rejects_redirected_manifest_digest() {
    let mut input = plan(Path::new("."));
    input.image.requested_digest = "other".into();
    assert!(
        Arc::new(Engine::default())
            .runner()
            .run(&input)
            .await
            .unwrap_err()
            .is(BLDV_088)
    );
}

#[tokio::test]
async fn rejects_unpinned_image() {
    let mut input = plan(Path::new("."));
    input.image.requested_digest = "invalid".into();
    input.image.manifest_digest = "invalid".into();
    input.image.reference = "docker.io/stellar/stellar-cli@invalid".into();
    assert!(
        Arc::new(Engine::default())
            .runner()
            .run(&input)
            .await
            .unwrap_err()
            .is(BLDV_088)
    );
}

#[tokio::test]
async fn rejects_image_with_leading_hyphen() {
    let mut input = plan(Path::new("."));
    input.image.registry = "-docker.io".into();
    input.image.reference = format!("-{}", reference());
    assert!(
        Arc::new(Engine::default())
            .runner()
            .run(&input)
            .await
            .unwrap_err()
            .is(BLDV_088)
    );
}

#[tokio::test]
async fn rejects_unbounded_pid_limit() {
    let mut input = plan(Path::new("."));
    input.limits.pids = 0;
    assert!(
        Arc::new(Engine::default())
            .runner()
            .run(&input)
            .await
            .unwrap_err()
            .is(BLDV_088)
    );
}

#[tokio::test]
async fn refuses_invalid_command_before_docker() {
    let engine = Arc::new(Engine::default());
    let mut input = plan(Path::new("."));
    input.arguments.clear();
    assert!(engine.runner().run(&input).await.unwrap_err().is(BLDV_088));
    assert!(engine.calls().is_empty());
}

#[tokio::test]
async fn refuses_missing_workspace() {
    let tmp = tempdir().unwrap();
    let engine = Arc::new(Engine::default());
    let input = plan(&tmp.path().join("missing"));
    assert!(engine.runner().run(&input).await.unwrap_err().is(BLDV_098));
    assert!(engine.calls().is_empty());
}

#[tokio::test]
async fn refuses_regular_file_as_mount() {
    let root = tempdir().unwrap();
    let file = root.path().join("file");
    std::fs::write(&file, []).unwrap();
    assert!(
        Arc::new(Engine::default())
            .runner()
            .run(&plan(&file))
            .await
            .unwrap_err()
            .is(BLDV_098)
    );
}

#[test]
fn refuses_ambiguous_mount_path() {
    let root = tempfile::Builder::new().prefix("comma,").tempdir().unwrap();
    assert!(
        build_container_arguments(&plan(root.path()), "name")
            .unwrap_err()
            .is(BLDV_098)
    );
}

#[tokio::test]
async fn exact_image_network_isolation_and_resource_bounds() {
    let tmp = tempdir().unwrap();
    let engine = Arc::new(Engine::default());
    let result = engine.runner().run(&plan(tmp.path())).await.unwrap();
    assert_eq!(engine.calls(), ["version", "pull", "image", "create", "rm"]);
    let calls = engine.calls.lock().unwrap();
    let args = &calls[3];
    assert!(args.contains(&"--network=none".into()));
    assert!(args.contains(&"--read-only".into()));
    assert!(args.contains(&"--security-opt=no-new-privileges".into()));
    assert!(args.contains(&"--cap-drop=ALL".into()));
    assert!(!args.contains(&"--privileged".into()));
    assert!(args.contains(&"--pids-limit=512".into()));
    assert!(args.contains(&"--cpus=2".into()));
    assert!(args.contains(&"--memory=4294967296".into()));
    assert!(args.contains(&"--env=RUSTUP_TOOLCHAIN=1.95.0".into()));
    assert!(args.contains(&"--env=CARGO_HOME=/cargo".into()));
    assert!(args.contains(&"--env=HOME=/tmp".into()));
    assert!(args.contains(&"--log-driver=none".into()));
    assert!(args.contains(&"--platform=linux/amd64".into()));
    assert!(
        args.iter()
            .any(|v| v.starts_with("--tmpfs=/cargo:rw,nosuid,nodev"))
    );
    assert!(
        args.iter()
            .any(|v| v.starts_with("--tmpfs=/tmp:rw,nosuid,nodev"))
    );
    assert_eq!(args.iter().filter(|v| v.starts_with("--mount=")).count(), 1);
    assert!(args.contains(&format!(
        "--mount=type=bind,source={},target=/source",
        tmp.path().canonicalize().unwrap().display()
    )));
    #[cfg(unix)]
    assert!(args.iter().any(|v| v.starts_with("--user=")));
    assert_eq!(calls[4], ["rm", "--force", &id()]);
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.runtime_image_digest, digest());
    assert_eq!(result.runner.name, "colibri-docker");
    assert!(result.capabilities.memory_limit);
    assert!(!result.capabilities.hard_disk_limit);
    assert_eq!(result.stdout, "compiler output");
    assert_eq!(result.stderr, "diagnostic");
}

#[tokio::test]
async fn network_must_be_enabled_explicitly() {
    let tmp = tempdir().unwrap();
    let mut input = plan(tmp.path());
    input.allow_network = true;
    let engine = Arc::new(Engine::default());
    engine.runner().run(&input).await.unwrap();
    assert!(engine.calls.lock().unwrap()[3].contains(&"--network=bridge".into()));
}

#[tokio::test]
async fn cached_runner_still_inspects_the_approved_digest() {
    let tmp = tempdir().unwrap();
    let engine = Arc::new(Engine::default());
    let runner = DockerBuildRunner::from_docker_client(
        DockerBuildRunnerConfig {
            pull: PullPolicy::Cached,
            ..Default::default()
        },
        engine.clone(),
    )
    .unwrap();
    runner.run(&plan(tmp.path())).await.unwrap();
    assert_eq!(engine.calls(), ["version", "image", "create", "rm"]);
}

#[tokio::test]
async fn prefixes_are_only_a_part_of_unique_container_names() {
    let tmp = tempdir().unwrap();
    let engine = Arc::new(Engine::default());
    let runner = DockerBuildRunner::from_docker_client(
        DockerBuildRunnerConfig {
            container_name_prefix: Some(" check.me_1 ".into()),
            ..Default::default()
        },
        engine.clone(),
    )
    .unwrap();
    runner.run(&plan(tmp.path())).await.unwrap();
    runner.run(&plan(tmp.path())).await.unwrap();
    let calls = engine.calls.lock().unwrap();
    assert!(calls[3][1].starts_with("--name=check.me_1-"));
    assert_ne!(calls[3][1], calls[8][1]);
}

#[test]
fn rejects_empty_prefix() {
    let config = DockerBuildRunnerConfig {
        container_name_prefix: Some("  ".into()),
        ..Default::default()
    };
    assert!(
        DockerBuildRunner::from_docker_client(config, Arc::new(Engine::default()))
            .err()
            .unwrap()
            .is(BLDV_132)
    );
}

#[test]
fn rejects_invalid_docker_prefix() {
    let config = DockerBuildRunnerConfig {
        container_name_prefix: Some("bad/prefix".into()),
        ..Default::default()
    };
    assert!(
        DockerBuildRunner::from_docker_client(config, Arc::new(Engine::default()))
            .err()
            .unwrap()
            .is(BLDV_132)
    );
}

#[test]
fn omits_platform_when_architecture_unknown() {
    let root = tempdir().unwrap();
    let mut input = plan(root.path());
    input.image.architecture = None;
    let args = build_container_arguments(&input, "check").unwrap();
    assert!(!args.iter().any(|s| s.starts_with("--platform")));
}
