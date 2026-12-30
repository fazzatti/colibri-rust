# Limit source, image and Docker access

A source build executes code. Use an isolated environment with a disposable workspace and no ambient credentials for unfamiliar inputs. Source retrieval, image resolution and container networking are separate decisions.

## Bound the work before execution

This policy allows two minutes for the build and at most one redirect per download. The example constructs a verifier and checks its pipeline without retrieving a source or launching Docker.

```rust
use stellar_colibri_verify::{
    BuildVerificationLimits, ContractBuildVerifier, ContractBuildVerifierOptions, Result,
    normalize_build_verification_limits,
};

fn bounded() -> Result<ContractBuildVerifierOptions> {
    let limits = BuildVerificationLimits {
        timeout_ms: 120_000,
        max_redirects: 1,
        ..Default::default()
    };
    let limits = normalize_build_verification_limits(limits)?;
    Ok(ContractBuildVerifierOptions {
        limits, allow_build_network: false, ..Default::default()
    })
}

fn main() -> Result<()> {
    let options = bounded()?;
    assert!(!options.allow_build_network);
    assert_eq!(options.limits.max_redirects, 1);
    let verifier = ContractBuildVerifier::new(options)?;
    verifier.verification_pipe.validate()?;
    Ok(())
}
```

| Default budget | Limit |
| --- | --- |
| Archive, expanded tree, single file, Wasm | 50 MiB, 512 MiB, 128 MiB, 64 MiB |
| Entries and path length | 20,000 and 512 |
| Redirects and download timeout | 5 and 30,000 ms |
| Build timeout, memory, CPUs and processes | 600,000 ms, 4 GiB, 2 and 512 |
| Retained logs and events | 1 MiB and 256 events |

Keep **every limit positive** when constructing the verifier. The [limit fields](../reference/verifier/core.md#struct-buildverificationlimits) list the units. If your policy forbids any redirects, enforce it in the source provider or transport. The smallest redirect count accepted by the standard constructor is 1.

## Screen paths and choose providers

```rust
use stellar_colibri_verify::{archive::normalize_archive_path, core::BuildVerificationLimits};

fn main() {
    let limits = BuildVerificationLimits::default();
    assert!(normalize_archive_path("../outside", &limits).is_err());
}
```

Path normalization is one check. Keep the extractor’s link, destination and cumulative size checks in place. Configure `VerificationPolicy` to check source retrieval, command, options and image. Review resolved image details, platform and digest before permitting execution. A tag can move.

The source provider can make network requests even when the Docker build has networking disabled. `--allow-build-network` changes the build policy. Scope private source headers to the intended URL. Choose `DockerBuildRunnerConfig` for Docker connection and pull behavior, or implement `ContractBuildRunner` to use a separate execution service. Preserve capability and limit evidence in custom adapters.

## Validate a proposed budget offline

Separate download, expansion, build and logging budgets. A small archive can expand to a much larger source tree. A short download deadline cannot limit a long compilation. Verify that application configuration passes the same check the constructor uses.

```rust
use stellar_colibri_verify::{
    BuildVerificationLimits, ContractBuildVerifier, ContractBuildVerifierOptions, Result,
    codes::BLDV_000, normalize_build_verification_limits,
};

fn main() -> Result<()> {
    let limits = BuildVerificationLimits {
        max_archive_bytes: 8 * 1024 * 1024,
        max_extracted_bytes: 64 * 1024 * 1024,
        max_file_bytes: 8 * 1024 * 1024,
        download_timeout_ms: 20_000,
        timeout_ms: 180_000,
        ..Default::default()
    };
    normalize_build_verification_limits(limits)?;
    let invalid = BuildVerificationLimits { cpus: 0, ..limits };
    assert!(invalid.validate().is_err());

    for budget in [
        BuildVerificationLimits { max_redirects: 0, ..limits },
        BuildVerificationLimits { max_log_bytes: 0, ..limits },
        BuildVerificationLimits { max_log_events: 0, ..limits },
    ] {
        budget.validate()?;
        assert!(normalize_build_verification_limits(budget).unwrap_err().is(BLDV_000));
        let options = ContractBuildVerifierOptions { limits: budget, ..Default::default() };
        assert!(matches!(ContractBuildVerifier::new(options), Err(e) if e.is(BLDV_000)));
    }
    Ok(())
}
```

`BuildVerificationLimits::validate` checks the core resource bounds. It permits zero redirect or log budgets for lower-level components. The verifier also applies [`normalize_build_verification_limits`](../reference/verifier/README.md#function-normalize_build_verification_limits). It rejects a zero in any of these three fields with `BLDV_000` before creating the adapters. A custom runner should report the limits it can enforce and reject a request when required isolation is unavailable.

## Check an image reference before resolution

```rust
use stellar_colibri_verify::{Result, parse_container_image_reference};

fn main() -> Result<()> {
    let digest = "0".repeat(64);
    let text = format!("registry.example.org/team/builder@sha256:{digest}");
    let parsed = parse_container_image_reference(&text)?;
    assert_eq!(parsed.registry, "registry.example.org");
    assert_eq!(parsed.repository, "team/builder");
    assert!(parse_container_image_reference("registry.example.org/team/builder:latest").is_err());
    Ok(())
}
```

The placeholder tests syntax only. It identifies no trusted builder and is never fetched. A digest-pinned reference still needs provenance, registry, image and command policy checks. Keep build networking disabled unless the reviewed recipe requires it and the environment can enforce the intended access. Keep host secrets, account keys and unrelated project files outside the build context.

When a policy rejects an input, capture the failing stage and rule. Correct the source, image or command selection and retain the original evidence. A policy failure gives no byte comparison result.

## Reference and examples

[`stellar_colibri_verify::core::policy`](../reference/verifier/core-policy.md) · [`stellar_colibri_verify::archive`](../reference/verifier/archive.md) · [`stellar_colibri_verify::providers::source`](../reference/verifier/providers-source.md) · [`stellar_colibri_verify::providers::image`](../reference/verifier/providers-image.md) · [`stellar_colibri_verify::runners`](../reference/verifier/runners.md)

[Reproduce a contract build](../../examples/build-verification/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
