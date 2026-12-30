# Customize the verification pipeline

Start with `ContractBuildVerifierOptions` to substitute one provider. This keeps the pipeline’s sequencing, validation and evidence collection. Replace a typed step when you need to change execution itself.

## Inject a build runner

To check the dependency wiring locally, install a test runner that fails the test if the verifier tries to build during setup. Replace it with your own implementation when running a verification. This example uses the `async_trait` re-export from `stellar-colibri`.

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

struct NoBuild;

#[stellar_colibri::async_trait]
impl ContractBuildRunner for NoBuild {
    async fn run(&self, _: &stellar_colibri_verify::runners::ContractBuildPlan)
        -> Result<stellar_colibri_verify::runners::ContractBuildRunnerOutput>
    {
        panic!("validation should not execute the build")
    }
}

fn main() -> Result<()> {
    let runner: Arc<dyn ContractBuildRunner> = Arc::new(NoBuild);
    let verifier = custom(runner.clone())?;
    let deps = verifier.verification_pipe.dependencies();
    assert!(Arc::ptr_eq(&deps.runner, &runner));
    Ok(())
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

fn main() {
    let comparison = VerificationStep::new(create_compare_contract_wasm_step());
    assert_eq!(comparison.id(), "compare-contract-wasm");
}
```

`graph` exposes the Convee graph. `context` creates per-run state. `with_plugin` constructs a modified pipeline while `add_plugin` and `remove_plugin` update the one you hold. Validate changes before running. When calling [processes](../reference/verifier/processes.md) directly, retain intermediate evidence and handle early exits explicitly.

## Validate the graph before running a build

A deterministic verification test can supply a clock and inspect the configured pipeline without launching Docker. This check constructs the standard dependencies, validates the graph and verifies the build-network choice.

```rust
use std::sync::Arc;
use stellar_colibri_verify::{
    ContractBuildVerifier, ContractBuildVerifierOptions, Result,
    pipelines::BUILD_VERIFICATION_PIPELINE_ID
};

fn main() -> Result<()> {
    let options = ContractBuildVerifierOptions {
        now: Some(Arc::new(|| "2026-01-01T00:00:00Z".to_string())),
        allow_build_network: false,
        ..Default::default()
    };
    let verifier = ContractBuildVerifier::new(options)?;
    let pipeline = &verifier.verification_pipe;
    pipeline.validate()?;
    assert_eq!(pipeline.id(), BUILD_VERIFICATION_PIPELINE_ID);
    assert!(!pipeline.dependencies().allow_build_network);
    let _fresh_context = pipeline.context();
    Ok(())
}
```

The clock controls evidence timestamps. It does not make a compiler deterministic. The target, source, image, filesystem inputs, command and runner must also be controlled. A successful graph validation says the pipeline can be constructed. It makes no claim about the result of the build.

## Choose a replacement and its test

| Need | Boundary | How to check it |
| --- | --- | --- |
| Resolve a recorded deployment offline | Target resolver | Preserve the observed network, ledger and executable bytes. |
| Read a reviewed source mirror | Source provider | Verify the expected digest still applies and retrieval facts reach policy. |
| Move builds to an isolated worker | Build runner | Check command, image, network choice, resource limits, exit status and bounded logs. |
| Support a different artifact layout | Artifact collector | Prove unchanged inputs are excluded and ambiguous candidates are rejected. |
| Add execution tracing | Pipeline plugin | Retain stage identity and primary failure without including source bytes or secrets. |

Exercise early completion with [a target missing SEP-58 metadata](verification.md#recognize-a-target-with-no-build-claim). A later provider should never run on that terminal path. Exercise a successful candidate and an ambiguous result with [the selection example](evidence.md#select-a-package-in-a-multi-contract-workspace). If a custom stage fails, retain its original cause and independent cleanup evidence before mapping it to a CLI status.

## Reference and examples

[`stellar_colibri_verify::pipelines`](../reference/verifier/pipelines.md) · [`stellar_colibri_verify::pipelines::connectors`](../reference/verifier/pipelines-connectors.md) · [`stellar_colibri_verify::steps`](../reference/verifier/steps.md) · [`stellar_colibri_verify::processes`](../reference/verifier/processes.md)

[Reproduce a contract build](../../examples/build-verification/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
