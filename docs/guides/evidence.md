# Select an artifact and interpret the report

A reproducible result needs an unambiguous artifact. Keep the list of candidates and the selected path with the recipe. If multiple outputs remain plausible, specify the intended output and repeat selection.

```rust
use stellar_colibri_verify::{artifacts::assert_safe_artifact_relative_path, core::compare_wasm_bytes};

fn main() {
    assert!(assert_safe_artifact_relative_path("out/counter.wasm").is_ok());
    assert!(assert_safe_artifact_relative_path("../counter.wasm").is_err());
    assert!(!compare_wasm_bytes(b"abc", b"abd"));
}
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

## Select a package in a multi-contract workspace

A collector compares the workspace before and after a build. The selector sees new or changed Wasm candidates. This example uses in-memory byte strings to exercise path selection without running an image. The illustrative image reference is never resolved.

```rust
use stellar_colibri_verify::{
    BuildArtifactCandidate, OutOfBandBuildRecipe, Result, compare_wasm_bytes,
    parse_out_of_band_recipe, select_build_artifact_candidate
};

fn main() -> Result<()> {
    let candidates = [
        BuildArtifactCandidate::new("out/release/my_counter.wasm", vec![1, 2, 3]),
        BuildArtifactCandidate::new("out/release/token.wasm", vec![4, 5, 6]),
    ];
    let mut input = OutOfBandBuildRecipe {
        image: format!("registry.example.org/team/build@sha256:{}", "0".repeat(64)),
        ..Default::default()
    };
    let ambiguous = parse_out_of_band_recipe(&input)?;
    assert!(select_build_artifact_candidate(&candidates, &ambiguous).is_err());
    input.options = Some(vec!["--package=my-counter".into()]);
    let recipe = parse_out_of_band_recipe(&input)?;
    let chosen = select_build_artifact_candidate(&candidates, &recipe)?;
    assert_eq!(chosen.path, "out/release/my_counter.wasm");
    assert_eq!(chosen.evidence().size, 3);
    assert!(compare_wasm_bytes(&chosen.bytes, &[1, 2, 3]));
    Ok(())
}
```

The default profile is `release`. The package name `my-counter` maps to `my_counter.wasm`. If several paths still match, review the workspace and build inputs before starting another run. Selecting the first discovered file could produce a plausible report for the wrong program.

## Make a result reviewable

Record the target kind, network and observation ledger where applicable, target digest, source identity, verification mode, image digest, effective arguments, relevant policy decisions and selected artifact. Keep the status and any reason together. A source or image failure needs different remediation from a completed mismatch.

When comparing two runs, start at the earliest differing input. A changed target hash points to a deployment or selection change. Identical target bytes but different build products call for a comparison of source, toolchain, flags, metadata and output path. Keep detailed reports private until you have reviewed all paths, URLs and captured logs.

## Reference and examples

[`stellar_colibri_verify::artifacts`](../reference/verifier/artifacts.md) · [`stellar_colibri_verify::reporting`](../reference/verifier/reporting.md) · [`stellar_colibri_verify::cli`](../reference/verifier/cli.md)

[Reproduce a contract build](../../examples/build-verification/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
