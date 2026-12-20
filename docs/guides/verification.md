# Choose a target and a verification recipe

Build verification compares a target’s Wasm bytes with the output of a particular build. It answers whether the selected inputs reproduced those exact bytes. It cannot establish who authored the code or whether the program behaves correctly.

## Set up the verifier

Add `stellar-colibri-verify = "1.0.0"` under `[dependencies]` for the Rust API. Use a Tokio runtime to execute async calls. For command-line use, install the executable separately.

```sh
cargo install stellar-colibri-verify --version 1.0.0 --locked --bin colibri-verify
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

```rust
use stellar_colibri_verify::core::{ContractBuildVerificationInput, OutOfBandBuildRecipe,
                                   VerificationSource, VerificationTarget};

fn local(wasm: Vec<u8>, source: std::path::PathBuf, recipe: OutOfBandBuildRecipe)
    -> ContractBuildVerificationInput
{
    ContractBuildVerificationInput::out_of_band(
        VerificationTarget::wasm(wasm), VerificationSource::Path { path: source }, recipe)
}
```

Out-of-band mode takes the image and optional build arguments, options, metadata and source digest from the caller. Its provenance stays distinct from strict verification. Select `Archive`, `Path`, `Url`, `GithubArchive` or `GithubReleaseAsset` for the corresponding source provider. Prefer an immutable revision when comparing runs.

## Reference and examples

[`stellar_colibri_verify`](../reference/verifier/README.md) · [`stellar_colibri_verify::core`](../reference/verifier/core.md) · [`stellar_colibri_verify::providers`](../reference/verifier/providers.md) · [`stellar_colibri_verify::providers::target`](../reference/verifier/providers-target.md)

[Reproduce a contract build](../../examples/build-verification/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
