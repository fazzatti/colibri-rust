use crate::{QuickstartError::InvalidConfiguration, QuickstartResult};
use std::{collections::BTreeSet, path::PathBuf, time::Duration};

/// Common moving image tags. Arbitrary pinned tags also work.
pub mod image_tags {
    /// Moving stable Quickstart tag.
    pub const LATEST: &str = "latest";
    /// Moving testing tag.
    pub const TESTING: &str = "testing";
    /// Moving Futurenet tag.
    pub const FUTURENET: &str = "futurenet";
    /// Current nightly build.
    pub const NIGHTLY: &str = "nightly";
    /// Nightly build of the next development line.
    pub const NIGHTLY_NEXT: &str = "nightly-next";
}

/// The network served by Quickstart. Local is the isolated standalone ledger.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub enum NetworkEnv {
    /// Private standalone chain created inside Quickstart.
    #[default]
    Local,
    /// Connect Quickstart to the shared Stellar Testnet.
    Testnet,
    /// Connect Quickstart to the shared Stellar Futurenet.
    Futurenet,
}

impl NetworkEnv {
    /// Exact passphrase used to sign transactions on this network.
    pub fn passphrase(self) -> &'static str {
        match self {
            Self::Local => "Standalone Network ; February 2017",
            Self::Testnet => "Test SDF Network ; September 2015",
            Self::Futurenet => "Test SDF Future Network ; October 2022",
        }
    }
    fn flag(self) -> &'static str {
        match self {
            Self::Local => "--local",
            Self::Testnet => "--testnet",
            Self::Futurenet => "--futurenet",
        }
    }
}

/// Resource profile for a local standalone network.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Default)]
pub enum ResourceLimits {
    /// Use the standalone testnet resource profile.
    #[default]
    Testnet,
    /// Request the image’s default resource profile.
    Default,
    /// Request the relaxed standalone profile for stress tests.
    Unlimited,
}

impl ResourceLimits {
    fn name(self) -> &'static str {
        match self {
            Self::Testnet => "testnet",
            Self::Default => "default",
            Self::Unlimited => "unlimited",
        }
    }
}

/// Quickstart processes exposed by the container.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum QuickstartService {
    /// Stellar Core, the process that closes and applies ledgers.
    Core,
    /// Horizon REST API.
    Horizon,
    /// Stellar RPC service for queries, simulation and submission.
    Rpc,
    /// Browser-based Stellar Lab.
    Lab,
    /// Ledger close metadata export service.
    Galexie,
}

impl QuickstartService {
    /// Service identifier accepted by Quickstart’s `--enable` option.
    pub fn name(self) -> &'static str {
        match self {
            Self::Core => "core",
            Self::Horizon => "horizon",
            Self::Rpc => "rpc",
            Self::Lab => "lab",
            Self::Galexie => "galexie",
        }
    }
}

/// Persistent directories remain on the host after destruction.
#[derive(Default, Debug, Clone, Eq, PartialEq)]
pub enum Storage {
    /// Keep ledger state in disposable container storage.
    #[default]
    Ephemeral,
    /// Mount a persistent host directory that survives container removal.
    Persistent(PathBuf),
}

/// Select a Docker daemon, image and services before the first request.
#[derive(Debug, Clone)]
pub struct QuickstartOptions {
    /// Docker name used for discovery. Choose a unique name for each independent owner.
    pub container_name: String,
    /// Repository name without the image tag.
    pub container_image_name: String,
    /// Version tag to pull and run. Pin a tested version for reproducibility.
    pub container_image_version: String,
    /// Standalone, Testnet or Futurenet.
    pub network: NetworkEnv,
    /// Resource profile for local mode.
    pub limits: Option<ResourceLimits>,
    /// Services Quickstart should enable.
    pub enabled_services: Vec<QuickstartService>,
    /// Disposal policy for the container’s ledger data.
    pub storage: Storage,
    /// Attach only. Stop and destroy will leave this instance alone.
    pub use_running_ledger: bool,
    /// Stream container logs through the configured logger. Disabled by default.
    pub emit_container_logs: bool,
    /// When disabled, wait only for Docker to report a running container.
    pub wait_for_services: bool,
    /// Minimum severity to send to the logger.
    pub log_level: crate::LogLevel,
    /// Additional image pull attempts after the first failure.
    pub pull_retries: u8,
    /// Explicit local Docker socket path.
    pub docker_socket_path: Option<PathBuf>,
    /// Explicit Docker host endpoint for the daemon adapter.
    pub docker_host: Option<String>,
    /// Startup and readiness deadline, three minutes by default.
    pub timeout: Duration,
}

const CONTAINER: &str = "colibri-stellar-quickstart";
const IMAGE: &str = "stellar/quickstart";
use QuickstartService::{Core, Galexie, Horizon, Lab, Rpc};

/// Core, Horizon and RPC are enabled on a default standalone network.
pub const DEFAULT_ENABLED_SERVICES: [QuickstartService; 3] = [Core, Horizon, Rpc];

impl Default for QuickstartOptions {
    fn default() -> Self {
        Self {
            container_name: CONTAINER.into(),
            container_image_name: IMAGE.into(),
            container_image_version: image_tags::LATEST.into(),
            network: NetworkEnv::Local,
            limits: None,
            enabled_services: DEFAULT_ENABLED_SERVICES.to_vec(),
            storage: Storage::Ephemeral,
            use_running_ledger: false,
            emit_container_logs: false,
            wait_for_services: true,
            log_level: crate::LogLevel::Info,
            pull_retries: 2,
            docker_socket_path: None,
            docker_host: None,
            timeout: Duration::from_secs(180),
        }
    }
}

fn fallback(value: &str, default: &str) -> String {
    match value.trim() {
        "" => default,
        v => v,
    }
    .to_owned()
}
fn reject(msg: &str) -> crate::QuickstartError {
    InvalidConfiguration(msg.into())
}

impl QuickstartOptions {
    /// Validate and normalize values without contacting Docker.
    pub fn normalized(mut self) -> QuickstartResult<Self> {
        self.container_name = fallback(&self.container_name, CONTAINER);
        self.container_image_name = fallback(&self.container_image_name, IMAGE);
        self.container_image_version = self.container_image_version.trim().into();
        self.validate_names()?;
        if self.network == NetworkEnv::Local {
            self.limits.get_or_insert(ResourceLimits::Testnet);
        } else if self.limits.is_some() {
            return Err(reject("resource limits require local mode"));
        }
        let mut seen = BTreeSet::new();
        self.enabled_services.retain(|s| seen.insert(*s));
        self.validate_services()?;
        if let Storage::Persistent(path) = &self.storage
            && (!path.is_absolute() || path.to_string_lossy().contains(':'))
        {
            return Err(reject(
                "persistent storage requires an absolute host directory",
            ));
        }
        if self.timeout.is_zero() {
            return Err(reject("readiness timeout must be positive"));
        }
        Ok(self)
    }

    fn validate_names(&self) -> QuickstartResult<()> {
        if !self
            .container_name
            .starts_with(|ch: char| ch.is_ascii_alphanumeric())
            || !self
                .container_name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))
        {
            return Err(reject("invalid container name"));
        }
        let tag = &self.container_image_version;
        if tag.is_empty()
            || tag.len() > 128
            || tag.starts_with(['.', '-'])
            || !tag
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))
        {
            return Err(reject("invalid image tag"));
        }
        let image = &self.container_image_name;
        if image.starts_with('-') || image.contains(char::is_whitespace) {
            return Err(reject("invalid image name"));
        }
        Ok(())
    }

    fn validate_services(&self) -> QuickstartResult<()> {
        let services = &self.enabled_services;
        if !services.iter().any(|s| *s != Core) {
            return Err(reject("enable at least one HTTP service"));
        }
        if services.contains(&Galexie)
            && (self.network != NetworkEnv::Local || !services.contains(&Rpc))
        {
            return Err(reject("Galexie requires local RPC"));
        }
        Ok(())
    }

    /// The repository and tag supplied to Docker.
    pub fn full_container_image_name(&self) -> String {
        format!(
            "{}:{}",
            self.container_image_name, self.container_image_version
        )
    }

    pub(crate) fn command(&self) -> Vec<String> {
        let mut cmd = vec![self.network.flag().to_owned()];
        if let Some(limits) = self.limits {
            cmd.extend(["--limits".into(), limits.name().into()]);
        }
        let enabled = self
            .enabled_services
            .iter()
            .map(|s| s.name())
            .collect::<Vec<_>>();
        cmd.extend(["--enable".into(), enabled.join(",")]);
        cmd
    }

    pub(crate) fn compatible(&self, actual: &[String]) -> bool {
        let mut args = actual.iter().map(String::as_str);
        let (mut network, mut limits, mut services) = (None, None, None);
        while let Some(key) = args.next() {
            match key {
                "--limits" if limits.is_none() => {
                    let Some(value) = args.next() else {
                        return false;
                    };
                    limits = Some(value);
                }
                "--enable" if services.is_none() => services = args.next(),
                s if s == self.network.flag() && network.is_none() => network = Some(s),
                _ => return false,
            }
        }
        let expected: BTreeSet<_> = self.enabled_services.iter().map(|s| s.name()).collect();
        let received: BTreeSet<_> = services
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|x| !x.is_empty())
            .collect();
        network.is_some() && self.limits.map(ResourceLimits::name) == limits && expected == received
    }

    /// Resolve the endpoints guaranteed by this network and service combination.
    pub fn network_details(&self, base: &str) -> NetworkDetails {
        let has = |s| self.enabled_services.contains(&s);
        let local = self.network == NetworkEnv::Local;
        let horizon = has(Horizon) || (local && has(Rpc));
        let lab = has(Lab);
        let friendbot = horizon || (!local && (lab || has(Rpc)));
        NetworkDetails {
            network_passphrase: self.network.passphrase().into(),
            allow_http: true,
            horizon_url: horizon.then(|| base.into()),
            rpc_url: has(Rpc).then(|| format!("{base}/rpc")),
            friendbot_url: friendbot.then(|| format!("{base}/friendbot")),
            lab_url: lab.then(|| format!("{base}/lab")),
            transactions_explorer_url: lab.then(|| format!("{base}/lab/transactions-explorer")),
            ledger_meta_url: (local && has(Galexie)).then(|| format!("{base}/ledger-meta")),
        }
    }
}

/// Connection details from the actual Docker port mapping.
#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkDetails {
    /// Passphrase matching the selected Quickstart network.
    pub network_passphrase: String,
    /// Permission to use the mapped local HTTP endpoints.
    pub allow_http: bool,
    /// Horizon service URL when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horizon_url: Option<String>,
    /// Stellar RPC endpoint for Colibri clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rpc_url: Option<String>,
    /// Account funding endpoint when served by this setup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub friendbot_url: Option<String>,
    /// Lab interface when enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lab_url: Option<String>,
    /// Transaction explorer served by Lab.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions_explorer_url: Option<String>,
    /// Local ledger metadata endpoint when Galexie is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ledger_meta_url: Option<String>,
}
impl From<NetworkDetails> for stellar_colibri::NetworkConfig {
    fn from(value: NetworkDetails) -> Self {
        use stellar_colibri::network::{Endpoints, NetworkConfig};
        NetworkConfig::custom(value.network_passphrase).with_endpoints(Endpoints {
            rpc_url: value.rpc_url,
            horizon_url: value.horizon_url,
            friendbot_url: value.friendbot_url,
            allow_http: Some(value.allow_http),
            ..Default::default()
        })
    }
}
impl NetworkDetails {
    /// Borrow the Docker service URLs to construct a Colibri network.
    pub fn network_config(&self) -> stellar_colibri::NetworkConfig {
        self.clone().into()
    }
}
