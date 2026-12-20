# stellar_colibri_bindgen::cli

[API reference](../README.md) · [Generate a module or a Cargo package](../../guides/bindings.md)

Scriptable administration of binding generation. The interactive wizard and noninteractive automation share the same validation and output path.

## Command line

Run `cargo run --locked --bin colibri-bindgen -- --help` from the workspace root.

```text
Colibri Rust contract bindings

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
  colibri-bindgen --wasm token.wasm --out src/token --non-interactive
```

## On this page

**Struct** [`CliFlags`](#struct-cliflags) · [`CliOptions`](#struct-clioptions) · [`Prompt`](#struct-prompt) · [`Terminal`](#struct-terminal)

**Enum** [`CliSource`](#enum-clisource)

**Trait** [`CliIo`](#trait-cliio)

**Function** [`generate_from_options`](#function-generate_from_options) · [`parse_cli_args`](#function-parse_cli_args) · [`read_answer`](#function-read_answer) · [`resolve_cli_options`](#function-resolve_cli_options) · [`run_cli`](#function-run_cli) · [`validate_cli_value`](#function-validate_cli_value)

**Constant** [`CLI_HELP`](#constant-cli_help)

## Constant CLI_HELP

Usage, supported inputs and invocation examples for the generator.

`pub const CLI_HELP: &str` · [Source](../../../stellar-colibri-bindgen/src/cli/mod.rs#L16)

## Struct CliFlags

Parsed generator arguments before defaults, prompts and semantic validation.

`pub struct CliFlags` · [Source](../../../stellar-colibri-bindgen/src/cli/flags.rs#L26)

[Default implementation](../../../stellar-colibri-bindgen/src/cli/flags.rs#L25).

| Method | Behavior |
| --- | --- |
| [`pub fn get(&self, key: &str) -> Option<&str>`](../../../stellar-colibri-bindgen/src/cli/flags.rs#L32) | Read a value by its canonical option name. |
| [`pub fn enabled(&self, key: &str) -> bool`](../../../stellar-colibri-bindgen/src/cli/flags.rs#L36) | Check whether a boolean switch was supplied. |

## Trait CliIo

Generator terminal interface for interactive or scripted use.

`pub trait CliIo` · [Source](../../../stellar-colibri-bindgen/src/cli/mod.rs#L64)

| Method | Behavior |
| --- | --- |
| [`fn interactive(&self) -> bool`](../../../stellar-colibri-bindgen/src/cli/mod.rs#L66) | Whether collecting missing options interactively is possible. |
| [`fn ask(&mut self, prompt: Prompt<'_>) -> Result<Option<String>>`](../../../stellar-colibri-bindgen/src/cli/mod.rs#L68) | Read an answer or return `None` on cancellation. |
| [`fn log(&mut self, message: &str)`](../../../stellar-colibri-bindgen/src/cli/mod.rs#L70) | Display help, warnings or generation progress. |

**Available implementations**

- [`impl CliIo for Terminal`](../../../stellar-colibri-bindgen/src/cli/terminal.rs#L48)

## Struct CliOptions

Complete generator configuration after flag and prompt validation.

`pub struct CliOptions` · [Source](../../../stellar-colibri-bindgen/src/cli/options.rs#L64)

| Public field | Behavior |
| --- | --- |
| [`source: CliSource`](../../../stellar-colibri-bindgen/src/cli/options.rs#L66) | Location of the contract specification. |
| [`generate: GenerateBindingsOptions`](../../../stellar-colibri-bindgen/src/cli/options.rs#L68) | Names and layout for the generated Rust code. |
| [`write: WriteBindingsOptions`](../../../stellar-colibri-bindgen/src/cli/options.rs#L70) | Output path and replacement policy. |
| [`include_provenance: bool`](../../../stellar-colibri-bindgen/src/cli/options.rs#L72) | Include the loaded source snapshot in generated output. |

## Enum CliSource

Exactly one contract source chosen by the CLI.

`pub enum CliSource` · [Source](../../../stellar-colibri-bindgen/src/cli/options.rs#L30)

| Variant and payload | Behavior |
| --- | --- |
| [`Wasm(PathBuf)`](../../../stellar-colibri-bindgen/src/cli/options.rs#L32) | Read Wasm bytes from a local path. |
| [`Contract { network: NetworkConfig, id: ContractId }`](../../../stellar-colibri-bindgen/src/cli/options.rs#L34) | Load the current executable for a deployment. `network` RPC endpoint and network identity. `id` Deployed contract. |
| [`Hash { network: NetworkConfig, hash: Hash }`](../../../stellar-colibri-bindgen/src/cli/options.rs#L41) | Load a particular code version. `network` RPC endpoint and network identity. `hash` Exact code hash. |

| Method | Behavior |
| --- | --- |
| [`pub fn load(self) -> Result<BindingSource>`](../../../stellar-colibri-bindgen/src/cli/options.rs#L50) | Prepare the local input or network client for loading. |

## Function generate_from_options

Load, generate and write using already resolved options.

`pub async fn generate_from_options(options: CliOptions, io: &mut dyn CliIo) -> Result<WriteBindingsResult>` · [Source](../../../stellar-colibri-bindgen/src/cli/mod.rs#L85)

## Function parse_cli_args

Parse long arguments in either `--name value` or `--name=value` form.

`pub fn parse_cli_args(args: &[String]) -> Result<CliFlags>` · [Source](../../../stellar-colibri-bindgen/src/cli/flags.rs#L80)

## Struct Prompt

One interactive question with optional choices and an editable previous answer.

`pub struct Prompt<'a>` · [Source](../../../stellar-colibri-bindgen/src/cli/mod.rs#L51)

| Public field | Behavior |
| --- | --- |
| [`key: &'static str`](../../../stellar-colibri-bindgen/src/cli/mod.rs#L53) | Stable identifier for scripted prompt drivers. |
| [`message: &'static str`](../../../stellar-colibri-bindgen/src/cli/mod.rs#L55) | Text presented to the user. |
| [`choices: &'static [(&'static str, &'static str)]`](../../../stellar-colibri-bindgen/src/cli/mod.rs#L57) | (value, label) pairs. An empty list indicates an editable field. |
| [`default: Option<&'static str>`](../../../stellar-colibri-bindgen/src/cli/mod.rs#L59) | Initial selection when the user accepts the default. |
| [`previous: &'a str`](../../../stellar-colibri-bindgen/src/cli/mod.rs#L61) | Earlier input retained during correction. |

## Function read_answer

Read one wizard answer from a raw input stream. UTF-8, arrow keys, paste, line editing, cancellation and defaults work independently of the host TTY.

`pub fn read_answer(input: &mut dyn BufRead, output: &mut dyn Write, prompt: Prompt<'_>) -> Result<Option<String>>` · [Source](../../../stellar-colibri-bindgen/src/cli/terminal.rs#L251)

## Function resolve_cli_options

Resolve flags and defaults and ask only for missing options when interaction is enabled.

`pub fn resolve_cli_options(flags: &CliFlags, io: &mut dyn CliIo) -> Result<CliOptions>` · [Source](../../../stellar-colibri-bindgen/src/cli/options.rs#L231)

## Function run_cli

Validate supplied flags before collecting missing fields. Help is available without a terminal, a contract, network access or an output directory.

`pub async fn run_cli(args: &[String], io: &mut dyn CliIo) -> Result<Option<WriteBindingsResult>>` · [Source](../../../stellar-colibri-bindgen/src/cli/mod.rs#L75)

## Struct Terminal

Terminal driver for choice prompts and editable text fields.

`pub struct Terminal` · [Source](../../../stellar-colibri-bindgen/src/cli/terminal.rs#L6)

[Default implementation](../../../stellar-colibri-bindgen/src/cli/terminal.rs#L15) is interactive when both stdin and stdout are terminals.

| Method | Behavior |
| --- | --- |
| [`pub fn is_interactive(input: bool, output: bool) -> bool`](../../../stellar-colibri-bindgen/src/cli/terminal.rs#L11) | Determine whether the terminal can prompt for missing options. |

**Conversions and other implementations**

- [`impl CliIo for Terminal`](../../../stellar-colibri-bindgen/src/cli/terminal.rs#L48)

## Function validate_cli_value

Check one answer without creating directories or making network requests.

`pub fn validate_cli_value(key: &str, value: &str, allow_http: bool) -> Result<()>` · [Source](../../../stellar-colibri-bindgen/src/cli/validate.rs#L50)
