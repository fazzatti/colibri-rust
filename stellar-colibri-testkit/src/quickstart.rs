use crate::{
    Docker, DockerCommand, DockerConnection, NetworkDetails,
    QuickstartError::{Container, Image},
    QuickstartOptions, QuickstartResult, Storage,
    docker::{ContainerInspectInfo, inspect},
    readiness,
};
use crate::{LogLevel, QuickstartError};
use std::sync::Arc;
use stellar_colibri::http::HttpClient;

const INSTANCE: &str = "io.github.fazzatti.quickstart-instance";
const MANAGED: &str = "io.github.fazzatti.stellar-quickstart";
/// Serializable reference to a specific instance created by StellarQuickstart.
///
/// Use this to recover control after a process exits. Docker labels prevent an
/// accidental takeover after name reuse. Anyone who can inspect a container
/// can see its labels, so restrict access to the Docker daemon itself.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ManagedContainer {
    id: String,
    instance: String,
}

enum Tracked {
    Borrowed(String),
    Owned(ManagedContainer),
}

/// Manages the lifetime of one named Docker Quickstart instance.
///
/// Stop preserves a container, destroy removes it. A borrowed instance never
/// removes, restarts or stops its owner's container. Call `destroy` in teardown.
///
/// Start with [QuickstartOptions] to inspect the services and image before
/// creating a container. Normalizing the plan checks the configuration locally.
/// Use `start` for an owned ledger. Arrange cleanup even if the application
/// returns an error. For an in-process ledger, enable the `env` feature.
///
/// ```rust
/// use stellar_colibri_testkit::{QuickstartOptions, QuickstartService};
///
/// fn main() -> Result<(), Box<dyn std::error::Error>> {
///     use QuickstartService::{Core, Rpc};
///     let plan = QuickstartOptions {
///         enabled_services: vec![Core, Rpc, Rpc],
///         ..Default::default()
///     }.normalized()?;
///     assert_eq!(plan.enabled_services, [Core, Rpc]);
///     assert!(!plan.full_container_image_name().is_empty());
///     Ok(())
/// }
/// ```
pub struct StellarQuickstart {
    options: QuickstartOptions,
    docker: Arc<dyn Docker>,
    tracked: Option<Tracked>,
    logs: Option<crate::logs::Follower>,
    http: HttpClient,
    logger: Arc<dyn crate::Logger>,
}

impl StellarQuickstart {
    /// Use the local standalone profile with Core, Horizon and RPC.
    pub fn new() -> QuickstartResult<Self> {
        Self::with_options(QuickstartOptions::default())
    }

    /// Normalize options and select the Docker CLI adapter without starting a container.
    pub fn with_options(options: QuickstartOptions) -> QuickstartResult<Self> {
        let connection = DockerConnection::discover(&options)?;
        Self::with_docker(options, Arc::new(DockerCommand::new(connection)))
    }

    /// Use a caller-owned daemon adapter.
    pub fn with_docker(
        options: QuickstartOptions,
        docker: Arc<dyn Docker>,
    ) -> QuickstartResult<Self> {
        let options = options.normalized()?;
        HttpClient::new()
            .map_err(QuickstartError::from)
            .map(|http| Self {
                options,
                http,
                docker,
                tracked: None,
                logs: None,
                logger: Arc::new(crate::ConsoleLogger),
            })
    }

    /// Inject the transport used for HTTP readiness checks.
    #[must_use]
    pub fn with_readiness_http(mut self, http: HttpClient) -> Self {
        self.http = http;
        self
    }
    /// Route lifecycle messages to an application logger.
    #[must_use]
    pub fn with_logger(mut self, logger: impl crate::Logger + 'static) -> Self {
        self.logger = Arc::new(logger);
        self
    }
    fn log(&self, level: LogLevel, text: &str) {
        if self.options.log_level <= level {
            self.logger.log(level, text);
        }
    }
    /// Borrow the normalized configuration currently used for startup.
    pub fn options(&self) -> &QuickstartOptions {
        &self.options
    }
    /// Return the image repository and tag passed to Docker.
    pub fn full_container_image_name(&self) -> String {
        self.options.full_container_image_name()
    }
    /// Borrow the tracked ID while the container is owned or attached.
    pub fn container_id(&self) -> Option<&str> {
        match self.tracked.as_ref()? {
            Tracked::Borrowed(id) => Some(id),
            Tracked::Owned(handle) => Some(&handle.id),
        }
    }
    /// Persist this reference together with the options for `reopen_managed`.
    /// Borrowers have no ownership handle.
    pub fn owner_handle(&self) -> Option<&ManagedContainer> {
        match &self.tracked {
            Some(Tracked::Owned(handle)) => Some(handle),
            _ => None,
        }
    }

    /// The tracked opaque Docker container ID. No implicit creation.
    pub fn get_container(&self) -> QuickstartResult<&str> {
        self.container_id()
            .ok_or_else(|| Container("Quickstart has not been started".into()))
    }

    /// Read fresh Docker metadata without starting or taking over a container.
    pub async fn inspect_container(&self) -> QuickstartResult<ContainerInspectInfo> {
        inspect(self.docker.as_ref(), self.get_container()?).await
    }

    /// Discover an internal container IP. Use the network configuration for host
    /// requests.
    pub async fn get_container_ip_address(&self) -> QuickstartResult<String> {
        self.inspect_container().await?.ip()
    }

    /// Inspect the current mapped port and derive the enabled service URLs.
    pub async fn get_network_details(&self) -> QuickstartResult<NetworkDetails> {
        let port = self.inspect_container().await?.port()?;
        let base = format!("http://{}:{port}", self.docker.published_host());
        Ok(self.options.network_details(&base))
    }

    /// Discover the actual published endpoints, network passphrase and HTTP policy.
    pub async fn get_network_configuration(&self) -> QuickstartResult<NetworkDetails> {
        self.get_network_details().await
    }

    async fn find(&self) -> QuickstartResult<Option<ContainerInspectInfo>> {
        let name = &self.options.container_name;
        let filter = format!("name=^/{}$", name.replace('.', r"\."));
        let ids = self
            .docker
            .execute(&[
                "container",
                "ls",
                "--all",
                "--no-trunc",
                "--filter",
                &filter,
                "--format",
                "{{.ID}}",
            ])
            .await?;
        if ids.is_empty() {
            return Ok(None);
        }
        let info = inspect(self.docker.as_ref(), &ids).await?;
        if info.name.trim_start_matches('/') != name
            || info.config.image != self.full_container_image_name()
        {
            return Err(Container(format!(
                "container {name} has an unexpected name or image"
            )));
        }
        Ok(Some(info))
    }

    async fn attach(&mut self) -> QuickstartResult<String> {
        let info = self
            .find()
            .await?
            .ok_or_else(|| Container("no matching Quickstart container".into()))?;
        if !info.state.running {
            return Err(Container("Quickstart container is stopped".into()));
        }
        self.check_compatible(&info)?;
        if info.port().is_ok() {
            readiness::wait(self.docker.as_ref(), &info.id, &self.options, &self.http).await?;
        }
        self.follow(&info.id)?;
        self.tracked = Some(Tracked::Borrowed(info.id.clone()));
        Ok(info.id)
    }

    fn check_compatible(&self, info: &ContainerInspectInfo) -> QuickstartResult<()> {
        if !info
            .config
            .cmd
            .as_deref()
            .is_some_and(|args| self.options.compatible(args))
        {
            return Err(Container(
                "existing Quickstart flags differ from requested configuration".into(),
            ));
        }
        Ok(())
    }

    /// Reopen the exact managed container, including when it is stopped.
    ///
    /// This only checks ownership and configuration. It does not start, replace
    /// or probe any services, so even an unhealthy container can be stopped.
    /// Returns `true` if Docker reports it as running.
    pub async fn reopen_managed(&mut self, handle: &ManagedContainer) -> QuickstartResult<bool> {
        if self.options.use_running_ledger || self.tracked.is_some() {
            return Err(Container(
                "reopening requires a fresh manager in owner mode".into(),
            ));
        }
        let info = self
            .find()
            .await?
            .ok_or_else(|| Container("managed Quickstart container is missing".into()))?;
        let label = |key: &str| {
            info.config
                .labels
                .as_ref()
                .and_then(|labels| labels.get(key))
        };
        if info.id != handle.id
            || label(MANAGED).map(String::as_str) != Some("true")
            || label(INSTANCE) != Some(&handle.instance)
        {
            return Err(Container(
                "Quickstart container identity has changed".into(),
            ));
        }
        self.check_compatible(&info)?;
        if info.state.running {
            self.follow(&info.id)?;
        }
        self.tracked = Some(Tracked::Owned(handle.clone()));
        Ok(info.state.running)
    }

    async fn remove(&self, id: &str) -> QuickstartResult<()> {
        self.docker
            .execute(&["container", "rm", "--force", "--volumes", id])
            .await?;
        Ok(())
    }

    async fn clear_named(&self) -> QuickstartResult<()> {
        if let Some(existing) = self.find().await? {
            // Never take over another project's Docker container on a name collision.
            let owned = existing.config.labels.as_ref().and_then(|m| m.get(MANAGED));
            if owned.is_none_or(|s| s != "true") {
                return Err(Container(
                    "refusing to replace an unmanaged container".into(),
                ));
            }
            self.remove(&existing.id).await?;
        }
        Ok(())
    }

    /// Pull the configured tag without starting a container.
    pub async fn pull_container_image(&self) -> QuickstartResult<()> {
        let mut failures = 0;
        self.log(
            LogLevel::Info,
            &format!("Pulling {}", self.full_container_image_name()),
        );
        loop {
            match self.pull_once().await {
                Ok(()) => return Ok(()),
                Err(e) if failures == self.options.pull_retries => return Err(e),
                Err(e) => {
                    failures += 1;
                    self.log(
                        LogLevel::Warn,
                        &format!("Pull attempt {failures} failed, retrying. {e}"),
                    );
                    tokio::time::sleep(std::time::Duration::from_secs(failures.into())).await;
                }
            }
        }
    }

    async fn pull_once(&self) -> QuickstartResult<()> {
        self.docker
            .pull(
                &self.full_container_image_name(),
                self.logger.as_ref(),
                self.options.log_level,
            )
            .await
            .map_err(|e| Image(e.to_string()))?;
        Ok(())
    }

    async fn create(&self) -> QuickstartResult<ManagedContainer> {
        let options = &self.options;
        let label = format!("{MANAGED}=true");
        let instance = hex::encode(stellar_colibri::generate_random_salt());
        let instance_label = format!("{INSTANCE}={instance}");
        let image = options.full_container_image_name();
        let mut args = vec![
            "container",
            "create",
            "--pull",
            "never",
            "--name",
            &options.container_name,
            "--label",
            &label,
            "--label",
            &instance_label,
            "--publish",
        ];
        // Restrict local test services to loopback. Remote daemons publish on their own host.
        args.push(if self.docker.published_host() == "127.0.0.1" {
            "127.0.0.1::8000"
        } else {
            "8000"
        });
        let bind;
        if let Storage::Persistent(path) = &options.storage {
            bind = format!("{}:/opt/stellar", path.display());
            args.extend(["--volume", &bind]);
        }
        args.push(&image);
        let command = options.command();
        args.extend(command.iter().map(String::as_str));
        let id = self.docker.execute(&args).await?;
        if !id.is_empty() {
            return Ok(ManagedContainer { id, instance });
        }
        // A CLI wrapper may suppress stdout. Recover only the container this
        // invocation just created, never another instance with the same name.
        let missing = || Container("Docker did not return a container ID".into());
        let info = inspect(self.docker.as_ref(), &options.container_name)
            .await
            .map_err(|_| missing())?;
        let owner = info
            .config
            .labels
            .as_ref()
            .and_then(|labels| labels.get(INSTANCE));
        if owner != Some(&instance) || info.id.is_empty() {
            return Err(missing());
        }
        Ok(ManagedContainer {
            id: info.id,
            instance,
        })
    }

    fn follow(&mut self, id: &str) -> QuickstartResult<()> {
        if self.options.emit_container_logs {
            self.logs = self.docker.follow(id)?.map(|child| {
                crate::logs::Follower::new(child, self.logger.clone(), self.options.log_level)
            });
        }
        Ok(())
    }
    async fn launch(&mut self, id: &str) -> QuickstartResult<()> {
        self.docker.execute(&["container", "start", id]).await?;
        self.follow(id)?;
        readiness::wait(self.docker.as_ref(), id, &self.options, &self.http).await
    }

    /// Pull and start a fresh instance, or attach if `use_running_ledger` was requested.
    pub async fn start(&mut self) -> QuickstartResult<String> {
        self.start_with_pull(true).await
    }

    /// Require the configured tag to be present in the local Docker image store.
    pub async fn start_without_pull(&mut self) -> QuickstartResult<String> {
        self.start_with_pull(false).await
    }

    async fn start_with_pull(&mut self, pull: bool) -> QuickstartResult<String> {
        if self.options.use_running_ledger {
            return self.attach().await;
        }
        self.destroy().await?;
        self.clear_named().await?;
        if pull {
            self.pull_container_image().await?;
        }
        self.log(
            LogLevel::Info,
            &format!("Starting {}", self.options.container_name),
        );
        let handle = self.create().await?;
        let id = handle.id.clone();
        self.tracked = Some(Tracked::Owned(handle));
        if let Err(primary) = self.launch(&id).await {
            let _ = self.destroy().await;
            return Err(primary);
        }
        self.log(LogLevel::Info, "Stellar services ready");
        Ok(id)
    }

    /// Restart this container in place and wait for all selected services.
    pub async fn restart(&mut self) -> QuickstartResult<()> {
        if self.options.use_running_ledger {
            return Err(Container("attached containers cannot be restarted".into()));
        }
        let id = self.get_container()?.to_owned();
        self.docker.execute(&["container", "restart", &id]).await?;
        self.follow(&id)?;
        readiness::wait(self.docker.as_ref(), &id, &self.options, &self.http).await
    }

    /// Retrieve the original Docker log tail by request. Unlike the live
    /// console stream, raw lines can include the network root seed and database credentials.
    pub async fn logs(&self, lines: usize) -> QuickstartResult<String> {
        self.docker
            .execute(&[
                "container",
                "logs",
                "--tail",
                &lines.to_string(),
                self.get_container()?,
            ])
            .await
    }

    /// Stop without removing the tracked container or persistent storage.
    pub async fn stop(&mut self) -> QuickstartResult<()> {
        if let Some(ManagedContainer { id, .. }) = self.owner_handle() {
            self.docker.execute(&["container", "stop", id]).await?;
            self.logs = None;
        }
        Ok(())
    }

    /// Remove the tracked container and anonymous volumes. Safe to call repeatedly.
    pub async fn destroy(&mut self) -> QuickstartResult<()> {
        if let Some(ManagedContainer { id, .. }) = self.owner_handle() {
            self.remove(id).await?;
            self.logs = None;
            self.tracked = None;
        }
        Ok(())
    }
}
/// Read-only discovery for tests that borrow a network from their harness.
/// A fixture can implement this trait independently of the Docker transport.
#[async_trait::async_trait]
pub trait QuickstartNetwork: Send + Sync {
    /// Require the ID of the currently attached container.
    fn get_container(&self) -> QuickstartResult<&str>;
    /// Discover the internal IP reported by the daemon.
    async fn get_container_ip_address(&self) -> QuickstartResult<String>;
    /// Resolve the active service endpoints and signing identity.
    async fn get_network_details(&self) -> QuickstartResult<NetworkDetails>;
    /// Get the configuration a test should pass to its network client.
    async fn get_network_configuration(&self) -> QuickstartResult<NetworkDetails> {
        self.get_network_details().await
    }
}

#[async_trait::async_trait]
impl QuickstartNetwork for StellarQuickstart {
    fn get_container(&self) -> QuickstartResult<&str> {
        StellarQuickstart::get_container(self)
    }
    async fn get_container_ip_address(&self) -> QuickstartResult<String> {
        StellarQuickstart::get_container_ip_address(self).await
    }
    async fn get_network_details(&self) -> QuickstartResult<NetworkDetails> {
        StellarQuickstart::get_network_details(self).await
    }
}
