# Select an artifact and interpret the report

A reproducible result needs an unambiguous artifact. Keep the list of candidates and the selected path with the recipe. If multiple outputs remain plausible, specify the intended output and repeat selection.

```rust
use stellar_colibri_verify::{artifacts::assert_safe_artifact_relative_path, core::compare_wasm_bytes};

assert!(assert_safe_artifact_relative_path("out/counter.wasm").is_ok());
assert!(assert_safe_artifact_relative_path("../counter.wasm").is_err());
assert!(!compare_wasm_bytes(b"abc", b"abd"));
```

This demonstrates a byte comparison only. The helper accepts arbitrary bytes. Use `select_build_artifact_candidate` with the validated recipe and the collector’s candidates, then `read_build_artifact_candidate` within the permitted workspace for a real build.

## Interpret the outcome

| CLI exit | Library result | Interpretation |
| --- | --- | --- |
| 0 | `VerificationStatus::Verified` | The selected bytes match |
| 1 | `Err` | A stage could not complete. Inspect the error context |
| 2 | `VerificationStatus::Mismatch` | Comparison completed and bytes differed |
| 3 | `VerificationStatus::NotApplicable` | Inspect `NotApplicableReason` before choosing a different verification mode |

For a mismatch, compare the resolved target, source digest, build image, arguments, metadata and selected artifact in that order. For a failure, identify the last completed stage and inspect bounded logs. Avoid reporting a failed download as a mismatch.

## Retain a report

[Install the verifier](verification.md#set-up-the-verifier) and replace `target.wasm` with a reviewed contract. This command may retrieve sources and images and run a Docker build.

```sh
colibri-verify --wasm target.wasm --evidence evidence.json
```

To use the repository build, run `cargo run --locked -p stellar-colibri-verify --bin colibri-verify --` from the workspace root followed by the same flags.

`result.evidence()` gives the structured observations. `write_verification_evidence` writes a result or failure document. `write_verification_logs` exports progress separately. Check paths, provider responses and logs before sharing them. A failure to export evidence is independent of a prior completed comparison.

## Save a completed comparison

```no_run
use std::path::Path;
use stellar_colibri_verify::{Result, core::ContractBuildVerificationResult,
                             reporting::write_verification_evidence};

async fn save(path: &Path, result: &ContractBuildVerificationResult) -> Result<()> {
    write_verification_evidence(path, result).await
}
```

Choose a distinct file for each invocation. A failed run has a separate `BuildVerificationFailureReport`. See [verifier CLI usage](../reference/verifier/cli.md#command-line) for the target, source and report switches.

## Reference and examples

[`stellar_colibri_verify::artifacts`](../reference/verifier/artifacts.md) · [`stellar_colibri_verify::reporting`](../reference/verifier/reporting.md) · [`stellar_colibri_verify::cli`](../reference/verifier/cli.md)

[Reproduce a contract build](../../examples/build-verification/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
