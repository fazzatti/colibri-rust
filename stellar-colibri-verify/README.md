# Stellar Colibri build verification

Reproduce a Stellar contract build and compare the rebuilt Wasm with a supplied or deployed target. A result records which source, recipe, image, network observation and artifact were used. A byte match describes that specific build. It provides no assurance about the contract’s behavior or the identity of its author.

## Install

Use Rust 1.93 or newer. For a Rust application, add the verifier to `Cargo.toml`.

```toml
[dependencies]
stellar-colibri-verify = "1.1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

For command-line verification, install the executable and inspect its options.

```sh
cargo install stellar-colibri-verify --version 1.1.0 --locked --bin colibri-verify
colibri-verify --help
```

## Run a first check without Docker

Save the following as `src/main.rs` and run `cargo run`. The eight bytes form a valid empty Wasm module. Strict verification looks for a SEP-58 build recipe. With no such metadata the verifier can finish before fetching sources or starting a builder.

```rust
use stellar_colibri_verify::{
    ContractBuildVerificationInput, ContractBuildVerificationResult, ContractBuildVerifier,
    NotApplicableReason, Result, VerificationTarget,
};

#[tokio::main]
async fn main() -> Result<()> {
    let verifier = ContractBuildVerifier::new(Default::default())?;
    let target = VerificationTarget::wasm(b"\0asm\x01\0\0\0");
    let request = ContractBuildVerificationInput::strict(target);
    let result = verifier.verify(request).await?;
    assert!(matches!(result, ContractBuildVerificationResult::NotApplicable {
        reason: NotApplicableReason::MissingSep58Metadata, ..
    }));
    Ok(())
}
```

CI can use this case to test its missing-evidence policy. If reproducibility is required, record why the build could not be compared. A mismatch requires an actual comparison of the rebuilt artifact against the target. See [how to interpret evidence](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/evidence.md).

## Choose the source of the recipe

**Strict SEP-58** reads the recipe from the target’s metadata. **Out-of-band** uses a separately supplied recipe. The evidence retains this distinction even when every byte matches. A Stellar Asset Contract or a target without the required metadata can produce a `NotApplicable` result.

```no_run
use stellar_colibri_verify::{
    ContractBuildVerificationInput, ContractBuildVerifier, ContractBuildVerifierOptions,
    Result, VerificationStatus, VerificationTarget,
};

async fn reproduce(wasm: Vec<u8>) -> Result<VerificationStatus> {
    let input = ContractBuildVerificationInput::strict(VerificationTarget::wasm(wasm));
    let verifier = ContractBuildVerifier::new(ContractBuildVerifierOptions::default())?;
    let result = verifier.verify(input).await?;
    Ok(result.status())
}
```

The verifier also resolves contract IDs, Wasm hashes and external executable references. Supply a `VerificationNetwork` for those requests. A mutable deployment can change after the observation. Inspect the evidence for the exact code hash and ledger.

## Inspect or run a build

Use `core` for offline metadata, policy and comparison work. To reproduce a build with the CLI, choose one command below. The first reads the recipe from the contract. The second supplies a source archive and recipe. Replace the filenames with reviewed inputs.

```sh
colibri-verify --wasm target.wasm --evidence evidence.json
colibri-verify --wasm target.wasm --source source.tar.gz --recipe recipe.json
```

The default execution path can fetch external sources and images and run build code through Docker. Use a disposable environment with no ambient credentials for unfamiliar inputs. The builder starts with container networking disabled. `--allow-build-network` changes that policy. Treat source archives, container images, logs and exported evidence as sensitive inputs and outputs.

| Exit | Meaning |
| --- | --- |
| 0 | Exact Wasm match |
| 1 | Verification could not complete |
| 2 | Rebuilt bytes differ |
| 3 | Verification does not apply |

### Investigate an unexpected result

- **Exit 1** means the check did not complete. Inspect the failing stage before retrying. A missing source, denied image or exhausted budget needs a different remedy from a compiler error.
- **Exit 2** means the comparison ran. Keep both digests and verify the chosen artifact, source revision, builder digest, toolchain and command arguments against the intended inputs.
- **Exit 3** means the chosen method did not apply to this target. Record the reason. When a trusted recipe exists separately, [construct an out-of-band input](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/verification.md#supply-your-own-recipe) and preserve its provenance.

Keep the same target hash when comparing runs. A mutable contract ID can resolve to different Wasm after an upgrade.

## Customize the eight stages

Resolve the target, parse metadata, determine the recipe, acquire the source, resolve the image, execute the build, select an artifact and compare bytes. Supply policies or adapters through `ContractBuildVerifierOptions`, inspect `verification_pipe` for the Convee graph or call the `processes` directly.

[Work through the examples](https://github.com/fazzatti/colibri-rust/tree/main/examples/build-verification) for a pinned GitHub revision and a strict SEP-58 deployment.

## API reference

Open [the verifier reference](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/verifier/README.md). Select a type for its fields, variants and methods.

- [Choose a target and a verification recipe](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/verification.md)
- [Limit source, image and Docker access](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/isolation.md)
- [Select an artifact and interpret the report](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/evidence.md)
- [Customize the verification pipeline](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/stages.md)
