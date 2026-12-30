# Verify Stellar Colibri

Run the commands here from the repository root. For application development, Rust and Cargo are enough. For the verification scripts, use Python 3.9 or newer and Git. The workspace selects its Rust version and components with [rust-toolchain.toml](../rust-toolchain.toml).

The normal Rust suite covers all four packages, including both library and CLI behavior. It uses local sockets, temporary files and a pseudo-terminal. It makes no public ledger writes. The Docker, public network and build-reproduction targets are marked ignored and have their own runners. Leave `COLIBRI_LIVE_ARCHIVE` unset for offline tests. Avoid running every ignored target together.

## GitHub Actions

The [CI workflow](../.github/workflows/ci.yml) runs on pull requests and pushes to branches other than `main`. The [release workflow](../.github/workflows/release.yml) calls the same checks on the exact commit pushed to `main` before it evaluates [publication eligibility](RELEASE.md).

Require the **Colibri CI** check on `main`. It reports the result of each job and fails if any required job fails, is cancelled or is skipped. Open the first unsuccessful job for the underlying logs. Only the `public` job may be skipped by default. To include public endpoint checks, run **Colibri SDK** manually with `public_reads` selected. A manual run cannot publish.

CI uses the same [Makefile](../Makefile) as a local checkout. Pull requests show `make test-unit` and `make test-integration` as separate steps. Pushes, including the release workflow, run `make test` for a combined summary. The compatibility matrix runs `make test-unit` and checks examples, generated bindings and independent consumers on Linux with Rust 1.93.0 and on macOS and Windows with stable Rust. The documentation, archive, coverage, proof, mutation and example checks have separate jobs. Use `make help` for the full command list.

## Everyday checks

Run from the SDK root. Use GNU Make, Cargo and rustup. The Rust test commands need no Python interpreter. On Windows use a shell with GNU Make available. Expect Cargo to fetch locked dependencies on a new machine.

```sh
make test-unit
make test-integration
make test
```

Choose one of the three. `make test-unit` runs the all-feature workspace suite including doctests. It covers native APIs, CLI behavior, local transports and offline fixtures. Cargo marks Docker and live tests as ignored in this phase. `make test-integration` runs the local service suites explicitly. `make test` runs both phases and stops on failure. Terminal output includes the running commands, individual verdicts, elapsed time and pass/fail totals.

### Automatic coverage

All three commands finish with a fresh coverage table. Each row shows the repository-relative source path and branch, function and line percentages. A dash means the file has no counters for that metric. The `All files` row uses total covered counters divided by total counters across the four production source directories. A value just below 100% appears as `<100` so rounding cannot hide a miss.

The build stage uses Cargo’s `--no-run` output to identify the current test and CLI binaries. It executes no tests. The runner instruments only workspace crates, runs the selected suite once and merges only this invocation’s LLVM profiles.

Quickstart and Docker run the exact test binaries from that workspace build. The runner selects each target by package, kind and name, then passes the prebuilt network tests to the `test-network` example with `--test-binary PATH`. This keeps the same CLI binaries available to LLVM through both phases of `make test`. Building individual packages midway can overwrite those binaries and make covered CLI files appear untested. Fixture preparation writes to a separate profile directory and contributes no hits.

| Command | Coverage inputs | Saved LLVM summary |
| --- | --- | --- |
| `make test-unit` | Workspace phase only | `target/test-coverage/test-unit.json` |
| `make test-integration` | Managed Quickstart and Docker phases only | `target/test-coverage/test-integration.json` |
| `make test` | Union of the two phases in this run | `target/test-coverage/test.json` |

The source set stays the same so a suite that touches only part of the SDK can show lower percentages. A failed suite still fails the command. When test verdicts are available the runner also prints partial coverage and saves it with a `.partial.json` suffix. CI uploads the suite reports as the `test-coverage` artifact.

To redisplay a saved table without building the SDK or running tests, use `make test-summary SUITE=test-unit`, `make test-summary SUITE=test-integration` or `make test-summary SUITE=test`. These are snapshots of the last successful run for that suite. They may predate local edits.

The first instrumented build takes longer. Cargo reuses it under `target/sdk-coverage-build`. Branch coverage requires Rust nightly 2026-08-21 with LLVM tools. The runner checks the repository’s quality toolchain and your installed rustup toolchains before installing it under `.local/quality/rustup`. This leaves your default toolchain unchanged. For offline use, cache the tools and dependencies, then set `CARGO_NET_OFFLINE=true`.

To run under your current Rust compiler, use `COLIBRI_TEST_TOOLCHAIN=active make test-unit` or the corresponding integration or combined command. The CI compatibility matrix uses this mode. Install `llvm-tools-preview` for that toolchain if missing. This mode reports region coverage in place of branch coverage. Focused file runs skip coverage collection. For CRAP, changed-line checks and HTML see [Coverage and CRAP](#coverage-and-crap).

### Run one file

```sh
make test-file FILE=stellar-colibri/tests/contracts/calls.rs
make test-file FILE=stellar-colibri/tests/contracts/calls.rs FILTER=invocation_value_and_receipt
make test-file FILE=stellar-colibri/tests/unit/memoize.rs
make test-file FILE=stellar-colibri/tests/quickstart/assets.rs FILTER=issued_lifecycle
```

Supply a test file under one of the four workspace crates. A target's `main.rs` selects that suite. A module selects its tests. An optional `FILTER` narrows the module to matching test names. A missing file or a selection with no tests fails. Quickstart files start the appropriate managed ledger. Public-read targets access external services. The public Testnet deployment target is excluded.

## Test the in-memory environment

The [environment guide](../docs/guides/environment.md) describes the protocol settings and simulated behavior. `make test-unit` includes its native tests. They exercise Colibri in process and through loopback, run real Wasm guests and compare protocol XDR against fixtures. The [payment fixture](../stellar-colibri-testkit/tests/fixtures/payment.json) captures a standalone Quickstart payment. The [storage guest](../stellar-colibri-testkit/tests/fixtures/storage.wat) can be rebuilt with `wasm-tools parse stellar-colibri-testkit/tests/fixtures/storage.wat -o stellar-colibri-testkit/tests/fixtures/storage.wasm`.

The [protocol 30 replay](../stellar-colibri-testkit/tests/unit/core_v30.rs) seeds only the initial entries in the [standalone fixture](../stellar-colibri-testkit/tests/fixtures/core-v30.json). It processes every signed envelope in sequence through the final counter read. Expect the Core result, fee debit and refund, ledger changes, events, return value, and all deterministic diagnostics to match. Only the wall-clock invocation duration is removed and independent changes within an operation are sorted. Preflight must match both the resource request XDR and the minimum fee. The mixed auction starts with separate accounts. It checks inclusion ledgers and charged result XDR for all six transactions at a limit of four classic operations and two Soroban transactions per close. Run `make test-file FILE=stellar-colibri-testkit/tests/unit/core_v30.rs` offline.

```sh
make test-file FILE=stellar-colibri-testkit/tests/unit/queue.rs
make test-file FILE=stellar-colibri-testkit/tests/environment.rs
```

The first command selects private queue tests. The second selects both native client paths. The usual per-command coverage report includes the environment crate. The full `make coverage` gate applies the same branch, changed-line and CRAP rules to its Rust sources. `make check-examples` runs the payment, contract, surge and loopback examples without Docker.

Run `make test-environment` to launch the existing SDK Quickstart test target against the simulator over HTTP. It supplies the server's network configuration only to the child process. A one-second ticker advances the ledger with the client's wall clock. Use `FILTER=sep41::` to run just one test module. This additional compatibility run reports the child test results without updating the coverage reports. The Docker suite continues to use the pinned Quickstart image.

The same offline suite replays [two public Mainnet transfers](../stellar-colibri-testkit/tests/fixtures/mainnet-fee-payer.json) from ledger 66,260,958. Core charged the shared payer 11,555 and 27,311 stroops before refunding 4,894 and 6,949. The second transfer extended a TTL. The test uses the recorded average state size to reproduce rent and compares the complete processing records after sorting independent operation changes and removing the machine-dependent invocation time.

The [offline profile tests](../stellar-colibri-testkit/tests/unit/profiles.rs) submit the same unsigned upload to the simulator for both public presets. The [recorded RPC quotes](../stellar-colibri-testkit/tests/fixtures/public-upload.json) pin the relevant rent window. Run `make test-file FILE=stellar-colibri-testkit/tests/unit/profiles.rs` to verify exact resource XDR, return value, state changes and minimum fee without the network.

Run `make test-env-networks` to compare protocol 30 on Testnet and Mainnet. This optional command uses public RPC reads and unsigned simulations. The normal unit, integration and coverage commands stay independent of those endpoints. The manual CI switch for public reads includes this comparison.

- [The comparison](../stellar-colibri-testkit/examples/compare-networks.rs) checks the header parameters and all stored XDR settings. The state-size window and eviction cursor move. Refresh them for the current sample and fail if a governance setting differs. Both upgrade-only delta entries must be absent.
- Compare the resource request, minimum fee, return data and authorization of an upload and native asset calls. Check the upload's state changes and the fee for an extension of the native instance's TTL. A boundary crossing triggers a fresh read of the rent window.
- Signed envelopes come only from closed ledger metadata. The replay reconstructs inputs locally for simple native payments and account creation. The asset-contract probe groups all transactions by fee payer in ledger processing order. It can replay a group if every member is a successful built-in call with reconstructible state. It imports prior TTL records alongside the contract data. After a manual close it compares each result, the original debits and refunds, events, XDR changes and deterministic counters. Time spent inside Core varies per machine and is excluded. No signed envelope is sent to a public endpoint.
- `make test-env-replay` fails if either network lacks an eligible confirmed asset call in the sample. The ordinary command prints a skip in that case. The ordinary command searches up to 17 recent ledgers per network. The strict command can continue searching for a complete asset-call group back to the start of the current pricing interval, which spans 64 ledgers. It reads at most two closed ledgers per request and stops once both replays succeed. If a provider is stale or the rent sample just changed, retry after further closes. For a genuine settings change, review the affected XDR entries and header, update source ledger IDs, and re-run the comparison. Do not silently replace the baseline or edit expected prices to fit.

The Wasm check is independent of the native Rust suites. Install Deno 2.9.6 and Node.js 22.11 or later, then run

```sh
rustup target add wasm32-unknown-unknown
rustup component add rust-src
cargo install --locked wasm-bindgen-cli --version 0.2.131
make check-env-host
make test-env-wasm
```

`make env-wasm` compiles `stellar-colibri-testkit` with `--features env --lib --crate-type cdylib` for Wasm. It builds the web module and TypeScript wrapper in `target/env-web` and raw Node bindings in `target/env-node`. Override `WASM_BINDGEN` and `DENO` for local tool paths. `make env-package` adds the compiled ES module, TypeScript declarations, license and [package usage guide](../stellar-colibri-testkit/typescript/README.md). `make test-env-wasm` runs [the TypeScript suite](../stellar-colibri-testkit/typescript/env_test.ts), the signed payment lesson and Node checks for both CommonJS and ES imports. The Stellar JS SDK uses its ordinary RPC client for account loading, payments, contract deployment and invocation. The server checks include shutdown, invalid ports, factory errors and 404 responses for removed Horizon routes. The pinned TypeScript compiler strictly checks the wrapper and the emitted declarations with the DOM and explicit resource management libraries. Rust and Node both load [the same pending payment](../stellar-colibri-testkit/tests/fixtures/portable-v1.json) and check its inclusion. Deno uses a frozen dependency lock, local read access to the package and counter fixture, and loopback network access. Coverage goes to `target/env-ts-coverage`. The 100% threshold covers handwritten `mod.ts` and `server.js`, including branches and functions. The broader Deno table also shows generated binding code. Rust instrumentation covers the engine separately.

### Reproduce the Soroban execution host

Preflight uses `soroban-simulation` 30.0.1. Its recording feature changes metering during enforcement. The [isolated manifest](../stellar-colibri-testkit/enforcing-host/Cargo.toml) builds the protocol 30 Core host 30.0.0 in its own Cargo workspace without recording. The native and TypeScript environments run the same [embedded guest](../stellar-colibri-testkit/src/env/soroban/invoke/protocol30.wasm) using fresh linear memory per invocation. The source and ABI are in [the invocation module](../stellar-colibri-testkit/src/env/soroban/invoke/guest.rs). There is no JavaScript service in the Rust execution path.

The release guest is built on Apple silicon with the pinned Rust toolchain, `rust-src` and `wasm-bindgen-cli`. Install `rust-src` before compiling the guest. It determines the source locations that Rust records in standard library diagnostics. If a previous build omitted it, use a fresh Cargo target directory for the rebuild. Run `make env-host` there after an intentional guest source or dependency change. `make check-env-host` rebuilds in the isolated workspace and compares every byte without overwriting the tracked module. CI checks the compiler host (`aarch64-apple-darwin`) and requires an exact match. Compiling for the same Wasm target on Linux x86-64 can produce different module bytes. Both systems run the client and metering tests on the shipped guest. Linux then regenerates the guest in its disposable checkout and repeats the tests. To try a local build elsewhere without changing the tracked file, use `make build-env-host` and inspect `target/host-bindings/colibri_protocol30_host_bg.wasm`.

Run `python3 -B verification/wasm_notices.py --write` after dependency updates and review [the generated notices](../stellar-colibri-testkit/src/env/soroban/invoke/THIRD_PARTY.txt). The Wasm workflow checks both outputs. The host and the TypeScript bindings remap absolute compiler, Cargo and project paths. The Node test checks the generated Wasm for local paths and replays the same Testnet and Mainnet quotes as Rust. Normal Rust consumers use the embedded bytes and need no Wasm build tools.

Use `make test-file FILE=stellar-colibri-testkit/tests/unit/enforcing.rs` for the isolated host tests. The file selector resolves this private module under `env::soroban::invoke::vm::tests`. The coverage inventory includes the host source, wire conversions and buffer. It fingerprints the isolated manifest, lockfile, module declarations, profiles and guest bytes. The complexity scanner accepts a literal `include_bytes!` path and rejects dynamic expressions. Use `make test-tools` to check the scanner controls. `make coverage` enforces the standard 100% line, function, branch, region and changed-line requirements and the CRAP ceiling of 15.

## Integration profiles

Start Docker and check `docker info`. Use a dedicated Docker environment for contract builds. The [test runner](quality/src/bin/sdk-tests/main.rs) reuses local images after looking up their exact digests. If absent it pulls the reviewed images. It gives the Quickstart image a dedicated local tag, leaving `latest` unchanged. Each ledger uses its own name, waits for readiness and is torn down after the child exits. Allow several minutes for first builds. A forced process kill may leave a container behind.

| Phase | Scope |
| --- | --- |
| SDK Quickstart | Accounts, contracts, authorization, ledger queries, pipelines, assets, markets, signing, plugins and streams on a disposable ledger |
| Testkit | Docker discovery, lifecycle, restart, borrowing and cleanup |
| Verifier Docker | Reproducible builds, isolation, timeouts, failure handling and source downloads |
| Verifier Quickstart | Local deployment, rebuilding by hash or contract ID and upgrades |

For just the first phase run `make test-quickstart`. The underlying Rust [test-network runner](../stellar-colibri-testkit/examples/test-network.rs) lives in the testkit and launches the runtime's `quickstart` target. It also accepts `--verify-builds` for the verifier. Use `cargo run --locked -p stellar-colibri-testkit --example test-network -- --hold` to inspect a network interactively. Press Ctrl-C to destroy it.

`make prepare-builds` verifies the two archives in `.local/build` and downloads missing files. Integration tests do this automatically. On a checksum failure, inspect the named file and move it aside before retrying. Registry and source downloads may still be necessary with cached images. All deployments in the automated suite stay on the private ledger.

`make test-public` additionally exercises the archive, public RPC, GET, simulation and public source profiles. Those tests depend on endpoint availability and rate limits. The [public Testnet deployment](../stellar-colibri-verify/tests/testnet/main.rs) is a separately guarded manual operation.

### Recorder reports

Use the same selectors when you need a permanent record. Start Docker for the demo, the combined suite or a Quickstart file.

```sh
make test-recorder-demo
make test-record
make test-record FILE=stellar-colibri/tests/contracts/calls.rs FILTER=invocation_value_and_receipt
make test-recorder-tooling
```

The demo records Quickstart activity, including a read and a signed transfer. `make test-record` wraps `make test` or the selected file. It streams Cargo progress, prints a summary and writes `report.html`, `report.json` and the raw fragments under a fresh directory in `target/recordings`. The report includes native test verdicts and detailed SDK observations where tests opt in. A failed test still fails the command. `make test-recorder-tooling` checks the recorder itself without Docker.

To regenerate reports from one run, pass the printed directory to `make test-record-merge DIR=target/recordings/<run>`. In a manual **Colibri SDK** workflow, select `record_evidence` to run both suites through the recorder and save the results as a workflow artifact. Review the reports for sensitive data before sharing.

## Examples and generated clients

```sh
make check-bindings
make check-examples
make test-examples
make test-public-examples
make check-fixtures
```

The first commands verify generated Rust clients and run the offline lessons. The local examples run on a managed ledger. Public examples perform reads and download sources for local builds. The fixture check installs pinned guest tooling and verifies Wasm and XDR digests. See the [example guide](../examples/README.md) for the behavior of individual lessons.

## Coverage and CRAP

```sh
make coverage
make coverage-summary
make check-coverage
make check-crap
make coverage-stable
```

`make coverage` runs the all-feature workspace suite under nightly LLVM instrumentation without Docker. It prints per-file percentages, covered, total and missed counts, maximum CRAP and maximum complexity. This gate excludes the Quickstart and public network suites. The [automatic suite summaries](#automatic-coverage) have no minimum percentage requirement.

The first run installs missing verification tools under `.local/quality`. It uses `cargo-llvm-cov 0.9.4`, nightly Rust `2026-08-21` and LLVM tools for branch instrumentation. The stable run independently checks lines, functions and regions using the pinned workspace compiler. Use `CARGO_NET_OFFLINE=true make coverage` after caching the dependencies.

| Command | Result |
| --- | --- |
| `make coverage-summary` | Print the last completed report without rerunning tests. A changed source or test invalidates the report. |
| `make check-coverage` | Verify the existing LLVM data, branch outcomes and changed lines. |
| `make check-crap` | Recalculate per-function complexity and CRAP from the existing coverage. |
| `make coverage-html` | Run a fresh measurement and print the path to `target/coverage/html/index.html`. |
| `make coverage-lcov` | Run a fresh measurement and print the path to `target/coverage/lines.lcov`. |
| `make test-coverage` | Run the reporting and gate tests without collecting coverage. |

One `make coverage` already produces both files. Stable reports go to `target/stable-coverage`.

- [The inventory](inventory.py) requires LLVM to report every executable Rust production source in the four packages. Tests, examples, generated clients, verification programs and dependencies are outside this metric. Nine declaration-only modules are explicitly inventoried. Adding executable content there requires review. The source scanner rejects disabled instrumentation.
- The gate requires **100% of instrumented lines, functions, regions and branch outcomes** in the nightly JSON, per file and overall. [The raw check](branches.py) independently examines source intervals and both outcomes at each branch location, including async paths. Equivalent compiler instantiations share source positions. Individual generic instantiations and MC/DC do not have a percentage gate.
- LCOV independently supplies line locations. Its export omits functions and branches because the pinned Apple Silicon exporter can fail on async branch records. The full LLVM JSON remains authoritative for those measurements.
- [Patch coverage](patch_coverage.py) uses the merge base of `origin/main` by default. Set `--base REF` for another comparison. Local mode includes untracked production files. CI uses `--committed`. Every changed line with a counter must execute. The report separately counts changed source lines that have no counter.
- [The Rust scanner](quality/src/main.rs) uses `syn` to measure decisions before macro expansion. Functions, implemented methods and closures start at one. It counts conditional branches, loops, `let-else`, `?`, Boolean short circuits, additional match arms and guards. It also handles `matches!`, the local `active!` guard, `tokio::select!` branches and nested JSON expressions. An async block belongs to its enclosing body. Nested functions and closures receive separate scores. General macro templates remain opaque.
- [The CRAP calculation](quality.py) uses the executed fraction `L` of instrumented source lines in each function span. For complexity `C` the score is `C² × (1 − L)³ + C`. Both `C` and this line-based CRAP proxy must be **at most 15**. Overlapping spans can share counters. The single compiler-unreachable `match self {}` on `Infallible` is checked by its exact implementation and scored with zero coverage. Any additional unmeasured function fails the gate.

Read `summary.json`, `llvm.json` and `lines.lcov` for the counts and raw locations. The nightly run also emits `crap.json` and `patch.json`. These metrics cannot establish all-path correctness.

## Formal checks and mutation controls

```sh
python3 -B verification/formal.py --audit
make formal
make mutations
```

The audit checks the proof inventory without running solvers. Setup uses `curl`, `unzip`, Rust and pinned tool distributions in `.local/formal`. Subsequent full checks can use `python3 -B verification/formal.py --jobs 2`. The [setup code](proof_tools.py) lists supported hosts and archive hashes. The full result is `target/formal/summary.json`. Kani uses its default SAT solver for 30 harnesses and Z3 4.14.1 for one additional arithmetic check. Z3 ships in the pinned Dafny distribution, which `--setup` provisions even with `--rust-only`. When provisioning the tools manually, put the exact Z3 version on `PATH`. Use `--rust-only`, `--models-only` or `--proofs-only` for development. Partial runs do not substitute for the complete proof and control suite.

| Check | Scope | Boundary |
| --- | --- | --- |
| [Kani 0.68.0](proofs/lib.rs) | 31 harnesses directly import production decisions for amounts, prices, fees, resources, TOIDs, authorization, stream progress, deadlines, channel leases and Wasm equality. | Symbolic inputs use the Rust types and stated harness assumptions. The SMT check matches the quotient and remainder rule for every clamped instruction product by using one unit and an arbitrary rate. A separate SAT check covers every unit and rate for saturation. Another compares the direct ceiling formula at the first and last 65,536 metered values. Artifact checks cover all length pairs through eight bytes and two differing positions in sixteen bytes. |
| [Dafny 4.11.0](models/) | Nine mathematical models and 41 lemmas include ordering, arithmetic bounds, FIFO admission, expiry, checkpoint and submission rules, owned Docker IDs and exact artifact selection. | Properties of the written models. No automatic refinement proof connects the entire async Rust implementation to those models. |
| [Proof controls](proof_controls.py) | A deliberate change must break each Kani harness and 17 separate model changes must invalidate specified claims. | A missing solver, compile error or unrelated failure is insufficient. |
| [Runtime mutations](runtime_mutations.py) | Each change in the [mutation catalog](runtime-mutants.jsonl) is enabled in isolation in a temporary source copy. | The named baseline test must pass and then fail under that exact change. A timeout, compiler failure or unrelated failing test does not count. Results are in `target/mutation/report.json`. |

These proofs cover selected properties of the SDK. They do not verify network behavior, Docker isolation, third-party code, cryptographic primitives or an arbitrary deployed contract.

## Architecture, dependency and distribution checks

```sh
make check-format lint
make check
make test-tools
make check-consumers
make check-packages
```

The [architecture gate](architecture.py) checks the reviewed crate boundary, resolved dependencies, runtime imports, docs policy and absence of runtime feature flags. It checks the testkit with and without its optional `env` feature. The [consumer experiment](consumers/README.md) builds independent applications. [Distribution verification](distribution.py) checks all four archives and builds an application against the unpacked bytes. It never uploads a crate. See [the release procedure](RELEASE.md) for committed provenance and the protected merge workflow.

Use `cargo-audit 0.23.0` and `python3 -B verification/advisories.py` for the dependency gate. Set `CARGO_AUDIT` to the executable if it is outside `PATH`. The scan needs the RustSec database and registry. It inventories every lockfile, including those in examples.

The gate blocks vulnerabilities, unsound packages and yanked versions in maintained builds. It displays maintenance notices separately. For example, the baseline lockfiles include `chrono 0.4.46`, which has an [unmaintained notice](https://rustsec.org/advisories/RUSTSEC-2026-0543.html). On 2026-12-20, `cargo tree --locked --workspace --all-features --target all -i chrono` found no active dependency path in the SDK, example applications, generated consumer or verification consumers. Repeat that check in each workspace after changing dependencies.

**Testkit 1.1.0 exception.** Use disposable test keys only. Never pass production secrets to the in-memory environment. The protocol 30 Soroban host depends on `crypto-bigint 0.5.5`, which has a [timing advisory](https://rustsec.org/advisories/RUSTSEC-2026-0387.html). RustSec recommends upgrading to 0.7.9 or later. The host resolves to `elliptic-curve 0.13.8`, which selects `crypto-bigint 0.5.x`. The runtime and default Testkit exclude the affected version.

The audit keeps the original reports and prints a warning for [RUSTSEC-2026-0387](https://rustsec.org/advisories/RUSTSEC-2026-0387.html). It accepts that finding only for the reviewed crates.io checksum and exact workspace, example and isolated Testkit host lockfile digests. Cargo checks the dependency trees on all targets. The affected package must appear under the optional Testkit environment, the environment example and its isolated protocol host. It must stay absent from the default workspace, all features of the other packages and all other examples. New findings and yanked releases still block publication.

After a dependency change, inspect each affected workspace with `cargo tree --locked --workspace --all-features --target all -i crypto-bigint@0.5.5` and run the full audit. Remove the exception when the host supports the fix. A changed lockfile with the finding requires a fresh review. Never add the advisory to a global ignore list.

**Historical fixture limitation.** Five upstream guest contract locks reproduce exact example Wasm and retain known advisories and yanked versions. These include findings against `crypto-bigint`, `curve25519-dalek`, `heapless` and `serde_json` and yanked versions of `serde` and `pin-project-lite`. [The audit rules](advisories.py) permit only the recorded finding and version on a byte-identical upstream snapshot. New findings or changed guest locks require review. Keep these guests as reproduction fixtures. For a new contract, resolve maintained dependencies and review the resulting build separately.

## SDK documentation

Open the [guide](../docs/README.md) or [API reference](../docs/reference/README.md) directly in Markdown. For native Rust documentation use `make docs`. This enables all workspace features, including the optional Testkit environment.

The book checker uses Python 3.9+, the workspace toolchain and the `nightly-2026-08-21` rustdoc JSON toolchain. Install it once with `rustup toolchain install nightly-2026-08-21 --profile minimal`. It looks for the local quality toolchain first, then the normal rustup installation. Run these commands at the repository root with those tools provisioned.

```sh
make check-docs
make test-docs
make check-examples
```

Open `target/guide/index.html` directly. Search accepts a guide phrase, section heading, symbol, module path or error code. For example, search for `Advance just the clock` to jump to the time-only example. Press `/` to open it, use the arrow keys to move and press Enter to follow a result. If the browser blocks clipboard access, the copy button selects the code for manual copying. The generated site uses relative links to source and examples in the checkout. It needs no server.

- Edit task guides in `docs/guides` and the landing page in `docs/README.md`. Show a complete program with an expected result. Mark offline programs `rust` and caller-supplied helpers or service examples `no_run`. The checker runs the former and type-checks the latter. The local book uses the same fences to label each block. It generates a fresh counter package in a temporary directory for the consumer example.
- Edit API descriptions in the Rust source. The generator combines public paths from rustdoc JSON with stable declarations. It keeps aliases, specialized methods, same-name fields, variant payloads and source locations. Update `verification/book/topics.py` for navigation or external imports and `recovery.py` for new error contexts.
- Run `python3 -B verification/book/build.py --write --html` to refresh `docs/SUMMARY.md` and `docs/reference` after a deliberate change. Review the Markdown diff. Without `--write` the checker fails on stale output. A new public API still requires review of the [public Rust path snapshot](book/public-paths.txt).
- Use `python3 -B verification/book/snippets.py` for a fast check of just the task guide examples. The package READMEs have their own Cargo doctests. Check `cargo test --locked -p stellar-colibri-testkit --doc` as well to catch accidental dependencies on `env` in the default build.
- For a focused Testkit example, use [the environment index](../examples/environment/README.md). Keep the program in `examples/environment`, register a named binary in its `Cargo.toml` and list the lesson and expected result in the README. Update `verification/examples.json` and the matching inventory checks in `verification/examples.py` and `verification/examples_unit_test.py`. Run `make check-examples` to exercise the offline set.
