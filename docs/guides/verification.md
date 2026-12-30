# Choose a target and a verification recipe

Build verification compares a target’s Wasm bytes with the output of a particular build. It answers whether the selected inputs reproduced those exact bytes. It cannot establish who authored the code or whether the program behaves correctly.

## Set up the verifier

Add `stellar-colibri-verify = "1.1.0"` under `[dependencies]` for the Rust API. Use a Tokio runtime to execute async calls. For command-line use, install the executable separately.

```sh
cargo install stellar-colibri-verify --version 1.1.0 --locked --bin colibri-verify
colibri-verify --help
```

## Choose the target

| Constructor | Required input | Observation |
| --- | --- | --- |
| `VerificationTarget::wasm` | Local Wasm bytes | No ledger lookup for the target |
| `hash` | Network and code hash | Exact executable on that network |
| `contract` | Network and contract ID | Executable at the observed ledger |
| `external` | Network and external executable reference | Resolved reference and its owner |

Supply `ContractBuildVerifierOptions::network` for a network target. Keep the observed ledger and resolved hash when the contract can upgrade.

## Run strict verification

This function can download sources and images and execute a Docker build. Review [isolation and policy](isolation.md) first.

```no_run
use stellar_colibri_verify::{ContractBuildVerificationInput, ContractBuildVerifier,
    ContractBuildVerifierOptions, Result, VerificationStatus, VerificationTarget};

async fn check(wasm: Vec<u8>) -> Result<VerificationStatus> {
    let verifier = ContractBuildVerifier::new(ContractBuildVerifierOptions::default())?;
    let request = ContractBuildVerificationInput::strict(VerificationTarget::wasm(wasm));
    let result = verifier.verify(request).await?;
    Ok(result.status())
}
```

Strict mode reads the SEP-58 recipe from the target. A Stellar Asset Contract or missing metadata can make verification inapplicable. Check [evidence and result variants](evidence.md) before interpreting a non-match.

## Supply your own recipe

Construct the input locally when you control the build recipe. The sample image digest is a placeholder used to exercise request construction only. For a real build, supply the verified digest of your builder and a source directory you trust.

```rust
use stellar_colibri_verify::core::{ContractBuildVerificationInput, OutOfBandBuildRecipe,
                                   VerificationSource, VerificationTarget};

fn local(wasm: Vec<u8>, source: std::path::PathBuf, recipe: OutOfBandBuildRecipe)
    -> ContractBuildVerificationInput
{
    ContractBuildVerificationInput::out_of_band(
        VerificationTarget::wasm(wasm), VerificationSource::Path { path: source }, recipe)
}

fn main() {
    use stellar_colibri_verify::core::ContractBuildVerificationMode;

    let recipe = OutOfBandBuildRecipe {
        image: format!("registry.example.org/team/builder@sha256:{}", "0".repeat(64)),
        ..Default::default()
    };
    let wasm = b"\0asm\x01\0\0\0".to_vec();
    let input = local(wasm, "contract-source".into(), recipe);
    assert_eq!(input.mode(), ContractBuildVerificationMode::OutOfBand);
}
```

Out-of-band mode takes the image and optional build arguments, options, metadata and source digest from the caller. Its provenance stays distinct from strict verification. Select `Archive`, `Path`, `Url`, `GithubArchive` or `GithubReleaseAsset` for the corresponding source provider. Prefer an immutable revision when comparing runs.

## Recognize a target with no build claim

Use this offline check to confirm that your integration distinguishes an unsupported target from a completed comparison. The bytes are a valid empty Wasm module. They contain no SEP-58 recipe, so strict verification ends before source retrieval, image selection or Docker execution.

```rust
use stellar_colibri_verify::{
    ContractBuildVerificationInput, ContractBuildVerificationResult, ContractBuildVerifier,
    NotApplicableReason, Result, VerificationTarget
};

#[tokio::main]
async fn main() -> Result<()> {
    let verifier = ContractBuildVerifier::new(Default::default())?;
    let module = b"\0asm\x01\0\0\0";
    let request = ContractBuildVerificationInput::strict(VerificationTarget::wasm(module));
    let report = verifier.verify(request).await?;
    assert!(matches!(report, ContractBuildVerificationResult::NotApplicable {
        reason: NotApplicableReason::MissingSep58Metadata, ..
    }));
    Ok(())
}
```

If your CI requires a reproduction, map that result to a clear unmet requirement. A valid target with missing metadata conveys different information from a malformed Wasm error or a completed build with different output bytes.

## Decide what a source override means

A strict request can take a replacement source location while retaining the producer's digest requirement. This is useful for a reviewed offline mirror. Constructing a request performs no build.

```rust
use stellar_colibri_verify::{ContractBuildVerificationInput, VerificationSource, VerificationTarget};

fn main() {
    let module = b"\0asm\x01\0\0\0";
    let request = ContractBuildVerificationInput::strict(VerificationTarget::wasm(module));
    assert!(request.source().is_none());
    let mode = request.mode();
    let from_mirror = request.with_source(VerificationSource::path("fixtures/reviewed-source"));
    assert_eq!(from_mirror.mode(), mode);
    assert!(from_mirror.source().is_some());
}
```

A source override cannot add a missing SEP-58 recipe to the empty module. For an independently specified build, document who selected the source, image digest, options and proposed output. Keep that assertion distinct from reproduction of the producer's own claim. Review [build isolation](isolation.md) before executing either request.

## Reference and examples

[`stellar_colibri_verify`](../reference/verifier/README.md) · [`stellar_colibri_verify::core`](../reference/verifier/core.md) · [`stellar_colibri_verify::providers`](../reference/verifier/providers.md) · [`stellar_colibri_verify::providers::target`](../reference/verifier/providers-target.md)

[Reproduce a contract build](../../examples/build-verification/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
