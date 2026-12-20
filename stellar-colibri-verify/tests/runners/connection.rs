use super::*;

#[cfg(unix)]
#[test]
fn explicit_settings_take_precedence() {
    let options = DockerConnectionConfig {
        docker_socket_path: Some("/tmp/docker-fixture.sock".into()),
        docker_host: Some("tcp://daemon.test:2375".into()),
    };
    let out = resolve_docker_options(&options, Some("bad host"), &[]).unwrap();
    assert_eq!(
        out.endpoint.as_deref(),
        Some("unix:///tmp/docker-fixture.sock")
    );
}

#[test]
fn supports_unix_host() {
    assert_eq!(
        resolve_docker_options(&Default::default(), Some("unix:///tmp/local.sock"), &[])
            .unwrap()
            .endpoint
            .as_deref(),
        Some("unix:///tmp/local.sock")
    );
}

#[test]
fn supports_absolute_socket() {
    assert_eq!(
        resolve_docker_options(&Default::default(), Some("/tmp/local.sock"), &[])
            .unwrap()
            .endpoint
            .as_deref(),
        Some("unix:///tmp/local.sock")
    );
}

#[test]
fn supports_named_pipe() {
    assert_eq!(
        resolve_docker_options(
            &Default::default(),
            Some("npipe:////./pipe/docker_engine"),
            &[]
        )
        .unwrap()
        .endpoint
        .as_deref(),
        Some("npipe:////./pipe/docker_engine")
    );
}

#[test]
fn supports_remote_tcp() {
    let config = DockerConnectionConfig {
        docker_host: Some("tcp://example.org:4500".into()),
        ..Default::default()
    };
    let conn = resolve_docker_options(&config, None, &[]).unwrap();
    assert_eq!(conn.endpoint.as_deref(), Some("tcp://example.org:4500"));
}

#[test]
fn supports_remote_http() {
    assert_eq!(
        resolve_docker_options(&Default::default(), Some("http://docker.example"), &[])
            .unwrap()
            .endpoint
            .as_deref(),
        Some("tcp://docker.example:2375")
    );
}

#[test]
fn enables_tls_for_https() {
    let out =
        resolve_docker_options(&Default::default(), Some("https://example.org"), &[]).unwrap();
    assert!(out.tls);
    assert_eq!(out.endpoint.as_deref(), Some("tcp://example.org:2376"));
}

#[test]
fn rejects_empty_host() {
    assert!(
        resolve_docker_options(&Default::default(), Some(" "), &[])
            .unwrap_err()
            .is(BLDV_020)
    );
}

#[test]
fn rejects_empty_configured_socket() {
    let config = DockerConnectionConfig {
        docker_socket_path: Some(PathBuf::new()),
        ..Default::default()
    };
    assert!(
        resolve_docker_options(&config, None, &[])
            .unwrap_err()
            .is(BLDV_020)
    );
}

#[cfg(unix)]
#[test]
fn rejects_conflicting_socket_paths() {
    let config = DockerConnectionConfig {
        docker_socket_path: Some("/var/one.sock".into()),
        docker_host: Some("unix:///var/two.sock".into()),
    };
    assert!(
        resolve_docker_options(&config, None, &[])
            .unwrap_err()
            .is(BLDV_020)
    );
}

#[test]
fn rejects_unknown_daemon_scheme() {
    let options = DockerBuildRunnerConfig {
        connection: DockerConnectionConfig {
            docker_host: Some("file:///tmp/socket".into()),
            ..Default::default()
        },
        ..Default::default()
    };
    assert!(DockerBuildRunner::new(options).err().unwrap().is(BLDV_020));
}

#[test]
fn rejects_malformed_configured_host() {
    assert!(
        resolve_docker_options(&Default::default(), Some("not valid"), &[])
            .unwrap_err()
            .is(BLDV_020)
    );
}

#[test]
fn no_detected_sockets_uses_default_context() {
    let tmp = tempdir().unwrap();
    assert_eq!(
        detect_docker_options(&[tmp.path().join("absent")]).unwrap(),
        DockerConnection::default()
    );
}

#[cfg(unix)]
#[test]
fn one_detected_socket_is_canonicalized() {
    let tmp = tempdir().unwrap();
    let single = tmp.path().join("one");
    std::fs::write(&single, []).unwrap();
    let found = detect_docker_options(&[single]).unwrap();
    assert!(found.endpoint.unwrap().ends_with("/one"));
}

#[cfg(unix)]
#[test]
fn duplicate_paths_resolve_to_one_socket() {
    let tmp = tempdir().unwrap();
    let single = tmp.path().join("one");
    std::fs::write(&single, []).unwrap();
    let found = detect_docker_options(&[single.clone(), single]).unwrap();
    assert!(found.endpoint.unwrap().ends_with("/one"));
}

#[test]
fn rejects_multiple_distinct_sockets() {
    let tmp = tempdir().unwrap();
    let first = tmp.path().join("one");
    let second = tmp.path().join("two");
    std::fs::write(&first, []).unwrap();
    std::fs::write(&second, []).unwrap();
    assert!(
        detect_docker_options(&[first, second])
            .unwrap_err()
            .is(BLDV_020)
    );
}

#[test]
fn runner_construction_does_not_contact_docker() {
    let options = DockerBuildRunnerConfig {
        connection: DockerConnectionConfig {
            docker_host: Some("unix:///nonexistent-fixture.sock".into()),
            ..Default::default()
        },
        ..Default::default()
    };
    DockerBuildRunner::new(options).unwrap();
}
