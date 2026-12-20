# stellar_colibri_testkit::recorder::cli

[API reference](../README.md) · [Record tests and inspect execution evidence](../../guides/recorder.md)

Run a native test command with opt-in evidence and preserved console output.

## Command line

Run `cargo run --locked --bin colibri-recorder -- --help` from the workspace root.

```text
colibri-recorder run [--summary] [--out DIR] [--html] [--config FILE.json] -- cargo test [ARGS...]
colibri-recorder aggregate DIR [--html]
```

## On this page

**Function** [`forward_results`](#function-forward_results) · [`main`](#function-main)

**Constant** [`USAGE`](#constant-usage)

## Function forward_results

Forward native runner output and append only decoded libtest verdicts to the supplied JSONL lines. Useful when embedding a separate runner.

`pub fn forward_results(reader: &mut dyn BufRead, out: &mut dyn Write, output: &mut Vec<String>) -> Result<()>` · [Source](../../../stellar-colibri-testkit/src/recorder/cli.rs#L174)

## Function main

Entry point used by the command-line binary. The child is invoked directly, never through a shell. Its exit code remains authoritative.

`pub fn main(args: &[String]) -> Result<i32>` · [Source](../../../stellar-colibri-testkit/src/recorder/cli.rs#L69)

## Constant USAGE

Syntax for recording a native test command or aggregating retained journals.

`pub const USAGE: &str = "colibri-recorder run [--summary] [--out DIR] [--html] [--config FILE.json] -- cargo test [ARGS...]\ncolibri-recorder aggregate DIR [--html]";` · [Source](../../../stellar-colibri-testkit/src/recorder/cli.rs#L12)
