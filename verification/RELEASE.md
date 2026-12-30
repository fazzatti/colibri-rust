# Release Stellar Colibri

The [release marker](release.json) controls publication for all four crates. With `ready` set to `false`, ordinary merges cannot publish a release. Publication runs through the protected merge workflow.

## Prepare the repository

1. After the first PR run, protect `main` in `fazzatti/colibri-rust`. Require pull requests, an up-to-date branch and the **Colibri CI** status check from GitHub Actions. This [check](../.github/workflows/ci.yml) covers the full matrix and the other required jobs. Keep the workflow files, release helpers, source snapshots and dependency updates under review. The release guard requires GitHub to report a protected ref and a merged PR whose merge commit is the current head of `main`.
2. Create a GitHub Actions environment named `release`. Select **Selected branches and tags**, add a **Branch** rule for exactly `main` and leave tags disabled. Configure reviewers only if an additional approval after merge is intended. Only the publish job requests an identity token. Only the last job can write the GitHub release.
3. Check that the four intended crate names are available before arming 1.0.0. The initial upload needs a crates.io credential authorized for first publication. Store it as the `CARGO_REGISTRY_TOKEN` secret in the `release` environment. Keep credentials out of the checkout, logs, pull requests and build artifacts. A pre-existing registration of one of the names is a blocker unless it is the verified output of the same release.
4. Once the first release has finished, configure a [crates.io trusted publisher](https://crates.io/docs/trusted-publishing) on **each** package for `fazzatti/colibri-rust`, workflow `release.yml` and environment `release`. Remove and revoke the bootstrap credential. Updates use the pinned [Rust authentication action](https://github.com/rust-lang/crates-io-auth-action) to obtain short-lived credentials.

No repository settings, crate names, publisher credentials or remote Actions runs are provisioned by the local verification scripts.

## Check the candidate

Use the [verification guide](README.md) and run `make test` before requesting release. Preview the packages without credentials.

```sh
make check
make check-packages
```

The preview writes `target/distribution/package/*.crate`. It uses a temporary, non-Git workspace with an allowlist of package inputs. It checks archive contents, normalized dependencies, dependency checksums, target lists, licenses, READMEs, provenance and a separate application built against all four unpacked archives. Add `--offline` when the registry metadata and all locked crates are already cached. Offline mode compiles the checked archives with local path overrides.

Run `python3 -B verification/distribution.py --committed` from a clean checkout for the release check. [The packaging code](distribution.py) compares each original input with the current Git tree and records the full algorithm and commit in `COLIBRI_PROVENANCE.json`. It accepts full SHA-1 or SHA-256 Git IDs. A preview records no revision. Both modes include file digests for the original sources, manifests, toolchain and workspace lock. A local preview cannot be used for the release.

For 1.1.0 the in-memory ledger ships in `stellar-colibri-testkit` behind its `env` feature.
The release updates the same four packages with their existing trusted publishers.
The distribution consumer enables `env`, funds an account, and checks the balance on a fork.
The architecture check also resolves the default testkit graph and rejects a Soroban host dependency there.
Review the [Testkit 1.1.0 dependency exception](README.md) and the raw audit reports before merging. Keep the advisory warning in release notes. Use only disposable test keys.

## Prepare the merge

- Keep one stable `major.minor.patch` version across all four packages in [Cargo.toml](../Cargo.toml). Update the exact internal dependencies, example and consumer manifests, generated package references and affected lockfiles together.
- Describe the changes for each package under the new version at the top of [CHANGELOG.md](../CHANGELOG.md). Review API compatibility for every crate. A breaking change in one package can affect the whole versioned group.
- Set the same version in `verification/release.json`. Change `ready` to `true` **only in the release PR**. A new ready version or a transition from false to true requests publication. Leaving a released version marked ready during an unrelated merge does not request another upload.
- Merge after review. Keep the head of `main` stable while the workflow runs. The [workflow](../.github/workflows/release.yml) repeats CI for the exact pushed commit. It skips forced updates, deletion events, other repositories and ordinary changes. The [release guard](release.py) checks ancestry, the merged PR, the protected remote head and absence of the new version tag. A first push without a valid previous commit cannot release.

## What the workflow verifies

1. The review job must approve a version change or an explicitly armed candidate. The publish job repeats the checks after environment approval.
2. The job rebuilds all four archives and resolves dependencies in order. `stellar-colibri` is the runtime. Both `stellar-colibri-bindgen` and `stellar-colibri-testkit` depend on it. `stellar-colibri-verify` also uses the testkit. Only missing, eligible packages go to Cargo. Unexpected state, a conflicting checksum or a yanked version halts the release.
3. A separate job waits for registry propagation, downloads the archives and compares the complete bytes with a fresh reconstruction. It then builds and runs a clean consumer using the registry. The documentation check waits for the exact versions on docs.rs.
4. The final job rechecks registry bytes, the head and tag before asking GitHub to create the versioned release from the reviewed change notes.

If a job fails after one or more uploads, inspect the run before retrying. Retrying the same workflow at the same protected head accepts only byte-identical existing packages with the expected dependency chain and provenance. Never overwrite or relabel an existing version. If `main` has advanced, a tag exists or any published bytes differ, inspect the resulting registry state and prepare a separately reviewed recovery. A passing local check cannot establish the repository's remote settings, registry permissions or the availability of a package name.
