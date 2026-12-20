# Limit source, image and Docker access

A source build executes code. Use an isolated environment with a disposable workspace and no ambient credentials for unfamiliar inputs. Source retrieval, image resolution and container networking are separate decisions.

## Bound the work before execution

```rust
use stellar_colibri_verify::{ContractBuildVerifierOptions, Result, core::BuildVerificationLimits};

fn bounded() -> Result<ContractBuildVerifierOptions> {
    let limits = BuildVerificationLimits {
        timeout_ms: 120_000,
        max_redirects: 0,
        ..Default::default()
    };
    limits.validate()?;
    Ok(ContractBuildVerifierOptions {
        limits, allow_build_network: false, ..Default::default()
    })
}
```

| Default budget | Limit |
| --- | --- |
| Archive, expanded tree, single file, Wasm | 50 MiB, 512 MiB, 128 MiB, 64 MiB |
| Entries and path length | 20,000 and 512 |
| Redirects and download timeout | 5 and 30,000 ms |
| Build timeout, memory, CPUs and processes | 600,000 ms, 4 GiB, 2 and 512 |
| Retained logs and events | 1 MiB and 256 events |

Zero redirects or retained log events is meaningful. Keep required resource limits positive. Check the [limit fields](../reference/verifier/core.md#struct-buildverificationlimits) for units.

## Screen paths and choose providers

```rust
use stellar_colibri_verify::{archive::normalize_archive_path, core::BuildVerificationLimits};

let limits = BuildVerificationLimits::default();
assert!(normalize_archive_path("../outside", &limits).is_err());
```

Path normalization is one check. Keep the extractor’s link, destination and cumulative size checks in place. Configure `VerificationPolicy` to check source retrieval, command, options and image. Review resolved image details, platform and digest before permitting execution. A tag can move.

The source provider can make network requests even when the Docker build has networking disabled. `--allow-build-network` changes the build policy. Scope private source headers to the intended URL. Choose `DockerBuildRunnerConfig` for Docker connection and pull behavior, or implement `ContractBuildRunner` to use a separate execution service. Preserve capability and limit evidence in custom adapters.

## Reference and examples

[`stellar_colibri_verify::core::policy`](../reference/verifier/core-policy.md) · [`stellar_colibri_verify::archive`](../reference/verifier/archive.md) · [`stellar_colibri_verify::providers::source`](../reference/verifier/providers-source.md) · [`stellar_colibri_verify::providers::image`](../reference/verifier/providers-image.md) · [`stellar_colibri_verify::runners`](../reference/verifier/runners.md)

[Reproduce a contract build](../../examples/build-verification/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
