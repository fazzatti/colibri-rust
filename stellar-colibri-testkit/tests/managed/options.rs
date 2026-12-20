use std::time::Duration;
use stellar_colibri_testkit::{QuickstartService::*, *};

#[test]
fn defaults_to_local_standalone() {
    let options = QuickstartOptions::default().normalized().unwrap();
    assert_eq!(options.container_name, "colibri-stellar-quickstart");
    assert_eq!(
        options.full_container_image_name(),
        "stellar/quickstart:latest"
    );
    assert_eq!(options.network, NetworkEnv::Local);
    assert_eq!(options.enabled_services, [Core, Horizon, Rpc]);
    assert_eq!(options.storage, Storage::Ephemeral);
    assert_eq!(options.limits, Some(ResourceLimits::Testnet));
    assert_eq!(options.timeout, Duration::from_secs(180));
}
#[test]
fn empty_repository_and_container_fall_back_to_defaults() {
    let options = QuickstartOptions {
        container_name: "  ".into(),
        container_image_name: "".into(),
        ..Default::default()
    }
    .normalized()
    .unwrap();
    assert_eq!(options.container_name, "colibri-stellar-quickstart");
    assert_eq!(options.container_image_name, "stellar/quickstart");
}
#[test]
fn accepts_a_pinned_build_and_custom_name() {
    let options = QuickstartOptions {
        container_name: " e2e-1 ".into(),
        container_image_version: " v632-b942.1-testing ".into(),
        ..Default::default()
    }
    .normalized()
    .unwrap();
    assert_eq!(
        options.full_container_image_name(),
        "stellar/quickstart:v632-b942.1-testing"
    );
    assert_eq!(options.container_name, "e2e-1");
}
#[test]
fn rejects_empty_tag() {
    let opts = QuickstartOptions {
        container_image_version: " ".into(),
        ..Default::default()
    };
    assert_eq!(opts.normalized().unwrap_err().code(), "TTO_QKS_001");
}
#[test]
fn rejects_docker_option_as_image() {
    let opts = QuickstartOptions {
        container_image_name: "--flag".into(),
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn rejects_multiple_tokens_as_repository() {
    let opts = QuickstartOptions {
        container_image_name: "test example".into(),
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn rejects_unsafe_name_start() {
    let opts = QuickstartOptions {
        container_name: "--name".into(),
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn rejects_invalid_container_characters() {
    let opts = QuickstartOptions {
        container_name: "x/.*".into(),
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn rejects_image_tag_with_colon() {
    let opts = QuickstartOptions {
        container_image_version: "bad:tag".into(),
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn rejects_excessively_long_tag() {
    let opts = QuickstartOptions {
        container_image_version: "a".repeat(129),
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn rejects_image_tag_starting_with_period() {
    let opts = QuickstartOptions {
        container_image_version: ".hidden".into(),
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn resource_limits_are_local_only() {
    let opts = QuickstartOptions {
        network: NetworkEnv::Futurenet,
        limits: Some(ResourceLimits::Unlimited),
        ..Default::default()
    };
    assert!(opts.normalized().unwrap_err().to_string().contains("local"));
}
#[test]
fn core_only_has_no_http_endpoint() {
    let opts = QuickstartOptions {
        enabled_services: vec![Core],
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn rejects_empty_service_list() {
    let opts = QuickstartOptions {
        enabled_services: vec![],
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn rejects_galexie_without_rpc() {
    let opts = QuickstartOptions {
        enabled_services: vec![Horizon, Galexie],
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn rejects_galexie_on_testnet() {
    let opts = QuickstartOptions {
        network: NetworkEnv::Testnet,
        enabled_services: vec![Rpc, Galexie],
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn refuses_relative_persistent_storage() {
    let opts = QuickstartOptions {
        storage: Storage::Persistent("data".into()),
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn refuses_mount_option_injection() {
    let opts = QuickstartOptions {
        storage: Storage::Persistent("/some:/other".into()),
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn rejects_zero_timeout() {
    let opts = QuickstartOptions {
        timeout: Duration::ZERO,
        ..Default::default()
    };
    assert!(opts.normalized().is_err());
}
#[test]
fn deduplicates_services_stably() {
    let opts = QuickstartOptions {
        enabled_services: vec![Lab, Rpc, Lab, Core],
        ..Default::default()
    }
    .normalized()
    .unwrap();
    assert_eq!(opts.enabled_services, [Lab, Rpc, Core]);
}
#[test]
fn local_rpc_exposes_horizon_and_friendbot_implicitly() {
    let opts = QuickstartOptions {
        enabled_services: vec![Rpc],
        ..Default::default()
    };
    let net = opts.network_details("http://localhost:8000");
    assert_eq!(net.horizon_url.as_deref(), Some("http://localhost:8000"));
    assert_eq!(
        net.friendbot_url.as_deref(),
        Some("http://localhost:8000/friendbot")
    );
    assert_eq!(net.rpc_url.as_deref(), Some("http://localhost:8000/rpc"));
    assert!(net.lab_url.is_none());
}
#[test]
fn local_lab_only_omits_friendbot() {
    let opts = QuickstartOptions {
        enabled_services: vec![Lab],
        ..Default::default()
    };
    let net = opts.network_details("http://localhost:1");
    assert_eq!(net.lab_url.as_deref(), Some("http://localhost:1/lab"));
    assert_eq!(
        net.transactions_explorer_url.as_deref(),
        Some("http://localhost:1/lab/transactions-explorer")
    );
    assert!(net.friendbot_url.is_none());
    assert!(net.horizon_url.is_none());
    assert!(net.rpc_url.is_none());
}
#[test]
fn futurenet_rpc_does_not_expose_horizon() {
    let opts = QuickstartOptions {
        enabled_services: vec![Rpc],
        network: NetworkEnv::Futurenet,
        ..Default::default()
    }
    .normalized()
    .unwrap();
    let net = opts.network_details("http://host:123");
    assert_eq!(
        net.network_passphrase,
        "Test SDF Future Network ; October 2022"
    );
    assert_eq!(
        net.friendbot_url.as_deref(),
        Some("http://host:123/friendbot")
    );
    assert!(net.horizon_url.is_none());
    assert!(opts.limits.is_none());
}
#[test]
fn testnet_lab_exposes_friendbot_but_no_ledger_meta() {
    let opts = QuickstartOptions {
        enabled_services: vec![Lab],
        network: NetworkEnv::Testnet,
        ..Default::default()
    };
    let net = opts.network_details("http://host");
    assert_eq!(net.network_passphrase, "Test SDF Network ; September 2015");
    assert!(net.friendbot_url.is_some());
    assert!(net.ledger_meta_url.is_none());
}
#[test]
fn galexie_exposes_ledger_meta() {
    let opts = QuickstartOptions {
        enabled_services: vec![Rpc, Galexie],
        ..Default::default()
    }
    .normalized()
    .unwrap();
    assert_eq!(
        opts.network_details("http://host")
            .ledger_meta_url
            .as_deref(),
        Some("http://host/ledger-meta")
    );
}

#[test]
fn local_socket_url_resolves_loopback() {
    let c = DockerConnection::parse("unix:///run/docker.sock").unwrap();
    assert_eq!(c.published_host, "127.0.0.1");
    assert_eq!(c.endpoint.as_deref(), Some("unix:///run/docker.sock"));
}
#[test]
fn local_socket_path_becomes_a_unix_url() {
    let c = DockerConnection::parse("/run/docker.sock").unwrap();
    assert_eq!(c.endpoint.as_deref(), Some("unix:///run/docker.sock"));
}
#[test]
fn accepts_windows_named_pipes() {
    let c = DockerConnection::parse("npipe:////./pipe/docker_engine").unwrap();
    assert_eq!(c.published_host, "127.0.0.1");
}
#[test]
fn accepts_remote_docker_host() {
    let c = DockerConnection::parse("tcp://builder:8888").unwrap();
    assert_eq!(c.published_host, "builder");
    assert_eq!(c.endpoint.as_deref(), Some("tcp://builder:8888"));
}
#[test]
fn resolves_tls_and_default_port() {
    let c = DockerConnection::parse("https://builder").unwrap();
    assert!(c.tls);
    assert_eq!(c.endpoint.as_deref(), Some("tcp://builder:2376"));
}
#[test]
fn remote_ipv6_host_keeps_brackets() {
    let c = DockerConnection::parse("http://[2001:db8::1]").unwrap();
    assert_eq!(c.endpoint.as_deref(), Some("tcp://[2001:db8::1]:2375"));
    assert_eq!(c.published_host, "[2001:db8::1]");
}
#[test]
fn wildcard_bind_uses_localhost() {
    let c = DockerConnection::parse("tcp://0.0.0.0:2375").unwrap();
    assert_eq!(c.published_host, "127.0.0.1");
}
#[test]
fn rejects_empty_daemon() {
    assert_eq!(
        DockerConnection::parse("").unwrap_err().code(),
        "TTO_QKS_002"
    );
}
#[test]
fn rejects_unsupported_protocol() {
    assert!(DockerConnection::parse("ssh://host").is_err());
}
#[test]
fn rejects_docker_userinfo() {
    assert!(DockerConnection::parse("https://user@example.org").is_err());
}
#[test]
fn detects_no_available_sockets() {
    let c = DockerConnection::resolve(&Default::default(), None, []).unwrap();
    assert!(c.endpoint.is_none());
}
#[cfg(unix)]
#[test]
fn explicit_socket_overrides_environment() {
    let o = QuickstartOptions {
        docker_socket_path: Some("/tmp/user".into()),
        ..Default::default()
    };
    let c = DockerConnection::resolve(&o, Some("tcp://remote"), []).unwrap();
    assert_eq!(c.endpoint.as_deref(), Some("unix:///tmp/user"));
}
#[test]
fn explicit_host_overrides_docker_host() {
    let o = QuickstartOptions {
        docker_host: Some("https://chosen".into()),
        ..Default::default()
    };
    let c = DockerConnection::resolve(&o, Some("tcp://remote"), []).unwrap();
    assert_eq!(c.published_host, "chosen");
}
#[test]
fn uses_environment_before_socket_candidates() {
    let c =
        DockerConnection::resolve(&Default::default(), Some("tcp://env"), ["/".into()]).unwrap();
    assert_eq!(c.published_host, "env");
}
#[cfg(unix)]
#[test]
fn rejects_conflicting_sockets() {
    let o = QuickstartOptions {
        docker_socket_path: Some("/tmp/user".into()),
        docker_host: Some("unix:///other".into()),
        ..Default::default()
    };
    assert!(DockerConnection::resolve(&o, None, []).is_err());
}
#[test]
fn rejects_relative_socket() {
    let o = QuickstartOptions {
        docker_socket_path: Some("other".into()),
        ..Default::default()
    };
    assert!(DockerConnection::resolve(&o, None, []).is_err());
}
#[cfg(unix)]
#[test]
fn deduplicates_real_socket_paths() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().to_path_buf();
    let c = DockerConnection::resolve(&Default::default(), None, [f.clone(), f]).unwrap();
    assert!(c.endpoint.is_some());
}
#[test]
fn refuses_to_guess_between_two_daemons() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    let c = DockerConnection::resolve(
        &Default::default(),
        None,
        [a.path().into(), b.path().into()],
    );
    assert!(c.is_err());
}
#[test]
fn logger_preserves_trace_level_and_defaults_unknown_levels_to_warn() {
    assert_eq!(LogLevel::from(0), LogLevel::Trace);
    assert_eq!(LogLevel::from("TRACE"), LogLevel::Trace);
    assert_eq!(LogLevel::from(1), LogLevel::from("debug"));
    assert_eq!(LogLevel::from(2), LogLevel::from("info"));
    assert_eq!(LogLevel::from(3), LogLevel::Warn);
    assert_eq!(LogLevel::from(4), LogLevel::from("error"));
    assert_eq!(LogLevel::from(5), LogLevel::from("silent"));
    assert_eq!(LogLevel::from(220), LogLevel::from("unknown"));
}
#[test]
fn serializes_typed_quickstart_errors() {
    let err = QuickstartError::Container("missing".into());
    let value = serde_json::to_value(err).unwrap();
    assert_eq!(value["code"], "TTO_QKS_003");
    assert_eq!(value["domain"], "tools");
    assert!(value["meta"]["cause"].is_null());
}
#[test]
fn readiness_diagnostics_preserve_data_and_cause() {
    let err = QuickstartError::Readiness("timed out".into());
    let cause = std::io::Error::other("offline");
    let v = err.diagnostic(serde_json::json!({"port":8000}), Some(&cause));
    assert_eq!(v["code"], "TTO_QKS_005");
    assert_eq!(v["meta"]["cause"]["message"], "offline");
    assert_eq!(v["meta"]["data"]["port"], 8000);
}
#[test]
fn network_details_build_a_client_configuration() {
    let endpoints = QuickstartOptions::default().network_details("http://127.0.0.1:8765");
    let config = endpoints.network_config();
    assert_eq!(config.passphrase(), endpoints.network_passphrase);
    assert_eq!(
        config.require_rpc_url().unwrap().as_str(),
        "http://127.0.0.1:8765/rpc"
    );
    assert_eq!(config.friendbot_url(), endpoints.friendbot_url.as_deref());
    assert_eq!(config.horizon_url(), endpoints.horizon_url.as_deref());
    assert!(config.allow_http());
}
#[cfg(unix)]
#[test]
fn unix_aliases_are_canonicalized() {
    let d = tempfile::tempdir().unwrap();
    let alias = d.path().join("alias");
    std::os::unix::fs::symlink(d.path(), &alias).unwrap();
    let c = DockerConnection::resolve(&Default::default(), None, [alias, d.path().into()]).unwrap();
    assert_eq!(
        c.endpoint,
        Some(format!(
            "unix://{}",
            d.path().canonicalize().unwrap().display()
        ))
    );
}

#[test]
fn rejects_password_only_daemon_url() {
    assert!(DockerConnection::parse("http://:secret@local").is_err());
}

#[test]
fn rejects_hostless_tcp_endpoint() {
    assert!(DockerConnection::parse("tcp:socket").is_err());
}

#[cfg(unix)]
#[test]
fn rejects_invalid_explicit_socket_url() {
    let opts = QuickstartOptions {
        docker_socket_path: Some("/tmp/user".into()),
        docker_host: Some("unix:bad".into()),
        ..Default::default()
    };
    assert!(DockerConnection::resolve(&opts, None, []).is_err());
}

#[cfg(unix)]
#[test]
fn permits_matching_explicit_socket() {
    let opts = QuickstartOptions {
        docker_socket_path: Some("/tmp/user".into()),
        docker_host: Some("unix:///tmp/user".into()),
        ..Default::default()
    };
    let c = DockerConnection::resolve(&opts, None, []).unwrap();
    assert_eq!(c.endpoint.as_deref(), Some("unix:///tmp/user"));
}

#[cfg(unix)]
#[test]
fn explicit_socket_precedes_remote_host() {
    let opts = QuickstartOptions {
        docker_socket_path: Some("/tmp/user".into()),
        docker_host: Some("tcp://remote".into()),
        ..Default::default()
    };
    let c = DockerConnection::resolve(&opts, None, []).unwrap();
    assert_eq!(c.endpoint.as_deref(), Some("unix:///tmp/user"));
}
#[cfg(unix)]
#[test]
fn rejects_non_utf8_socket() {
    use std::os::unix::ffi::OsStringExt;
    let bad = std::ffi::OsString::from_vec(vec![b'/', 255]);
    let opts = QuickstartOptions {
        docker_socket_path: Some(bad.into()),
        ..Default::default()
    };
    assert!(DockerConnection::resolve(&opts, None, []).is_err());
}

#[test]
fn builds_default_driver() {
    let cli = DockerCommand::default();
    assert_eq!(cli.published_host(), "127.0.0.1");
}

#[test]
fn default_manager_does_not_connect() {
    let q = StellarQuickstart::new().unwrap();
    assert_eq!(q.options().container_name, "colibri-stellar-quickstart");
    assert!(q.container_id().is_none());
}

#[test]
fn custom_container_name() {
    let options = QuickstartOptions {
        docker_host: Some("tcp://daemon".into()),
        container_name: "colibri-e2e".into(),
        ..Default::default()
    };
    let q = StellarQuickstart::with_options(options).unwrap();
    assert_eq!(q.options().container_name, "colibri-e2e");
}

#[test]
fn invalid_explicit_host_precedes_docker_connection() {
    let opts = QuickstartOptions {
        docker_host: Some("".into()),
        ..Default::default()
    };
    assert_eq!(
        StellarQuickstart::with_options(opts).err().unwrap().code(),
        "TTO_QKS_002"
    );
}

#[test]
fn invalid_configuration_fails_before_docker_startup() {
    let opts = QuickstartOptions {
        docker_host: Some("tcp://daemon".into()),
        enabled_services: vec![],
        ..Default::default()
    };
    assert_eq!(
        StellarQuickstart::with_options(opts).err().unwrap().code(),
        "TTO_QKS_001"
    );
}

#[test]
fn preserves_trace_log_level() {
    let opts = QuickstartOptions {
        docker_host: Some("tcp://daemon".into()),
        log_level: LogLevel::from(0),
        ..Default::default()
    };
    assert_eq!(
        StellarQuickstart::with_options(opts)
            .unwrap()
            .options()
            .log_level,
        LogLevel::Trace
    );
}

#[cfg(unix)]
#[test]
fn accepts_persistent_nonlocal_network() {
    let opts = QuickstartOptions {
        network: NetworkEnv::Futurenet,
        storage: Storage::Persistent("/tmp/stellar".into()),
        ..Default::default()
    };
    let o = opts.normalized().unwrap();
    assert_eq!(o.network, NetworkEnv::Futurenet);
    assert_eq!(o.storage, Storage::Persistent("/tmp/stellar".into()));
    assert!(o.limits.is_none());
}

#[test]
fn plain_cause_is_json_safe() {
    let err = QuickstartError::Image("missing image".into());
    let cause = std::io::Error::other("offline");
    let diagnostic = err.diagnostic(
        serde_json::json!({"detail": ["object", "string"]}),
        Some(&cause),
    );
    assert_eq!(
        diagnostic["meta"]["cause"],
        serde_json::json!({"name":"Error","message":"offline"})
    );
    assert_eq!(diagnostic["meta"]["data"]["detail"][1], "string");
}

#[test]
fn exposes_quickstart_diagnostics() {
    assert_eq!(
        QUICKSTART_ERRORS.map(|e| e.code),
        [
            "TTO_QKS_001",
            "TTO_QKS_002",
            "TTO_QKS_003",
            "TTO_QKS_004",
            "TTO_QKS_005"
        ]
    );
}

#[test]
fn unknown_log_label_defaults_to_warn() {
    assert_eq!(LogLevel::from("custom"), LogLevel::Warn);
}

#[test]
fn unknown_numeric_log_level_defaults_to_warn() {
    assert_eq!(LogLevel::from(100), LogLevel::Warn);
}

#[test]
fn trace_name_is_case_insensitive() {
    assert_eq!(LogLevel::from("Trace"), LogLevel::Trace);
}
#[test]
fn public_default_services_match_the_three_processes_a_network_starts() {
    assert_eq!(DEFAULT_ENABLED_SERVICES, [Core, Horizon, Rpc]);
    assert_eq!(
        QuickstartOptions::default().enabled_services,
        DEFAULT_ENABLED_SERVICES
    );
}

#[test]
fn invalid_configuration_identifies_the_rule_and_the_failed_option() {
    let err = QuickstartError::InvalidConfiguration("Invalid network option.".into());
    let fields =
        serde_json::json!({"option":"network","value":"testnet","supportedValues":["local"]});
    let mut report = err.report(fields.clone(), None);
    report.details = Some("Only local ledgers are supported.".into());
    assert_eq!(report.code, "TTO_QKS_001");
    assert_eq!(report.domain, "tools");
    assert_eq!(report.source, "@colibri/test-tooling/quickstart");
    assert_eq!(report.name, "QuickstartError TTO_QKS_001");
    assert_eq!(report.message, "Invalid network option.");
    assert_eq!(
        report.meta.unwrap(),
        serde_json::json!({"data":fields,"cause":null})
    );
}

#[test]
fn guidance_is_preserved_when_serializing_a_report() {
    let mut report = QuickstartError::InvalidConfiguration("Invalid network option.".into())
        .report(serde_json::json!({"option":"network"}), None);
    report.details = Some("Only local ledgers are supported.".into());
    report.diagnostic = Some(stellar_colibri::error::Diagnostic {
        root_cause: "Unsupported network profile.".into(),
        suggestion: "Use the local quickstart network.".into(),
        materials: vec!["https://example.com/quickstart".into()],
    });
    let encoded = serde_json::to_vec(&report).unwrap();
    let wire: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(wire["details"], "Only local ledgers are supported.");
    assert_eq!(
        wire["diagnostic"]["rootCause"],
        "Unsupported network profile."
    );
    assert_eq!(
        wire["diagnostic"]["suggestion"],
        "Use the local quickstart network."
    );
    assert_eq!(
        wire["diagnostic"]["materials"][0],
        "https://example.com/quickstart"
    );
    assert_eq!(wire["meta"]["data"]["option"], "network");
}

#[test]
fn serializes_docker_cause_without_private_trace_details() {
    let err = QuickstartError::DockerConfiguration("Docker config failed.".into());
    let cause = std::io::Error::other("boom");
    let value = err.diagnostic(serde_json::json!({}), Some(&cause));
    let encoded = serde_json::to_string(&value).unwrap();
    let decoded: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(
        decoded["meta"]["cause"],
        serde_json::json!({"name":"Error","message":"boom"})
    );
    assert_eq!(decoded["code"], "TTO_QKS_002");
}

#[test]
fn readiness_diagnostic_without_payload_uses_empty_object() {
    let err = QuickstartError::Readiness("Still waiting.".into());
    let value = serde_json::to_value(err).unwrap();
    assert_eq!(value["meta"]["data"], serde_json::json!({}));
}
