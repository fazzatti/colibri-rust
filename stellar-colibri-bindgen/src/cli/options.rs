use super::*;
type Choices = &'static [(&'static str, &'static str)];
pub(super) const SOURCES: Choices = &[
    ("wasm", "Wasm file"),
    ("contract-id", "Contract ID"),
    ("wasm-hash", "Wasm hash"),
];
const NETWORKS: Choices = &[
    ("testnet", "Testnet"),
    ("futurenet", "Futurenet"),
    ("mainnet", "Mainnet"),
    ("custom", "Custom RPC and passphrase"),
];
const OUTPUTS: Choices = &[
    ("files", "Rust module"),
    ("package", "Standalone Cargo package"),
];
pub(super) fn choices(key: &str) -> Choices {
    match key {
        "source" => SOURCES,
        "network" => NETWORKS,
        "output" => OUTPUTS,
        "target" => &[("cargo", "Cargo")],
        _ => &[],
    }
}

/// Exactly one contract source chosen by the CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliSource {
    /// Read Wasm bytes from a local path.
    Wasm(PathBuf),
    /// Load the current executable for a deployment.
    Contract {
        /// RPC endpoint and network identity.
        network: NetworkConfig,
        /// Deployed contract.
        id: ContractId,
    },
    /// Load a particular code version.
    Hash {
        /// RPC endpoint and network identity.
        network: NetworkConfig,
        /// Exact code hash.
        hash: Hash,
    },
}
impl CliSource {
    /// Prepare the local input or network client for loading.
    pub fn load(self) -> Result<BindingSource> {
        match self {
            Self::Wasm(path) => BindingSource::file(&path),
            Self::Contract { network, id } => {
                Client::new(network).map(|client| BindingSource::Contract { client, id })
            }
            Self::Hash { network, hash } => {
                Client::new(network).map(|client| BindingSource::Hash { client, hash })
            }
        }
    }
}
/// Complete generator configuration after flag and prompt validation.
#[derive(Debug, Clone)]
pub struct CliOptions {
    /// Location of the contract specification.
    pub source: CliSource,
    /// Names and layout for the generated Rust code.
    pub generate: GenerateBindingsOptions,
    /// Output path and replacement policy.
    pub write: WriteBindingsOptions,
    /// Include the loaded source snapshot in generated output.
    pub include_provenance: bool,
}

fn validate_combinations(flags: &CliFlags) -> Result<()> {
    if flags.get("package-name").is_some() && flags.get("output") == Some("files") {
        return Err(CBG_001.error("--package-name requires --output package"));
    }
    if flags.get("network-passphrase").is_some()
        && flags.get("network").is_some_and(|s| s != "custom")
    {
        return Err(CBG_001.error("--network-passphrase requires --network custom"));
    }
    Ok(())
}
struct Resolver<'a> {
    flags: CliFlags,
    io: &'a mut dyn CliIo,
    interactive: bool,
}
impl Resolver<'_> {
    fn answer(
        &mut self,
        key: &'static str,
        message: &'static str,
        default: Option<&'static str>,
    ) -> Result<String> {
        if let Some(value) = self.flags.get(key) {
            return Ok(value.to_owned());
        }
        let answer = if self.interactive {
            self.prompt(key, message, default)?
        } else {
            default.map(String::from).ok_or_else(|| {
                CBG_001.error(format!(
                    "Missing --{key}. Use --help to see the required flags."
                ))
            })?
        };
        self.flags.values.insert(key.into(), answer.clone());
        Ok(answer)
    }
    fn prompt(
        &mut self,
        key: &'static str,
        message: &'static str,
        default: Option<&'static str>,
    ) -> Result<String> {
        let mut previous = String::new();
        loop {
            let prompt = Prompt {
                key,
                message,
                choices: choices(key),
                default,
                previous: &previous,
            };
            let answer = self
                .io
                .ask(prompt)?
                .ok_or_else(|| CBG_005.error("Generation cancelled"))?;
            let mut value = answer.trim();
            if value.is_empty() {
                value = default.unwrap_or_default();
            }
            match validate_cli_value(key, value, self.flags.enabled("allow-http")) {
                Ok(()) => return Ok(value.to_owned()),
                Err(e) if e.is(CBG_001) => {
                    self.io.log(&e.message);
                    previous = value.to_owned();
                }
                Err(e) => return Err(e),
            }
        }
    }
    fn network(&mut self) -> Result<NetworkConfig> {
        let name = self.answer("network", "Select the network", None)?;
        validate_combinations(&self.flags)?;
        let base = match name.as_str() {
            "mainnet" => NetworkConfig::mainnet(),
            "testnet" => NetworkConfig::testnet(),
            "futurenet" => NetworkConfig::futurenet(),
            _ => {
                self.answer("rpc-url", "RPC URL", None)?;
                NetworkConfig::custom(self.answer(
                    "network-passphrase",
                    "Network passphrase",
                    None,
                )?)
            }
        };
        Ok(base.with_endpoints(Endpoints {
            rpc_url: self.flags.get("rpc-url").map(String::from),
            allow_http: Some(self.flags.enabled("allow-http")),
            ..Default::default()
        }))
    }
    fn source(&mut self) -> Result<CliSource> {
        let provided = self.flags.sources().next();
        let kind = match provided {
            Some(key) => key.to_string(),
            None => self.answer("source", "Select the contract source", None)?,
        };
        match kind.as_str() {
            "wasm" => self
                .answer("wasm", "Path to the Wasm file", None)
                .map(|s| CliSource::Wasm(s.into())),
            "contract-id" => {
                let s = self.answer("contract-id", "Contract ID", None)?;
                let id = s.parse().expect("validated C-address");
                self.network()
                    .map(|network| CliSource::Contract { network, id })
            }
            _ => {
                let s = self.answer("wasm-hash", "Wasm hash", None)?;
                let hash = keys::parse_hash(&s).expect("validated Wasm hash");
                self.network()
                    .map(|network| CliSource::Hash { network, hash })
            }
        }
    }
    fn resolve(mut self) -> Result<CliOptions> {
        let source = self.source()?;
        let out = self.answer("output", "Select the output", Some("files"))?;
        validate_combinations(&self.flags)?;
        let (output, package_name) = if out == "package" {
            (
                Output::Package,
                Some(self.answer("package-name", "Cargo package name", None)?),
            )
        } else {
            (Output::Files, None)
        };
        let directory = self
            .answer("out", "Output directory", Some("./bindings"))?
            .into();
        let flags = &self.flags;
        let client_name = flags
            .get("client-name")
            .map(String::from)
            .unwrap_or_else(|| default_client_name(flags.get("wasm")));
        Ok(CliOptions {
            source,
            generate: GenerateBindingsOptions {
                client_name,
                output,
                package_name,
                include_colibri: !flags.enabled("no-colibri"),
                provenance: None,
            },
            write: WriteBindingsOptions {
                directory,
                force: flags.enabled("force"),
            },
            include_provenance: flags.enabled("include-provenance"),
        })
    }
}
/// Resolve flags and defaults and ask only for missing options when interaction is
/// enabled.
pub fn resolve_cli_options(flags: &CliFlags, io: &mut dyn CliIo) -> Result<CliOptions> {
    for (key, value) in &flags.values {
        validate_cli_value(key, value, flags.enabled("allow-http"))?;
    }
    validate_combinations(flags)?;
    let interactive = io.interactive() && !flags.enabled("non-interactive");
    Resolver {
        flags: flags.clone(),
        io,
        interactive,
    }
    .resolve()
}
