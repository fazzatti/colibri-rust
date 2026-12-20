//! Scriptable administration of binding generation. The interactive wizard
//! and noninteractive automation share the same validation and output path.
use super::*;
use std::io;
use stellar_colibri::{NetworkConfig, ledger::keys, network::Endpoints};
mod flags;
mod options;
mod terminal;
mod validate;
pub use flags::{CliFlags, parse_cli_args};
pub use options::{CliOptions, CliSource, resolve_cli_options};
pub use terminal::{Terminal, read_answer};
pub use validate::validate_cli_value;

/// Usage, supported inputs and invocation examples for the generator.
pub const CLI_HELP: &str = r#"Colibri Rust contract bindings

colibri-bindgen [OPTIONS]

Choose one source
  --wasm FILE                  Read a local contract offline
  --wasm-hash HASH             Load a 64-digit hexadecimal Wasm hash
  --contract-id ID             Resolve a C-address with a valid checksum

Network sources
  --network NETWORK            testnet, futurenet, mainnet or custom
  --rpc-url URL                Override the preset, required for custom
  --network-passphrase TEXT    Required for custom networks
  --allow-http                 Permit plain HTTP for a local RPC

Output
  --output files|package       Rust module (default) or standalone Cargo crate
  --package-name NAME          Required with --output package
  --client-name NAME           Override the filename or remote ContractClient
  --out DIRECTORY              Defaults to ./bindings
  --include-provenance         Embed the source identity in constants.rs
  --no-colibri                 Omit the colibri module and re-exports
  --force                      Replace marked generated files, preserve scaffold
  --non-interactive            Never prompt, fail for missing required flags
  --help                       Show this guide

In a terminal, use arrows and Enter to choose missing values. Type or paste
an answer and edit it in place. Ctrl+C or Ctrl+D cancels. Invalid flags fail
before prompting. Generation never deploys or submits a transaction.

Example
  colibri-bindgen --wasm token.wasm --out src/token --non-interactive"#;

/// One interactive question with optional choices and an editable previous answer.
#[derive(Clone, Copy, Debug)]
pub struct Prompt<'a> {
    /// Stable identifier for scripted prompt drivers.
    pub key: &'static str,
    /// Text presented to the user.
    pub message: &'static str,
    /// (value, label) pairs. An empty list indicates an editable field.
    pub choices: &'static [(&'static str, &'static str)],
    /// Initial selection when the user accepts the default.
    pub default: Option<&'static str>,
    /// Earlier input retained during correction.
    pub previous: &'a str,
}
/// Generator terminal interface for interactive or scripted use.
pub trait CliIo {
    /// Whether collecting missing options interactively is possible.
    fn interactive(&self) -> bool;
    /// Read an answer or return `None` on cancellation.
    fn ask(&mut self, prompt: Prompt<'_>) -> Result<Option<String>>;
    /// Display help, warnings or generation progress.
    fn log(&mut self, message: &str);
}

/// Validate supplied flags before collecting missing fields. Help is available
/// without a terminal, a contract, network access or an output directory.
pub async fn run_cli(args: &[String], io: &mut dyn CliIo) -> Result<Option<WriteBindingsResult>> {
    let flags = parse_cli_args(args)?;
    if flags.enabled("help") {
        io.log(CLI_HELP);
        return Ok(None);
    }
    let options = resolve_cli_options(&flags, io)?;
    generate_from_options(options, io).await.map(Some)
}
/// Load, generate and write using already resolved options.
pub async fn generate_from_options(
    options: CliOptions,
    io: &mut dyn CliIo,
) -> Result<WriteBindingsResult> {
    let CliOptions {
        source,
        mut generate,
        write,
        include_provenance,
    } = options;
    let loaded = load_binding_source(source.load()?).await?;
    if include_provenance {
        generate.provenance = Some(loaded.provenance);
    }
    let plan = generate_bindings(&loaded.spec, &generate)?;
    for warning in &plan.warnings {
        io.log(warning);
    }
    let result = write_bindings(&plan, &write)?;
    io.log(&format!(
        "Generated {} in {} ({} files). Preserved {} existing scaffold files.",
        generate.client_name,
        write.directory.display(),
        result.written.len(),
        result.preserved.len()
    ));
    Ok(result)
}
