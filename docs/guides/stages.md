# Customize the verification pipeline

Start with `ContractBuildVerifierOptions` to substitute one provider. This keeps the pipeline’s sequencing, validation and evidence collection. Replace a typed step when you need to change execution itself.

## Inject a build runner

```rust
use std::sync::Arc;
use stellar_colibri_verify::{ContractBuildVerifier, ContractBuildVerifierOptions, Result,
                             runners::ContractBuildRunner};

fn custom(runner: Arc<dyn ContractBuildRunner>) -> Result<ContractBuildVerifier> {
    let verifier = ContractBuildVerifier::new(ContractBuildVerifierOptions {
        runner: Some(runner), ..Default::default()
    })?;
    verifier.verification_pipe.validate()?;
    Ok(verifier)
}
```

The verifier creates the remaining dependencies. Supply a clock or workspace for repeatable fixtures. Use a custom target resolver, source provider or image resolver to control external reads independently of the build runner.

## Follow the eight stages

| Stage | Output consumed by the next stage |
| --- | --- |
| Resolve target | Wasm bytes and ledger or local identity |
| Parse metadata | Extracted sections and recipe metadata |
| Validate recipe | Recipe and provenance or an inapplicable result |
| Resolve source | Materialized source and retrieval facts |
| Resolve image | Build image and resolved details |
| Execute build | Workspace, logs and runner capabilities |
| Select artifact | One candidate and its bytes |
| Compare Wasm | Final status and verification evidence |

The [connectors](../reference/verifier/pipelines-connectors.md) convert each output to the next typed input. `BuildVerificationSteps` contains both the connectors and the process steps. Keep those input and output contracts intact.

```rust
use stellar_colibri_verify::{pipelines::VerificationStep, steps::create_compare_contract_wasm_step};

let _comparison = VerificationStep::new(create_compare_contract_wasm_step());
```

`graph` exposes the Convee graph. `context` creates per-run state. `with_plugin` constructs a modified pipeline while `add_plugin` and `remove_plugin` update the one you hold. Validate changes before running. When calling [processes](../reference/verifier/processes.md) directly, retain intermediate evidence and handle early exits explicitly.

## Reference and examples

[`stellar_colibri_verify::pipelines`](../reference/verifier/pipelines.md) · [`stellar_colibri_verify::pipelines::connectors`](../reference/verifier/pipelines-connectors.md) · [`stellar_colibri_verify::steps`](../reference/verifier/steps.md) · [`stellar_colibri_verify::processes`](../reference/verifier/processes.md)

[Reproduce a contract build](../../examples/build-verification/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
