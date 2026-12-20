//! Scriptable contract verification. Human-readable status goes to the
//! terminal. JSON output is independent of progress and logging artifacts.
use super::*;
use async_trait::async_trait;
use std::{
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    sync::Arc,
};
use zeroize::Zeroizing;

mod flags;
mod format;
mod input;
mod progress;
mod run;
pub use flags::*;
pub use format::*;
pub use input::*;
pub use progress::*;
pub use run::*;

/// Usage and option reference printed by `colibri-verify --help`.
pub const BUILD_VERIFICATION_CLI_HELP: &str = concat!(
    "colibri-verify ",
    env!("CARGO_PKG_VERSION"),
    r#"

Verify a contract using SEP-58 metadata
  colibri-verify --contract-id C... --network testnet

Supply a recipe explicitly
  colibri-verify --wasm target.wasm --source source.tar.gz --recipe recipe.json

Choose one target
  --contract-id ID                    Resolve a deployed contract
  --wasm-hash HEX                     Resolve exact Wasm by SHA-256 digest
  --wasm PATH                         Read a local Wasm
  --external-ref-owner ID             Resolve a named executable using one of
    --external-ref-tag TEXT           a UTF-8 tag or
    --external-ref-tag-base64 BASE64  arbitrary tag bytes

Choose a network for ledger lookups
  --network mainnet|testnet|futurenet
  --rpc-url URL --network-passphrase TEXT [--allow-http]

Select at most one source
  --source PATH                       Archive or out-of-band source directory
  --source-url URL
  --github-owner OWNER --github-repository REPO --github-revision REV [--github-format tar.gz|zip]
  --github-owner OWNER --github-repository REPO --github-release-tag TAG --github-release-asset ASSET
  --github-token-env NAME             Read the token from this environment variable

Execution and reporting
  --recipe PATH                       Use an out-of-band JSON recipe
  --allow-build-network               Enable networking inside the build container
  --container-name-prefix PREFIX      Choose a prefix for disposable containers
  --json                              Print the full result or structured error
  --evidence PATH                     Save JSON evidence or a failure report
  --logs PATH                         Save structured events
  --log-format jsonl|text             Default is jsonl
  --quiet                             Hide interactive progress
  -h, --help                          Show this guide

Docker runs the default builder with networking disabled.
Exit codes are 0 for verified, 1 for failure, 2 for mismatch and 3 for not applicable."#
);

/// Override terminal behavior for headless clients and tests. Paths, secrets
/// and terminal writes can all be redirected without global state.
#[async_trait]
pub trait BuildVerificationCliIo: Send + Sync {
    /// Write one line of command output.
    fn stdout(&self, text: &str);
    /// Write a diagnostic or progress line.
    fn stderr(&self, text: &str);
    /// Indicate whether the progress destination is interactive.
    fn stderr_is_terminal(&self) -> bool {
        false
    }
    /// A raw writer supports in-place progress instead of complete lines.
    fn raw_writer(&self) -> Option<RawWriter> {
        None
    }
    /// Read an optional UTF-8 environment variable.
    fn env(&self, name: &str) -> io::Result<Option<String>> {
        std::env::var_os(name)
            .map(|s| s.into_string().map_err(invalid_unicode))
            .transpose()
    }
    /// Load the bytes of a Wasm or recipe file.
    async fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        tokio::fs::read(path).await
    }
}
fn invalid_unicode(_: std::ffi::OsString) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Expected a UTF-8 environment variable",
    )
}
/// Native terminal, environment and file I/O adapter.
#[derive(Clone, Copy, Default)]
pub struct Terminal;
impl BuildVerificationCliIo for Terminal {
    fn stdout(&self, text: &str) {
        let _ = writeln!(io::stdout().lock(), "{text}");
    }
    fn stderr(&self, text: &str) {
        let _ = writeln!(io::stderr().lock(), "{text}");
    }
    fn stderr_is_terminal(&self) -> bool {
        io::stderr().is_terminal()
    }
    fn raw_writer(&self) -> Option<RawWriter> {
        Some(Arc::new(write_raw))
    }
}
fn write_raw(text: &str) {
    let mut out = io::stderr().lock();
    let _ = out.write_all(text.as_bytes()).and_then(|()| out.flush());
}
