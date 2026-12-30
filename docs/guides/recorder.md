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
cargo install stellar-colibri-testkit --version 1.1.0 --locked --bin colibri-recorder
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

For a test that needs totals without retaining detailed payloads, select summary capture before attaching the observer. Check the effective mode so a change in defaults cannot silently increase capture.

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

fn main() -> Result<()> {
    let recorder = summary_only()?;
    assert_eq!(recorder.options().capture, CaptureLevel::Summary);
    assert!(!recorder.fragment_id().is_empty());
    Ok(())
}
```

Default evidence limits are 10,000 records, nesting depth 8, 100 entries and a string length of 4,096. Capture limits constrain report size. Use a sanitizer for application-specific fields and keep raw logs private. See [recorder CLI usage](../reference/testkit/recorder-cli.md#command-line) for configuration and aggregation.

## Record a real payment without Docker

To see the difference between an application call and a pipeline execution, attach the observer to the exact asset handle used for the payment. Use [the optional environment dependency](environment.md#add-a-test-dependency). The recorder itself also works with a client pointed at Quickstart.

```rust
use stellar_colibri::{LocalSigner, TransactionConfig};
use stellar_colibri_testkit::{ExecutionRecorder, env::StellarEnv,
    recorder::{ObservationOptions, RecordKind}};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let recorder = ExecutionRecorder::default();
    let observer = recorder.observer("tests/payments.rs");
    let env = StellarEnv::new();
    let payer = LocalSigner::from_seed([1; 32]);
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    env.fund(&payer.public_key())?;
    env.fund(&payee)?;

    let mut xlm = env.client().native_xlm();
    observer.attach(&mut xlm, &ObservationOptions::named("XLM pipeline"));
    let tx = TransactionConfig::signed_by(&payer).timeout(60);
    let paid = observer.capture_opaque(
        "pay invoice", xlm.transfer(payee, "1", tx)
    ).await?;
    assert_eq!(paid.fee_charged, 100);
    let report = recorder.report();
    assert!(report.records.iter().any(|r| r.kind == RecordKind::Call));
    assert!(report.records.iter().any(|r| r.kind == RecordKind::Execution));
    Ok(())
}
```

`capture_opaque` records the call without requiring serialization of its return type. The attached listener records the pipeline activity. For a machine-readable return value use `capture` with a serializable result. If you see a call but no execution, check that the application did not create a fresh, unobserved asset handle.

## Interpret a report after a failure

Start with the native test verdict and locate the associated case. Follow its call to the pipeline stages to see whether failure happened before signing, during submission or after confirmation. Preserve the transaction hash for reconciliation when the transport outcome is uncertain.

A standalone in-memory report shows the observations your code captured. It cannot infer the final verdict of a test runner that has not finished. Use the runner integration for native verdicts and the completed aggregate for CI. Keep raw evidence private and redact secrets, signed material and provider details before sharing even a short excerpt.

## Reference and examples

[`stellar_colibri_testkit::recorder`](../reference/testkit/recorder.md) · [`stellar_colibri_testkit::recorder::cli`](../reference/testkit/recorder-cli.md)

[Record a Rust test run](../../examples/test-recorder/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
