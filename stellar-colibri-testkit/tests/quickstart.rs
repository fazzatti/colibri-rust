//! Real Docker workflows. The daemon and a cached Quickstart image are prerequisites.
use stellar_colibri_testkit::*;

#[tokio::test]
#[ignore = "requires Docker and a local Quickstart image"]
async fn starts_attaches_exposes_network_stops_restarts_and_destroys()
-> Result<(), Box<dyn std::error::Error>> {
    let options = QuickstartOptions {
        container_name: format!("colibri-rust-lifecycle-{}", std::process::id()),
        container_image_version: std::env::var("COLIBRI_QUICKSTART_IMAGE")
            .unwrap_or_else(|_| "latest".into()),
        ..Default::default()
    };
    let mut owner = StellarQuickstart::with_options(options.clone())?;
    eprintln!("Starting {}", owner.full_container_image_name());
    let id = owner.start_without_pull().await?;
    let result = async {
        let details = owner.get_network_configuration().await?;
        eprintln!("Ready at {:?}", details.rpc_url);
        let mut attached = StellarQuickstart::with_options(QuickstartOptions {
            use_running_ledger: true,
            ..options
        })?;
        let borrowed = attached.start().await?;
        let observed = attached.get_network_details().await?;
        attached.stop().await?;
        attached.destroy().await?;
        let ip = owner.get_container_ip_address().await?;
        owner.stop().await?;
        owner.restart().await?;
        let restart = owner.get_network_details().await?;
        Ok::<_, QuickstartError>((details, observed, borrowed, ip, restart))
    }
    .await;
    owner.destroy().await?;
    let (d, o, b, ip, r) = result?;
    assert_eq!(d, o);
    assert_eq!(b, id);
    assert_eq!(d.network_passphrase, "Standalone Network ; February 2017");
    assert!(ip.parse::<std::net::IpAddr>().is_ok());
    assert!(d.allow_http);
    assert!(d.rpc_url.unwrap().ends_with("/rpc"));
    assert!(d.friendbot_url.unwrap().ends_with("/friendbot"));
    assert!(d.horizon_url.is_some());
    assert!(r.rpc_url.is_some());
    assert!(owner.container_id().is_none());
    owner.destroy().await?;
    Ok(())
}

#[tokio::test]
#[ignore = "requires a Docker daemon"]
async fn discovers_the_daemon_without_an_injected_client() -> QuickstartResult<()> {
    let connection = DockerConnection::discover(&QuickstartOptions::default())?;
    let command = DockerCommand::new(connection);
    let version = command
        .execute(&["version", "--format", "{{.Server.Version}}"])
        .await?;
    assert!(!version.trim().is_empty());
    Ok(())
}

#[tokio::test]
#[ignore = "requires Docker CLI"]
async fn docker_lookup_reports_a_missing_daemon_socket() -> QuickstartResult<()> {
    let tmp = tempfile::tempdir().unwrap();
    let opts = QuickstartOptions {
        docker_socket_path: Some(tmp.path().join("unavailable.sock")),
        use_running_ledger: true,
        ..Default::default()
    };
    let mut quickstart = StellarQuickstart::with_options(opts)?;
    let failure = quickstart.start().await.unwrap_err();
    assert_eq!(failure.code(), "TTO_QKS_003");
    assert!(quickstart.container_id().is_none());
    Ok(())
}
