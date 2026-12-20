# Record tests and inspect execution evidence

Use the recorder to connect a test verdict to the calls made during the test. A standalone recorder needs neither a running network nor Docker.

```rust
use stellar_colibri::{Amount, Result};
use stellar_colibri_testkit::ExecutionRecorder;

fn main() -> Result<()> {
    let recorder = ExecutionRecorder::default();
    let case = recorder.observer("tests/payments.rs");
    let amount = case.capture_sync("parse amount", || "2.5".parse::<Amount>())?;
    assert_eq!(amount.stroops(), 25_000_000);
    assert_eq!(recorder.report().records.len(), 1);
    Ok(())
}
```

Use `capture` for a future and `capture_sync` for a closure. Both return the wrapped result. Give each behavior a distinct case name. Attach observers before constructing pipelines to retain evidence about their stages.

## Choose a capture level

| `CaptureLevel` | What it retains |
| --- | --- |
| `Summary` | Lifecycle and verdicts |
| `Results` | Call results, the default |
| `Details` | Additional execution and diagnostic data |
| `Trace` | Stage evidence including available inputs and outputs |

`RecorderOptions` defaults to summarized events and no custom sanitizer. Set positive `EvidenceLimits` and keep depth at or below 128. Choose authorization and profiling options separately. Inspect the report for secrets before sharing it.

## Keep the runner verdict

Install the recorder and run it in your own Rust project. It forwards the command after `--` to the native test runner.

```sh
cargo install stellar-colibri-testkit --version 1.0.0 --locked --bin colibri-recorder
colibri-recorder run --summary --out target/recordings --html -- cargo test
```

From the SDK repository root, record one file without Docker, try a signed Quickstart transfer, or record both local suites.

```sh
make test-record FILE=stellar-colibri/tests/contracts/calls.rs
make test-recorder-demo
make test-record
```

The runner reports which tests passed, failed or were skipped. Cases without observers appear under `libtest` with a native verdict and an unknown callback status. A test skipped by the workspace phase and executed during integration counts as executed. When multiple executions could match a recorded callback, the recorder leaves its native verdict unknown and adds a diagnostic.

Use `ExecutionRecorder::from_runner` inside the test process for detailed evidence. `merge_fragments` and the reconciliation functions combine observations with runner results. `summarize` and `profile_groups` expose aggregate information. To render an existing run, pass `aggregate RUN_DIRECTORY --html` to the same recorder binary with the actual run directory.

## Limit diagnostic payloads

```rust
use stellar_colibri::Result;
use stellar_colibri_testkit::{ExecutionRecorder, recorder::{CaptureLevel, RecorderOptions}};

fn summary_only() -> Result<ExecutionRecorder> {
    let options = RecorderOptions {
        capture: CaptureLevel::Summary,
        ..Default::default()
    };
    ExecutionRecorder::new(options)
}
```

Default evidence limits are 10,000 records, nesting depth 8, 100 entries and a string length of 4,096. Capture limits constrain report size. Use a sanitizer for application-specific fields and keep raw logs private. See [recorder CLI usage](../reference/testkit/recorder-cli.md#command-line) for configuration and aggregation.

## Reference and examples

[`stellar_colibri_testkit::recorder`](../reference/testkit/recorder.md) · [`stellar_colibri_testkit::recorder::cli`](../reference/testkit/recorder-cli.md)

[Record a Rust test run](../../examples/test-recorder/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
