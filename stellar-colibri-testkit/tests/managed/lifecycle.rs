use QuickstartError::Container;
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};
use stellar_colibri_testkit::*;

#[derive(Default)]
struct Daemon {
    replies: Mutex<VecDeque<QuickstartResult<String>>>,
    operations: Mutex<Vec<Vec<String>>>,
    host: Option<String>,
}
impl Daemon {
    fn replies(inputs: impl IntoIterator<Item = QuickstartResult<String>>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(inputs.into_iter().collect()),
            ..Default::default()
        })
    }
    fn calls(&self) -> Vec<Vec<String>> {
        self.operations.lock().unwrap().clone()
    }
}
#[async_trait::async_trait]
impl Docker for Daemon {
    fn published_host(&self) -> &str {
        self.host.as_deref().unwrap_or("127.0.0.1")
    }
    async fn execute(&self, args: &[&str]) -> QuickstartResult<String> {
        self.operations
            .lock()
            .unwrap()
            .push(args.iter().copied().map(String::from).collect());
        self.replies
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Err(Container("unexpected command".into())))
            .map(|text| {
                if !text.contains("@instance@") {
                    return text;
                }
                let calls = self.calls();
                let label = calls
                    .iter()
                    .rev()
                    .flatten()
                    .find_map(|arg| arg.strip_prefix("io.github.fazzatti.quickstart-instance="))
                    .unwrap();
                text.replace("@instance@", label)
            })
    }
}
fn ok(s: &str) -> QuickstartResult<String> {
    Ok(s.to_owned())
}
fn failed(msg: &str) -> QuickstartResult<String> {
    Err(Container(msg.into()))
}
fn info() -> Value {
    json!({"Id":"container42","Name":"/colibri-stellar-quickstart",
        "State":{"Running":true,"Status":"running"},
        "Config":{"Image":"stellar/quickstart:latest","Labels":{"io.github.fazzatti.stellar-quickstart":"true"},
                  "Cmd":["--limits","testnet","--enable","rpc,horizon,core","--local"]},
        "NetworkSettings":{"Ports":{},"Networks":{"dev":{"IPAddress":"10.8.0.2"}}}})
}
fn reuse() -> QuickstartOptions {
    QuickstartOptions {
        use_running_ledger: true,
        ..Default::default()
    }
}
#[tokio::test]
async fn refuses_access_before_start() {
    let mut h =
        StellarQuickstart::with_docker(Default::default(), Arc::new(Daemon::default())).unwrap();
    assert_eq!(h.get_container().unwrap_err().code(), "TTO_QKS_003");
    assert!(h.get_network_configuration().await.is_err());
    assert!(h.logs(7).await.is_err());
    h.stop().await.unwrap();
    h.destroy().await.unwrap();
}
#[tokio::test]
async fn named_reuse_accepts_reordered_flags_and_preserves_owner() {
    let d = Daemon::replies([
        ok("container42"),
        ok(&info().to_string()),
        ok(&info().to_string()),
        ok("last line"),
    ]);
    let mut h = StellarQuickstart::with_docker(reuse(), d.clone()).unwrap();
    assert_eq!(h.start().await.unwrap(), "container42");
    assert_eq!(h.get_container_ip_address().await.unwrap(), "10.8.0.2");
    assert_eq!(h.logs(1).await.unwrap(), "last line");
    h.stop().await.unwrap();
    h.destroy().await.unwrap();
    assert!(h.restart().await.is_err());
    assert_eq!(d.calls().len(), 4);
}
#[tokio::test]
async fn attached_configuration_refreshes_port_mapping() {
    let mut i = info();
    i["NetworkSettings"]["Ports"]["8000/tcp"] = json!([{"HostPort":"5432"}]);
    let d = Daemon::replies([
        ok("container42"),
        ok(&info().to_string()),
        ok(&i.to_string()),
    ]);
    let mut h = StellarQuickstart::with_docker(reuse(), d).unwrap();
    h.start().await.unwrap();
    let net = h.get_network_configuration().await.unwrap();
    assert_eq!(net.rpc_url.as_deref(), Some("http://127.0.0.1:5432/rpc"));
}
#[tokio::test]
async fn missing_network_is_an_error() {
    let mut i = info();
    i["NetworkSettings"]["Networks"] = json!({});
    let d = Daemon::replies([
        ok("container42"),
        ok(&info().to_string()),
        ok(&i.to_string()),
    ]);
    let mut h = StellarQuickstart::with_docker(reuse(), d).unwrap();
    h.start().await.unwrap();
    assert!(h.get_container_ip_address().await.is_err());
}
#[tokio::test]
async fn missing_port_is_an_error() {
    let d = Daemon::replies([
        ok("container42"),
        ok(&info().to_string()),
        ok(&info().to_string()),
    ]);
    let mut h = StellarQuickstart::with_docker(reuse(), d).unwrap();
    h.start().await.unwrap();
    assert!(h.get_network_details().await.is_err());
}
#[tokio::test]
async fn malformed_inspection_is_not_a_missing_container() {
    let d = Daemon::replies([ok("container42"), ok("???")]);
    let mut h = StellarQuickstart::with_docker(Default::default(), d.clone()).unwrap();
    assert!(
        h.start()
            .await
            .unwrap_err()
            .to_string()
            .contains("inspection")
    );
    assert_eq!(d.calls().len(), 2);
}
#[tokio::test]
async fn refuses_to_attach_missing_instance() {
    let d = Daemon::replies([ok("")]);
    let mut h = StellarQuickstart::with_docker(reuse(), d.clone()).unwrap();
    assert!(
        h.start()
            .await
            .unwrap_err()
            .to_string()
            .contains("no matching")
    );
    assert_eq!(d.calls().len(), 1);
}
#[tokio::test]
async fn refuses_to_attach_stopped_instance() {
    let mut i = info();
    i["State"]["Running"] = json!(false);
    let d = Daemon::replies([ok("container42"), ok(&i.to_string())]);
    let mut h = StellarQuickstart::with_docker(reuse(), d).unwrap();
    assert!(h.start().await.unwrap_err().to_string().contains("stopped"));
}
#[tokio::test]
async fn requires_the_same_network_for_reuse() {
    let d = Daemon::replies([ok("container42"), ok(&info().to_string())]);
    let mut h = StellarQuickstart::with_docker(
        QuickstartOptions {
            network: NetworkEnv::Testnet,
            ..reuse()
        },
        d,
    )
    .unwrap();
    assert!(
        h.start()
            .await
            .unwrap_err()
            .to_string()
            .contains("flags differ")
    );
}
#[tokio::test]
async fn rejects_incompatible_service_flags() {
    let mut i = info();
    i["Config"]["Cmd"] = json!(["--local", "--limits", "testnet", "--enable", "rpc"]);
    let d = Daemon::replies([ok("container42"), ok(&i.to_string())]);
    let mut h = StellarQuickstart::with_docker(reuse(), d).unwrap();
    assert!(
        h.start()
            .await
            .unwrap_err()
            .to_string()
            .contains("flags differ")
    );
}
#[tokio::test]
async fn rejects_limits_flag_without_value() {
    let mut i = info();
    i["Config"]["Cmd"] = json!(["--testnet", "--enable", "core,horizon,rpc", "--limits"]);
    let d = Daemon::replies([ok("container42"), ok(&i.to_string())]);
    let mut h = StellarQuickstart::with_docker(
        QuickstartOptions {
            network: NetworkEnv::Testnet,
            ..reuse()
        },
        d,
    )
    .unwrap();
    assert!(h.start().await.is_err());
}
#[tokio::test]
async fn refuses_to_delete_a_different_image() {
    let mut i = info();
    i["Config"]["Image"] = json!("not-quickstart");
    let d = Daemon::replies([ok("container42"), ok(&i.to_string())]);
    let mut h = StellarQuickstart::with_docker(Default::default(), d.clone()).unwrap();
    assert!(h.start().await.is_err());
    assert_eq!(d.calls().len(), 2);
}
#[tokio::test]
async fn refuses_an_unmanaged_name_collision() {
    let mut i = info();
    i["Config"]["Labels"] = Value::Null;
    let d = Daemon::replies([ok("container42"), ok(&i.to_string())]);
    let mut h = StellarQuickstart::with_docker(Default::default(), d.clone()).unwrap();
    assert!(
        h.start()
            .await
            .unwrap_err()
            .to_string()
            .contains("unmanaged")
    );
    assert_eq!(d.calls().len(), 2);
}
#[tokio::test]
async fn removes_stale_managed_instance_before_pulling() {
    let d = Daemon::replies([
        ok("container42"),
        ok(&info().to_string()),
        ok(""),
        ok(""),
        failed("invalid bind"),
    ]);
    let mut h = StellarQuickstart::with_docker(Default::default(), d.clone()).unwrap();
    assert!(
        h.start()
            .await
            .unwrap_err()
            .to_string()
            .contains("invalid bind")
    );
    assert_eq!(
        d.calls()[2],
        ["container", "rm", "--force", "--volumes", "container42"]
    );
    assert_eq!(d.calls()[3], ["pull", "stellar/quickstart:latest"]);
}
#[tokio::test]
async fn rejects_missing_create_id_without_starting() {
    let d = Daemon::replies([ok(""), ok(""), failed("not found")]);
    let mut h = StellarQuickstart::with_docker(Default::default(), d.clone()).unwrap();
    assert!(
        h.start_without_pull()
            .await
            .unwrap_err()
            .to_string()
            .contains("ID")
    );
    assert_eq!(d.calls().len(), 3);
    assert_eq!(d.calls()[2][1], "inspect");
}
#[tokio::test]
async fn startup_failure_is_cleaned_up_by_id() {
    let d = Daemon::replies([ok(""), ok("fresh"), failed("startup"), ok("")]);
    let mut h = StellarQuickstart::with_docker(Default::default(), d.clone()).unwrap();
    assert!(
        h.start_without_pull()
            .await
            .unwrap_err()
            .to_string()
            .contains("startup")
    );
    assert!(h.container_id().is_none());
    assert_eq!(
        d.calls()[3],
        ["container", "rm", "--force", "--volumes", "fresh"]
    );
}
#[tokio::test]
async fn preserves_primary_failure_and_tracks_failed_cleanup_for_retry() {
    let d = Daemon::replies([
        ok(""),
        ok("fresh"),
        failed("primary"),
        failed("secondary"),
        ok(""),
    ]);
    let mut h = StellarQuickstart::with_docker(Default::default(), d).unwrap();
    assert!(
        h.start_without_pull()
            .await
            .unwrap_err()
            .to_string()
            .contains("primary")
    );
    assert_eq!(h.container_id(), Some("fresh"));
    h.destroy().await.unwrap();
    assert!(h.container_id().is_none());
}
#[cfg(unix)]
#[tokio::test]
async fn persistent_storage_is_mounted_and_logs_can_be_requested() {
    let mut i = info();
    i["State"] = json!({"Running":false,"Status":"exited"});
    let d = Daemon::replies([ok(""), ok("fresh"), ok(""), ok(&i.to_string()), ok("")]);
    let mut h = StellarQuickstart::with_docker(
        QuickstartOptions {
            storage: Storage::Persistent("/tmp/persist".into()),
            emit_container_logs: true,
            limits: Some(ResourceLimits::Unlimited),
            ..Default::default()
        },
        d.clone(),
    )
    .unwrap();
    assert_eq!(
        h.start_without_pull().await.unwrap_err().code(),
        "TTO_QKS_005"
    );
    assert!(d.calls()[1].contains(&"/tmp/persist:/opt/stellar".into()));
    assert!(d.calls()[1].contains(&"unlimited".into()));
    assert!(h.container_id().is_none());
}
#[tokio::test]
async fn timeout_carries_the_last_daemon_failure() {
    let d = Daemon::replies([
        ok(""),
        ok("fresh"),
        ok(""),
        failed("daemon unavailable"),
        ok(""),
    ]);
    let mut h = StellarQuickstart::with_docker(
        QuickstartOptions {
            timeout: Duration::from_millis(50),
            limits: Some(ResourceLimits::Default),
            ..Default::default()
        },
        d,
    )
    .unwrap();
    let error = h.start_without_pull().await.unwrap_err();
    assert_eq!(error.code(), "TTO_QKS_005");
    assert!(error.to_string().contains("daemon unavailable"));
    assert!(h.container_id().is_none());
}
#[tokio::test]
async fn pull_reports_stable_error_without_creating_a_container() {
    let d = Daemon::replies([ok(""), failed("offline")]);
    let mut h = StellarQuickstart::with_docker(
        QuickstartOptions {
            pull_retries: 0,
            ..Default::default()
        },
        d.clone(),
    )
    .unwrap();
    assert_eq!(h.start().await.unwrap_err().code(), "TTO_QKS_004");
    assert_eq!(d.calls().len(), 2);
}
struct Capture(Arc<Mutex<Vec<LogLevel>>>);
impl Logger for Capture {
    fn log(&self, level: LogLevel, _text: &str) {
        self.0.lock().unwrap().push(level);
    }
}
#[tokio::test]
async fn retries_transient_pull_failure_and_keeps_logger_level() {
    let d = Daemon::replies([failed("offline"), ok("pulled")]);
    let logs = Arc::new(Mutex::new(Vec::new()));
    let h = StellarQuickstart::with_docker(
        QuickstartOptions {
            log_level: LogLevel::Warn,
            ..Default::default()
        },
        d.clone(),
    )
    .unwrap()
    .with_logger(Capture(logs.clone()));
    h.pull_container_image().await.unwrap();
    assert_eq!(d.calls().len(), 2);
    assert_eq!(*logs.lock().unwrap(), [LogLevel::Warn]);
}
fn bare() -> QuickstartOptions {
    QuickstartOptions {
        wait_for_services: false,
        ..Default::default()
    }
}
fn recovered() -> Value {
    let mut i = info();
    i["Config"]["Labels"]["io.github.fazzatti.quickstart-instance"] = json!("@instance@");
    i
}
fn port() -> Value {
    let mut i = info();
    i["NetworkSettings"]["Ports"]["8000/tcp"] = json!([{"HostPort":"4321"}]);
    i
}

#[tokio::test]
async fn repeated_operations_share_driver() {
    let d = Daemon::replies([ok("pull one"), ok("pull two")]);
    let h = StellarQuickstart::with_docker(Default::default(), d.clone()).unwrap();
    h.pull_container_image().await.unwrap();
    h.pull_container_image().await.unwrap();
    assert_eq!(d.calls().len(), 2);
}

#[tokio::test]
async fn creates_named_container_and_publishes_loopback_only() {
    let d = Daemon::replies([
        ok(""),
        ok("pulled"),
        ok("id"),
        ok("started"),
        ok(&port().to_string()),
        ok(&port().to_string()),
        ok(""),
    ]);
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert_eq!(q.start().await.unwrap(), "id");
    let calls = d.calls();
    assert_eq!(calls[1], ["pull", "stellar/quickstart:latest"]);
    assert_eq!(
        &calls[2][..6],
        [
            "container",
            "create",
            "--pull",
            "never",
            "--name",
            "colibri-stellar-quickstart"
        ]
    );
    assert!(calls[2].contains(&"127.0.0.1::8000".into()));
    assert_eq!(
        q.get_network_details().await.unwrap().rpc_url.as_deref(),
        Some("http://127.0.0.1:4321/rpc")
    );
    q.destroy().await.unwrap();
}

#[tokio::test]
async fn futurenet_flags_omit_limits() {
    let d = Daemon::replies([ok(""), ok("id"), ok(""), ok(&port().to_string()), ok("")]);
    let opts = QuickstartOptions {
        network: NetworkEnv::Futurenet,
        enabled_services: vec![QuickstartService::Lab],
        ..bare()
    };
    let mut q = StellarQuickstart::with_docker(opts, d.clone()).unwrap();
    q.start_without_pull().await.unwrap();
    let calls = d.calls();
    assert!(calls[1].ends_with(&["--futurenet".into(), "--enable".into(), "lab".into()]));
    assert!(!calls[1].contains(&"--limits".into()));
    q.destroy().await.unwrap();
}

#[tokio::test]
async fn local_galexie_includes_rpc() {
    let d = Daemon::replies([ok(""), ok("id"), ok(""), ok(&port().to_string()), ok("")]);
    let opts = QuickstartOptions {
        enabled_services: vec![QuickstartService::Rpc, QuickstartService::Galexie],
        ..bare()
    };
    let mut q = StellarQuickstart::with_docker(opts, d.clone()).unwrap();
    q.start_without_pull().await.unwrap();
    assert!(d.calls()[1].contains(&"rpc,galexie".into()));
    q.destroy().await.unwrap();
}

#[tokio::test]
async fn refuses_duplicate_limit_flags() {
    let mut i = info();
    i["Config"]["Cmd"] = json!(["--limits", "testnet", "--limits", "testnet", "--local"]);
    let d = Daemon::replies([ok("id"), ok(&i.to_string())]);
    let mut q = StellarQuickstart::with_docker(reuse(), d).unwrap();
    assert!(q.start().await.is_err());
}

#[tokio::test]
async fn refuses_duplicate_service_flags() {
    let mut i = info();
    i["Config"]["Cmd"] = json!(["--enable", "rpc", "--enable", "rpc", "--local"]);
    let d = Daemon::replies([ok("id"), ok(&i.to_string())]);
    let mut q = StellarQuickstart::with_docker(reuse(), d).unwrap();
    assert!(q.start().await.is_err());
}

#[tokio::test]
async fn refuses_duplicate_network_flags() {
    let mut i = info();
    i["Config"]["Cmd"] = json!(["--local", "--local", "--limits", "testnet"]);
    let d = Daemon::replies([ok("id"), ok(&i.to_string())]);
    let mut q = StellarQuickstart::with_docker(reuse(), d).unwrap();
    assert!(q.start().await.is_err());
}

#[tokio::test]
async fn refuses_missing_network_selection() {
    let mut i = info();
    i["Config"]["Cmd"] = json!(["--limits", "testnet", "--enable", "rpc,horizon,core"]);
    let d = Daemon::replies([ok("id"), ok(&i.to_string())]);
    let mut q = StellarQuickstart::with_docker(reuse(), d).unwrap();
    assert!(q.start().await.is_err());
}

#[tokio::test]
async fn refuses_changed_limits() {
    let mut i = info();
    i["Config"]["Cmd"] = json!([
        "--local",
        "--limits",
        "unlimited",
        "--enable",
        "rpc,horizon,core"
    ]);
    let d = Daemon::replies([ok("id"), ok(&i.to_string())]);
    let mut q = StellarQuickstart::with_docker(reuse(), d).unwrap();
    assert!(q.start().await.is_err());
}

#[tokio::test]
async fn lookup_confirms_exact_name_before_reuse() {
    let mut i = info();
    i["Name"] = json!("/other");
    let d = Daemon::replies([ok("id"), ok(&i.to_string())]);
    let mut q = StellarQuickstart::with_docker(reuse(), d.clone()).unwrap();
    let e = q.start().await.unwrap_err();
    assert!(e.to_string().contains("unexpected name"));
    assert_eq!(d.calls()[0][5], "name=^/colibri-stellar-quickstart$");
}

#[tokio::test]
async fn name_filter_escapes_literal_dots() {
    let d = Daemon::replies([ok("")]);
    let opts = QuickstartOptions {
        container_name: "quick.one".into(),
        ..reuse()
    };
    let mut q = StellarQuickstart::with_docker(opts, d.clone()).unwrap();
    assert!(q.start().await.is_err());
    assert_eq!(d.calls()[0][5], r"name=^/quick\.one$");
}

#[tokio::test]
async fn recreate_starts_by_removing_only_tracked_instance() {
    let d = Daemon::replies([
        ok(""),
        ok("id"),
        ok(""),
        ok(&port().to_string()),
        ok(""),
        ok(""),
        ok("next"),
        ok(""),
        ok(&port().to_string()),
        ok(""),
    ]);
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    q.start_without_pull().await.unwrap();
    assert_eq!(q.start_without_pull().await.unwrap(), "next");
    assert_eq!(
        d.calls()[4],
        ["container", "rm", "--force", "--volumes", "id"]
    );
    q.destroy().await.unwrap();
}

#[tokio::test]
async fn recreate_removes_recovered_id_when_cli_did_not_print_it() {
    let d = Daemon::replies([
        ok(""),
        ok(""),
        ok(&recovered().to_string()),
        ok(""),
        ok(&port().to_string()),
        ok(""),
        ok(""),
        ok("next"),
        ok(""),
        ok(&port().to_string()),
        ok(""),
    ]);
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    q.start_without_pull().await.unwrap();
    assert_eq!(q.start_without_pull().await.unwrap(), "next");
    assert_eq!(
        d.calls()[5],
        ["container", "rm", "--force", "--volumes", "container42"]
    );
    q.destroy().await.unwrap();
}

#[tokio::test]
async fn uses_remote_host_for_services() {
    let mut d = Daemon::replies([
        ok(""),
        ok("id"),
        ok(""),
        ok(&port().to_string()),
        ok(&port().to_string()),
        ok(""),
    ]);
    Arc::get_mut(&mut d).unwrap().host = Some("daemon.test".into());
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    q.start_without_pull().await.unwrap();
    let details = q.get_network_configuration().await.unwrap();
    assert_eq!(
        details.horizon_url.as_deref(),
        Some("http://daemon.test:4321")
    );
    assert!(d.calls()[1].contains(&"8000".into()));
    q.destroy().await.unwrap();
}

#[tokio::test]
async fn suppressed_creation_id_still_cleans_up_on_start_failure() {
    let d = Daemon::replies([
        ok(""),
        ok(""),
        ok(&recovered().to_string()),
        failed("cannot start"),
        ok(""),
    ]);
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert!(
        q.start_without_pull()
            .await
            .unwrap_err()
            .to_string()
            .contains("cannot start")
    );
    assert_eq!(
        d.calls()[4],
        ["container", "rm", "--force", "--volumes", "container42"]
    );
    assert!(q.container_id().is_none());
}

#[tokio::test]
async fn destroys_container_when_cli_suppresses_creation_id() {
    let d = Daemon::replies([
        ok(""),
        ok(""),
        ok(&recovered().to_string()),
        ok(""),
        ok(&port().to_string()),
        ok(""),
    ]);
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert_eq!(q.start_without_pull().await.unwrap(), "container42");
    q.destroy().await.unwrap();
    assert_eq!(
        d.calls()[5],
        ["container", "rm", "--force", "--volumes", "container42"]
    );
}

#[tokio::test]
async fn never_guesses_an_owner_after_empty_create_output() {
    let d = Daemon::replies([ok(""), ok(""), ok(&info().to_string())]);
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert!(q.start_without_pull().await.is_err());
    assert_eq!(d.calls().len(), 3);
}

#[tokio::test]
async fn never_operates_with_blank_inspection_id() {
    let mut i = recovered();
    i["Id"] = json!("");
    let d = Daemon::replies([ok(""), ok(""), ok(&i.to_string())]);
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert!(q.start_without_pull().await.is_err());
    assert!(q.container_id().is_none());
}

#[tokio::test]
async fn removes_managed_stopped_container_without_mounts() {
    let mut i = info();
    i["State"] = json!({"Running":false,"Status":"stopped"});
    let d = Daemon::replies([
        ok("container42"),
        ok(&i.to_string()),
        ok(""),
        ok("fresh"),
        ok(""),
        ok(&port().to_string()),
        ok(""),
    ]);
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    q.start_without_pull().await.unwrap();
    assert_eq!(
        d.calls()[2],
        ["container", "rm", "--force", "--volumes", "container42"]
    );
    q.destroy().await.unwrap();
}

#[tokio::test]
async fn stop_restart_destroy_act_on_same_id() {
    let d = Daemon::replies([
        ok(""),
        ok("id"),
        ok(""),
        ok(&port().to_string()),
        ok(""),
        ok(""),
        ok(&port().to_string()),
        ok(""),
    ]);
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    q.start_without_pull().await.unwrap();
    q.stop().await.unwrap();
    assert_eq!(q.get_container().unwrap(), "id");
    q.restart().await.unwrap();
    q.destroy().await.unwrap();
    assert_eq!(d.calls()[4], ["container", "stop", "id"]);
    assert_eq!(d.calls()[5], ["container", "restart", "id"]);
    assert_eq!(
        d.calls()[7],
        ["container", "rm", "--force", "--volumes", "id"]
    );
    assert!(q.container_id().is_none());
}
#[tokio::test]
async fn handles_daemon_list_failure() {
    let d = Daemon::replies([failed("list")]);
    let mut q = StellarQuickstart::with_docker(reuse(), d).unwrap();
    assert!(q.start().await.unwrap_err().to_string().contains("list"));
}

#[tokio::test]
async fn ip_requires_started_container() {
    let q = StellarQuickstart::with_docker(bare(), Daemon::replies([])).unwrap();
    assert!(q.get_container_ip_address().await.is_err());
}

#[tokio::test]
async fn ip_rejects_failed_inspection() {
    let d = Daemon::replies([ok("id"), ok(&info().to_string()), failed("denied")]);
    let mut q = StellarQuickstart::with_docker(reuse(), d).unwrap();
    q.start().await.unwrap();
    assert!(
        q.get_container_ip_address()
            .await
            .unwrap_err()
            .to_string()
            .contains("denied")
    );
}

#[tokio::test]
async fn details_reject_failed_inspection() {
    let d = Daemon::replies([ok("id"), ok(&info().to_string()), failed("denied")]);
    let mut q = StellarQuickstart::with_docker(reuse(), d).unwrap();
    q.start().await.unwrap();
    assert!(
        q.get_network_details()
            .await
            .unwrap_err()
            .to_string()
            .contains("denied")
    );
}

#[tokio::test]
async fn rejects_malformed_port_number() {
    let mut i = port();
    i["NetworkSettings"]["Ports"]["8000/tcp"][0]["HostPort"] = json!("65536");
    let d = Daemon::replies([ok("id"), ok(&info().to_string()), ok(&i.to_string())]);
    let mut q = StellarQuickstart::with_docker(reuse(), d).unwrap();
    q.start().await.unwrap();
    assert!(q.get_network_details().await.is_err());
}

#[tokio::test]
async fn aborts_replacement_on_removal_failure() {
    let d = Daemon::replies([ok("id"), ok(&info().to_string()), failed("volume busy")]);
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert!(
        q.start_without_pull()
            .await
            .unwrap_err()
            .to_string()
            .contains("volume busy")
    );
    assert_eq!(d.calls().len(), 3);
}

#[tokio::test]
async fn aborts_recreation_on_tracked_removal_failure() {
    let d = Daemon::replies([
        ok(""),
        ok("id"),
        ok(""),
        ok(&port().to_string()),
        failed("denied"),
    ]);
    let mut q = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    q.start_without_pull().await.unwrap();
    assert!(
        q.start_without_pull()
            .await
            .unwrap_err()
            .to_string()
            .contains("denied")
    );
    assert_eq!(q.container_id(), Some("id"));
}

#[tokio::test]
async fn stop_failure_preserves_container() {
    let d = Daemon::replies([
        ok(""),
        ok("id"),
        ok(""),
        ok(&port().to_string()),
        failed("cannot stop"),
    ]);
    let mut q = StellarQuickstart::with_docker(bare(), d).unwrap();
    q.start_without_pull().await.unwrap();
    assert!(
        q.stop()
            .await
            .unwrap_err()
            .to_string()
            .contains("cannot stop")
    );
    assert_eq!(q.container_id(), Some("id"));
}

#[tokio::test]
async fn restart_without_container() {
    let mut q = StellarQuickstart::with_docker(bare(), Daemon::replies([])).unwrap();
    assert!(q.restart().await.is_err());
}

#[tokio::test]
async fn restart_failure_preserves_container() {
    let d = Daemon::replies([
        ok(""),
        ok("id"),
        ok(""),
        ok(&port().to_string()),
        failed("cannot restart"),
    ]);
    let mut q = StellarQuickstart::with_docker(bare(), d).unwrap();
    q.start_without_pull().await.unwrap();
    assert!(
        q.restart()
            .await
            .unwrap_err()
            .to_string()
            .contains("cannot restart")
    );
    assert_eq!(q.container_id(), Some("id"));
}

#[tokio::test]
async fn skip_http_checks_still_requires_running_container() {
    let d = Daemon::replies([ok(""), ok("id"), ok(""), ok(&info().to_string()), ok("")]);
    let mut q = StellarQuickstart::with_docker(bare(), d).unwrap();
    assert_eq!(q.start_without_pull().await.unwrap(), "id");
    q.destroy().await.unwrap();
}

#[tokio::test]
async fn no_services_still_fails_fast_on_exit() {
    let mut i = info();
    i["State"] = json!({"Running":false,"Status":"exited"});
    let d = Daemon::replies([ok(""), ok("id"), ok(""), ok(&i.to_string()), ok("")]);
    let mut q = StellarQuickstart::with_docker(bare(), d).unwrap();
    assert!(
        q.start_without_pull()
            .await
            .unwrap_err()
            .to_string()
            .contains("exited")
    );
}

#[tokio::test]
async fn attach_never_removes_a_container_that_exits() {
    let mut i = port();
    i["State"] = json!({"Running":false,"Status":"exited"});
    let d = Daemon::replies([ok("id"), ok(&port().to_string()), ok(&i.to_string())]);
    let mut q = StellarQuickstart::with_docker(reuse(), d.clone()).unwrap();
    assert!(q.start().await.unwrap_err().to_string().contains("exited"));
    assert!(q.container_id().is_none());
    assert_eq!(d.calls().len(), 3);
}
#[tokio::test]
async fn reuse_published_container_after_readiness_check() {
    let d = Daemon::replies([ok("id"), ok(&port().to_string()), ok(&port().to_string())]);
    let mut q = StellarQuickstart::with_docker(
        QuickstartOptions {
            wait_for_services: false,
            ..reuse()
        },
        d.clone(),
    )
    .unwrap();
    assert_eq!(q.start().await.unwrap(), "container42");
    assert_eq!(
        d.calls()[2],
        [
            "container",
            "inspect",
            "--format",
            "{{json .}}",
            "container42"
        ]
    );
    q.destroy().await.unwrap();
    assert_eq!(d.calls().len(), 3);
}
struct LogDriver {
    daemon: Arc<Daemon>,
    fail: bool,
}
#[async_trait::async_trait]
impl Docker for LogDriver {
    async fn execute(&self, args: &[&str]) -> QuickstartResult<String> {
        self.daemon.execute(args).await
    }
    fn follow(&self, _: &str) -> QuickstartResult<Option<tokio::process::Child>> {
        if self.fail {
            return Err(Container("attach failed".into()));
        }
        Ok(Some(
            tokio::process::Command::new(std::env::current_exe().unwrap())
                .arg("--list")
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .unwrap(),
        ))
    }
}

#[tokio::test]
async fn attachment_failure_cleans_up_fresh_instance() {
    let daemon = Daemon::replies([ok(""), ok("id"), ok(""), ok("")]);
    let d = Arc::new(LogDriver {
        daemon: daemon.clone(),
        fail: true,
    });
    let opts = QuickstartOptions {
        emit_container_logs: true,
        ..bare()
    };
    let mut q = StellarQuickstart::with_docker(opts, d).unwrap();
    let e = q.start_without_pull().await.unwrap_err();
    assert!(e.to_string().contains("attach failed"));
    assert_eq!(
        daemon.calls()[3],
        ["container", "rm", "--force", "--volumes", "id"]
    );
}

#[tokio::test]
async fn driver_can_handle_log_output_directly() {
    let daemon = Daemon::replies([ok(""), ok("id"), ok(""), ok(&info().to_string()), ok("")]);
    let d = Arc::new(LogDriver {
        daemon,
        fail: false,
    });
    let opts = QuickstartOptions {
        emit_container_logs: true,
        ..bare()
    };
    let mut q = StellarQuickstart::with_docker(opts, d).unwrap();
    q.start_without_pull().await.unwrap();
    q.destroy().await.unwrap();
    assert!(q.container_id().is_none())
}
fn saved_handle() -> ManagedContainer {
    serde_json::from_value(json!({"id":"container42","instance":"abc"})).unwrap()
}
fn reopenable() -> Value {
    let mut i = info();
    i["Config"]["Labels"]["io.github.fazzatti.quickstart-instance"] = json!("abc");
    i
}

#[tokio::test]
async fn owner_reference_roundtrips_between_processes() {
    let d = Daemon::replies([
        ok(""),
        ok("container42"),
        ok(""),
        ok(&port().to_string()),
        ok("container42"),
        ok(&recovered().to_string()),
        ok(""),
        ok(""),
    ]);
    let mut first = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    first.start_without_pull().await.unwrap();
    let serialized = serde_json::to_string(first.owner_handle().unwrap()).unwrap();
    drop(first);
    let saved = serde_json::from_str(&serialized).unwrap();
    let mut second = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert!(second.reopen_managed(&saved).await.unwrap());
    assert_eq!(second.owner_handle(), Some(&saved));
    second.stop().await.unwrap();
    second.destroy().await.unwrap();
    assert_eq!(d.calls()[6], ["container", "stop", "container42"]);
    assert_eq!(
        d.calls()[7],
        ["container", "rm", "--force", "--volumes", "container42"]
    );
    assert_eq!(second.owner_handle(), None);
}

#[tokio::test]
async fn stopped_owner_can_resume_in_a_different_process() {
    let mut i = reopenable();
    i["State"] = json!({"Running":false,"Status":"exited"});
    let d = Daemon::replies([
        ok("container42"),
        ok(&i.to_string()),
        ok(""),
        ok(&port().to_string()),
    ]);
    let mut manager = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert!(!manager.reopen_managed(&saved_handle()).await.unwrap());
    assert_eq!(d.calls().len(), 2);
    manager.restart().await.unwrap();
    assert_eq!(d.calls()[2], ["container", "restart", "container42"]);
}

#[tokio::test]
async fn borrower_cannot_issue_an_owner_reference() {
    let d = Daemon::replies([ok("container42"), ok(&reopenable().to_string())]);
    let mut m = StellarQuickstart::with_docker(reuse(), d.clone()).unwrap();
    m.start().await.unwrap();
    assert_eq!(m.owner_handle(), None);
    assert!(m.reopen_managed(&saved_handle()).await.is_err());
    m.destroy().await.unwrap();
    assert_eq!(d.calls().len(), 2);
}

#[tokio::test]
async fn reopened_owner_cannot_be_replaced_in_place() {
    let d = Daemon::replies([ok("container42"), ok(&reopenable().to_string())]);
    let mut m = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    m.reopen_managed(&saved_handle()).await.unwrap();
    assert!(m.reopen_managed(&saved_handle()).await.is_err());
    assert_eq!(m.owner_handle(), Some(&saved_handle()));
    assert_eq!(d.calls().len(), 2);
}

#[tokio::test]
async fn reopening_propagates_daemon_discovery_errors() {
    let d = Daemon::replies([failed("docker unavailable")]);
    let mut m = StellarQuickstart::with_docker(bare(), d).unwrap();
    assert!(
        m.reopen_managed(&saved_handle())
            .await
            .unwrap_err()
            .to_string()
            .contains("docker unavailable")
    );
    assert!(m.container_id().is_none());
}

#[tokio::test]
async fn opening_a_missing_instance_never_creates_one() {
    let d = Daemon::replies([ok("")]);
    let mut m = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert!(
        m.reopen_managed(&saved_handle())
            .await
            .unwrap_err()
            .to_string()
            .contains("missing")
    );
    assert_eq!(d.calls().len(), 1);
    assert!(m.owner_handle().is_none());
}

#[tokio::test]
async fn refuses_to_reopen_a_replacement_with_the_same_name() {
    let mut i = reopenable();
    i["Id"] = json!("newid");
    let d = Daemon::replies([ok("newid"), ok(&i.to_string())]);
    let mut m = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert!(
        m.reopen_managed(&saved_handle())
            .await
            .unwrap_err()
            .to_string()
            .contains("identity")
    );
    m.destroy().await.unwrap();
    assert_eq!(d.calls().len(), 2);
}

#[tokio::test]
async fn reopening_requires_the_managed_label() {
    let mut i = reopenable();
    i["Config"]["Labels"]["io.github.fazzatti.stellar-quickstart"] = json!("false");
    let d = Daemon::replies([ok("container42"), ok(&i.to_string())]);
    let mut m = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert!(m.reopen_managed(&saved_handle()).await.is_err());
    m.stop().await.unwrap();
    assert_eq!(d.calls().len(), 2);
}

#[tokio::test]
async fn reopening_rejects_a_stale_instance_label() {
    let mut i = reopenable();
    i["Config"]["Labels"]["io.github.fazzatti.quickstart-instance"] = json!("different");
    let d = Daemon::replies([ok("container42"), ok(&i.to_string())]);
    let mut m = StellarQuickstart::with_docker(bare(), d.clone()).unwrap();
    assert!(m.reopen_managed(&saved_handle()).await.is_err());
    assert!(m.owner_handle().is_none());
    assert_eq!(d.calls().len(), 2);
}

#[tokio::test]
async fn owner_reopening_checks_the_service_flags() {
    let mut i = reopenable();
    i["Config"]["Cmd"] = json!(["--testnet", "--enable", "rpc"]);
    let d = Daemon::replies([ok("container42"), ok(&i.to_string())]);
    let mut m = StellarQuickstart::with_docker(bare(), d).unwrap();
    assert!(
        m.reopen_managed(&saved_handle())
            .await
            .unwrap_err()
            .to_string()
            .contains("flags differ")
    );
    assert!(m.owner_handle().is_none());
}

#[tokio::test]
async fn log_attachment_error_does_not_claim_a_borrowed_container() {
    let daemon = Daemon::replies([ok("container42"), ok(&info().to_string())]);
    let d = Arc::new(LogDriver {
        daemon: daemon.clone(),
        fail: true,
    });
    let mut m = StellarQuickstart::with_docker(
        QuickstartOptions {
            emit_container_logs: true,
            ..reuse()
        },
        d,
    )
    .unwrap();
    assert!(
        m.start()
            .await
            .unwrap_err()
            .to_string()
            .contains("attach failed")
    );
    assert!(m.container_id().is_none());
    assert_eq!(daemon.calls().len(), 2);
}

#[tokio::test]
async fn reopening_log_failure_leaves_container_in_place() {
    let daemon = Daemon::replies([ok("container42"), ok(&reopenable().to_string())]);
    let d = Arc::new(LogDriver {
        daemon: daemon.clone(),
        fail: true,
    });
    let mut m = StellarQuickstart::with_docker(
        QuickstartOptions {
            emit_container_logs: true,
            ..bare()
        },
        d,
    )
    .unwrap();
    assert!(
        m.reopen_managed(&saved_handle())
            .await
            .unwrap_err()
            .to_string()
            .contains("attach failed")
    );
    assert_eq!(m.owner_handle(), None);
    assert_eq!(daemon.calls().len(), 2);
}

#[tokio::test]
async fn restart_log_failure_preserves_ownership_for_cleanup() {
    let mut i = reopenable();
    i["State"] = json!({"Running":false,"Status":"exited"});
    let daemon = Daemon::replies([ok("container42"), ok(&i.to_string()), ok(""), ok("")]);
    let d = Arc::new(LogDriver {
        daemon: daemon.clone(),
        fail: true,
    });
    let mut m = StellarQuickstart::with_docker(
        QuickstartOptions {
            emit_container_logs: true,
            ..bare()
        },
        d,
    )
    .unwrap();
    assert!(!m.reopen_managed(&saved_handle()).await.unwrap());
    assert!(
        m.restart()
            .await
            .unwrap_err()
            .to_string()
            .contains("attach failed")
    );
    assert_eq!(m.owner_handle(), Some(&saved_handle()));
    m.destroy().await.unwrap();
    assert_eq!(
        daemon.calls()[3],
        ["container", "rm", "--force", "--volumes", "container42"]
    );
}
#[tokio::test]
async fn reading_container_metadata_does_not_start_a_network() {
    let daemon = Arc::new(Daemon::default());
    let harness = StellarQuickstart::with_docker(Default::default(), daemon.clone()).unwrap();
    assert_eq!(
        harness.inspect_container().await.unwrap_err().code(),
        "TTO_QKS_003"
    );
    assert!(daemon.calls().is_empty());
}

#[tokio::test]
async fn inspection_reports_the_running_instance_and_published_port() {
    let daemon = Daemon::replies([
        ok("container42"),
        ok(&info().to_string()),
        ok(&port().to_string()),
    ]);
    let mut harness = StellarQuickstart::with_docker(reuse(), daemon).unwrap();
    harness.start().await.unwrap();
    let state: ContainerInspectInfo = harness.inspect_container().await.unwrap();
    assert!(state.state.running);
    assert_eq!(state.state.status, "running");
    assert_eq!(state.config.image, "stellar/quickstart:latest");
    assert_eq!(state.port().unwrap(), 4321);
    assert_eq!(state.id, "container42");
}

#[tokio::test]
async fn a_borrowing_suite_can_discover_the_container_by_trait() {
    let daemon = Daemon::replies([
        ok("container42"),
        ok(&info().to_string()),
        ok(&info().to_string()),
    ]);
    let mut harness = StellarQuickstart::with_docker(reuse(), daemon).unwrap();
    harness.start().await.unwrap();
    let fixture: &dyn QuickstartNetwork = &harness;
    assert_eq!(fixture.get_container().unwrap(), "container42");
    assert_eq!(
        fixture.get_container_ip_address().await.unwrap(),
        "10.8.0.2"
    );
}

#[tokio::test]
async fn a_borrowing_suite_can_request_the_current_client_configuration() {
    let daemon = Daemon::replies([
        ok("container42"),
        ok(&info().to_string()),
        ok(&port().to_string()),
    ]);
    let mut harness = StellarQuickstart::with_docker(reuse(), daemon).unwrap();
    harness.start().await.unwrap();
    let fixture: &dyn QuickstartNetwork = &harness;
    let config = fixture.get_network_configuration().await.unwrap();
    assert_eq!(config.rpc_url.as_deref(), Some("http://127.0.0.1:4321/rpc"));
}

#[tokio::test]
async fn stopping_an_unused_owner_never_contacts_docker() {
    let d = Arc::new(Daemon::default());
    let mut owner =
        StellarQuickstart::with_docker(QuickstartOptions::default(), d.clone()).unwrap();
    owner.stop().await.unwrap();
    owner.destroy().await.unwrap();
    assert_eq!(owner.container_id(), None);
    assert!(d.calls().is_empty());
}

#[tokio::test]
async fn destroying_an_unused_borrower_never_contacts_docker() {
    let d = Arc::new(Daemon::default());
    let mut borrower = StellarQuickstart::with_docker(reuse(), d.clone()).unwrap();
    borrower.stop().await.unwrap();
    borrower.destroy().await.unwrap();
    assert!(d.calls().is_empty());
}

#[tokio::test]
async fn image_pull_writes_to_the_supplied_logger() {
    let d = Daemon::replies([ok("complete")]);
    let sink = Arc::new(Mutex::new(Vec::new()));
    let owner = StellarQuickstart::with_docker(
        QuickstartOptions {
            log_level: LogLevel::Info,
            ..Default::default()
        },
        d,
    )
    .unwrap()
    .with_logger(Capture(sink.clone()));
    owner.pull_container_image().await.unwrap();
    assert_eq!(*sink.lock().unwrap(), [LogLevel::Info]);
}
