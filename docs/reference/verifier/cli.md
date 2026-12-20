# stellar_colibri_verify::cli

[API reference](../README.md) · [Select an artifact and interpret the report](../../guides/evidence.md)

Scriptable contract verification. Human-readable status goes to the terminal. JSON output is independent of progress and logging artifacts.

## Command line

Run `cargo run --locked --bin colibri-verify -- --help` from the workspace root.

```text
colibri-verify 1.0.0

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
Exit codes are 0 for verified, 1 for failure, 2 for mismatch and 3 for not applicable.
```

## On this page

**Type alias** [`RawWriter`](#type-alias-rawwriter)

**Struct** [`BuildVerificationSpinner`](#struct-buildverificationspinner) · [`DefaultCliDependencies`](#struct-defaultclidependencies) · [`ParsedBuildVerificationFlags`](#struct-parsedbuildverificationflags) · [`Terminal`](#struct-terminal)

**Enum** [`BuildVerificationCliExitCode`](#enum-buildverificationcliexitcode)

**Trait** [`BuildVerificationCliDependencies`](#trait-buildverificationclidependencies) · [`BuildVerificationCliIo`](#trait-buildverificationcliio) · [`CliVerifier`](#trait-cliverifier)

**Function** [`build_verification_failure_report`](#function-build_verification_failure_report) · [`format_build_verification_error_summary`](#function-format_build_verification_error_summary) · [`format_build_verification_progress`](#function-format_build_verification_progress) · [`format_build_verification_result_summary`](#function-format_build_verification_result_summary) · [`format_build_verification_spinner_status`](#function-format_build_verification_spinner_status) · [`get_build_verification_string_flag`](#function-get_build_verification_string_flag) · [`parse_build_verification_flags`](#function-parse_build_verification_flags) · [`run_build_verification_cli`](#function-run_build_verification_cli) · [`run_build_verification_cli_with`](#function-run_build_verification_cli_with) · [`verification_github_token_from_flags`](#function-verification_github_token_from_flags) · [`verification_input_from_flags`](#function-verification_input_from_flags) · [`verification_network_from_flags`](#function-verification_network_from_flags) · [`verification_source_from_flags`](#function-verification_source_from_flags) · [`verification_target_from_flags`](#function-verification_target_from_flags)

**Constant** [`BUILD_VERIFICATION_CLI_HELP`](#constant-build_verification_cli_help)

## Constant BUILD_VERIFICATION_CLI_HELP

Usage and option reference printed by `colibri-verify --help`.

`pub const BUILD_VERIFICATION_CLI_HELP: &str` · [Source](../../../stellar-colibri-verify/src/cli/mod.rs#L24)

## Function build_verification_failure_report

Build machine-readable failure output while retaining available verification evidence.

`pub fn build_verification_failure_report(error: &ColibriError, fallback: Option<&ContractBuildVerificationEvidence>) -> BuildVerificationFailureReport` · [Source](../../../stellar-colibri-verify/src/cli/format.rs#L79)

## Trait BuildVerificationCliDependencies

Replace construction and output persistence when embedding the CLI.

`pub trait BuildVerificationCliDependencies: Send + Sync` · [Source](../../../stellar-colibri-verify/src/cli/run.rs#L36)

| Method | Behavior |
| --- | --- |
| [`fn create_verifier(&self, options: ContractBuildVerifierOptions) -> Result<Box<dyn CliVerifier>>`](../../../stellar-colibri-verify/src/cli/run.rs#L38) | Construct a verifier from command options. |
| [`async fn write_evidence(&self, path: &Path, document: &dyn VerificationEvidenceDocument) -> Result<()>`](../../../stellar-colibri-verify/src/cli/run.rs#L45) | Persist evidence to the requested destination. |
| [`async fn write_logs(&self, path: &Path, events: &[VerificationLogEvent], format: VerificationLogFormat) -> Result<()>`](../../../stellar-colibri-verify/src/cli/run.rs#L53) | Write captured build logs and return the corresponding output. |

**Available implementations**

- [`impl BuildVerificationCliDependencies for DefaultCliDependencies`](../../../stellar-colibri-verify/src/cli/run.rs#L65)

## Enum BuildVerificationCliExitCode

Process outcomes for scripts invoking `colibri-verify`.

`#[repr(u8)] pub enum BuildVerificationCliExitCode` · [Source](../../../stellar-colibri-verify/src/cli/run.rs#L11)

| Variant and payload | Behavior |
| --- | --- |
| [`Verified = 0`](../../../stellar-colibri-verify/src/cli/run.rs#L13) | The selected build artifact matched the target. |
| [`Failed = 1`](../../../stellar-colibri-verify/src/cli/run.rs#L15) | Verification could not complete. |
| [`Mismatch = 2`](../../../stellar-colibri-verify/src/cli/run.rs#L17) | The artifact was rebuilt but differs from the target. |
| [`NotApplicable = 3`](../../../stellar-colibri-verify/src/cli/run.rs#L19) | The target does not support verification. |

## Trait BuildVerificationCliIo

Override terminal behavior for headless clients and tests. Paths, secrets and terminal writes can all be redirected without global state.

`pub trait BuildVerificationCliIo: Send + Sync` · [Source](../../../stellar-colibri-verify/src/cli/mod.rs#L72)

| Method | Behavior |
| --- | --- |
| [`fn stdout(&self, text: &str)`](../../../stellar-colibri-verify/src/cli/mod.rs#L74) | Write one line of command output. |
| [`fn stderr(&self, text: &str)`](../../../stellar-colibri-verify/src/cli/mod.rs#L76) | Write a diagnostic or progress line. |
| [`fn stderr_is_terminal(&self) -> bool`](../../../stellar-colibri-verify/src/cli/mod.rs#L78) | Indicate whether the progress destination is interactive. |
| [`fn raw_writer(&self) -> Option<RawWriter>`](../../../stellar-colibri-verify/src/cli/mod.rs#L82) | A raw writer supports in-place progress instead of complete lines. |
| [`fn env(&self, name: &str) -> Result<Option<String>>`](../../../stellar-colibri-verify/src/cli/mod.rs#L86) | Read an optional UTF-8 environment variable. |
| [`async fn read(&self, path: &Path) -> io::Result<Vec<u8>>`](../../../stellar-colibri-verify/src/cli/mod.rs#L92) | Load the bytes of a Wasm or recipe file. |

**Available implementations**

- [`impl BuildVerificationCliIo for Terminal`](../../../stellar-colibri-verify/src/cli/mod.rs#L105)

## Struct BuildVerificationSpinner

An in-place terminal indicator. Dropping the owner cancels the timer and clears the line, including when a verification future is dropped.

`pub struct BuildVerificationSpinner` · [Source](../../../stellar-colibri-verify/src/cli/progress.rs#L29)

| Method | Behavior |
| --- | --- |
| [`pub fn new(write: RawWriter) -> Self`](../../../stellar-colibri-verify/src/cli/progress.rs#L35) | Start on the current Tokio runtime. |
| [`pub fn update(&self, status: impl Into<String>)`](../../../stellar-colibri-verify/src/cli/progress.rs#L54) | Change the text displayed on subsequent progress ticks. |
| [`pub fn stop(&self)`](../../../stellar-colibri-verify/src/cli/progress.rs#L58) | Finish the spinner and clear the current line. |

**Conversions and other implementations**

- [`impl Drop for BuildVerificationSpinner`](../../../stellar-colibri-verify/src/cli/progress.rs#L67)

## Trait CliVerifier

Minimal verifier interface for the command runner.

`pub trait CliVerifier: Send + Sync` · [Source](../../../stellar-colibri-verify/src/cli/run.rs#L24)

| Method | Behavior |
| --- | --- |
| [`async fn verify(&self, input: ContractBuildVerificationInput) -> Result<Report>`](../../../stellar-colibri-verify/src/cli/run.rs#L26) | Verify the requested target using the configured dependencies. |

**Available implementations**

- [`impl CliVerifier for ContractBuildVerifier`](../../../stellar-colibri-verify/src/cli/run.rs#L29)

## Struct DefaultCliDependencies

CLI dependencies backed by the native verifier and filesystem writers.

`pub struct DefaultCliDependencies;` · [Source](../../../stellar-colibri-verify/src/cli/run.rs#L64)

[Default implementation](../../../stellar-colibri-verify/src/cli/run.rs#L63).

**Conversions and other implementations**

- [`impl BuildVerificationCliDependencies for DefaultCliDependencies`](../../../stellar-colibri-verify/src/cli/run.rs#L65)

## Function format_build_verification_error_summary

Render the domain code and failure description for the terminal.

`pub fn format_build_verification_error_summary(error: &ColibriError) -> String` · [Source](../../../stellar-colibri-verify/src/cli/format.rs#L43)

## Function format_build_verification_progress

Format a progress event for line-oriented output.

`pub fn format_build_verification_progress(event: &VerificationLogEvent) -> String` · [Source](../../../stellar-colibri-verify/src/cli/format.rs#L53)

## Function format_build_verification_result_summary

Render the verification outcome for human-readable output.

`pub fn format_build_verification_result_summary(result: &ContractBuildVerificationResult) -> String` · [Source](../../../stellar-colibri-verify/src/cli/format.rs#L7)

## Function format_build_verification_spinner_status

Produce a short status line for an interactive spinner.

`pub fn format_build_verification_spinner_status(event: &VerificationLogEvent) -> String` · [Source](../../../stellar-colibri-verify/src/cli/format.rs#L64)

## Function get_build_verification_string_flag

Borrow a string option using its long name without the dashes.

`pub fn get_build_verification_string_flag<'a>(flags: &'a ParsedBuildVerificationFlags, name: &str) -> Option<&'a str>` · [Source](../../../stellar-colibri-verify/src/cli/flags.rs#L93)

## Function parse_build_verification_flags

Parse arguments after the executable name, rejecting duplicates and unknown flags.

`pub fn parse_build_verification_flags(args: &[String]) -> Result<ParsedBuildVerificationFlags>` · [Source](../../../stellar-colibri-verify/src/cli/flags.rs#L84)

## Struct ParsedBuildVerificationFlags

Validated switches and optional values keyed by name without leading dashes.

`pub struct ParsedBuildVerificationFlags(/* private fields */);` · [Source](../../../stellar-colibri-verify/src/cli/flags.rs#L31)

[Default implementation](../../../stellar-colibri-verify/src/cli/flags.rs#L30).

| Method | Behavior |
| --- | --- |
| [`pub fn has(&self, name: &str) -> bool`](../../../stellar-colibri-verify/src/cli/flags.rs#L34) | Return whether the caller supplied the option, including a valueless switch. |
| [`pub fn value(&self, name: &str) -> Option<&str>`](../../../stellar-colibri-verify/src/cli/flags.rs#L38) | Borrow the argument paired with a value-taking flag. |
| [`pub fn help(&self) -> Result<bool>`](../../../stellar-colibri-verify/src/cli/flags.rs#L42) | Check for a standalone help request and reject extra options alongside it. |

## Type alias RawWriter

Write an unmodified terminal fragment, including cursor movement.

`pub type RawWriter = Arc<dyn Fn(&str) + Send + Sync>;` · [Source](../../../stellar-colibri-verify/src/cli/progress.rs#L6)

## Function run_build_verification_cli

Run from arguments after the executable name using native terminal output.

`pub async fn run_build_verification_cli(args: &[String]) -> BuildVerificationCliExitCode` · [Source](../../../stellar-colibri-verify/src/cli/run.rs#L243)

## Function run_build_verification_cli_with

Run with injected I/O and dependencies, mapping errors to the command's exit codes.

`pub async fn run_build_verification_cli_with(args: &[String], io: Arc<dyn BuildVerificationCliIo>, deps: &dyn BuildVerificationCliDependencies) -> BuildVerificationCliExitCode` · [Source](../../../stellar-colibri-verify/src/cli/run.rs#L222)

## Struct Terminal

Native terminal, environment and file I/O adapter.

`pub struct Terminal;` · [Source](../../../stellar-colibri-verify/src/cli/mod.rs#L104)

[Default implementation](../../../stellar-colibri-verify/src/cli/mod.rs#L103).

**Conversions and other implementations**

- [`impl BuildVerificationCliIo for Terminal`](../../../stellar-colibri-verify/src/cli/mod.rs#L105)

## Function verification_github_token_from_flags

Read the named GitHub credential only for an explicit GitHub source.

`pub fn verification_github_token_from_flags(flags: &ParsedBuildVerificationFlags, io: &dyn BuildVerificationCliIo) -> Result<Option<Zeroizing<String>>>` · [Source](../../../stellar-colibri-verify/src/cli/input.rs#L164)

## Function verification_input_from_flags

Assemble a strict SEP-58 input or parse an explicit recipe paired with its source.

`pub async fn verification_input_from_flags(flags: &ParsedBuildVerificationFlags, io: &dyn BuildVerificationCliIo) -> Result<ContractBuildVerificationInput>` · [Source](../../../stellar-colibri-verify/src/cli/input.rs#L193)

## Function verification_network_from_flags

Select a named network or custom RPC configuration if provided.

`pub fn verification_network_from_flags(flags: &ParsedBuildVerificationFlags) -> Result<Option<VerificationNetwork>>` · [Source](../../../stellar-colibri-verify/src/cli/input.rs#L78)

## Function verification_source_from_flags

Resolve at most one local, HTTP or GitHub source.

`pub fn verification_source_from_flags(flags: &ParsedBuildVerificationFlags) -> Result<Option<VerificationSource>>` · [Source](../../../stellar-colibri-verify/src/cli/input.rs#L153)

## Function verification_target_from_flags

Resolve a single CLI target and read local Wasm bytes through the supplied I/O adapter.

`pub async fn verification_target_from_flags(flags: &ParsedBuildVerificationFlags, io: &dyn BuildVerificationCliIo) -> Result<VerificationTarget>` · [Source](../../../stellar-colibri-verify/src/cli/input.rs#L31)
