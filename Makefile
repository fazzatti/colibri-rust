# Shared by local developers and GitHub Actions. Run from the repository root.
.DEFAULT_GOAL := help
CARGO ?= cargo
PYTHON ?= python3
QUALITY := verification/quality/Cargo.toml
COVERAGE := target/coverage
export FILE FILTER

.PHONY: help test test-unit test-integration test-quickstart test-file test-public test-summary prepare-builds
help: ## Show available commands
	@awk 'BEGIN {FS = ":.*## "} /^[a-z][-a-z]+:.*## / {printf "  make %-21s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

test: ## Run both suites and print their combined coverage
test-unit: ## Run workspace tests and doctests without Docker and print coverage
test-integration: ## Run SDK E2E, Docker lifecycle, contract builds and deployment checks with coverage
test-quickstart: ## Run just the SDK against a disposable Quickstart ledger
test-file: ## Run one file with FILE=stellar-colibri/tests/contracts/calls.rs [FILTER=name]
test-public: ## Opt into live archive, public RPC and source reads
test test-unit test-integration test-quickstart test-file test-public prepare-quickstart prepare-integration:
	$(CARGO) run --locked --manifest-path $(QUALITY) --bin sdk-tests -- $@

SUITE ?= test-unit
test-summary: ## Redisplay a saved table with SUITE=test-unit, test-integration or test
	$(CARGO) run --locked --manifest-path $(QUALITY) --bin sdk-tests -- report "target/test-coverage/$(SUITE).json"

prepare-builds: ## Fetch and verify the pinned build fixtures
	$(CARGO) run --locked -p stellar-colibri-verify --example prepare-builds

.PHONY: test-record test-record-merge test-recorder-demo test-recorder-tooling
test-record: ## Record both suites, or one FILE with optional FILTER, as JSON and HTML
	$(CARGO) run --locked -p stellar-colibri-testkit --bin colibri-recorder -- run --summary --html --out "target/recordings/$$(date +%Y%m%d-%H%M%S)-$$$$" -- $(MAKE) $(if $(FILE),test-file,test)

test-recorder-demo: ## Record a Quickstart read and signed transfer
	$(MAKE) test-record FILE=stellar-colibri/tests/quickstart/recorder.rs

test-recorder-tooling: ## Test the recorder, its CLI and report aggregation
	$(CARGO) test --locked -p stellar-colibri-testkit --test recorder

test-record-merge: ## Aggregate recorder fragments with DIR=target/recordings/<run>
	@test -n "$(DIR)" || { echo 'Pass DIR=target/recordings/<run>'; exit 2; }
	$(CARGO) run --locked -p stellar-colibri-testkit --bin colibri-recorder -- aggregate "$(DIR)" --html
	@echo "Report saved in $(DIR)/report.html"

.PHONY: check check-format lint test-tools test-docs check-docs docs docs-errors
check: ## Check all workspace targets and verify the release configuration and architecture
	$(CARGO) check --locked --workspace --all-features --all-targets
	$(PYTHON) -B verification/release.py check
	$(PYTHON) -B verification/catalog.py
	$(PYTHON) -B verification/architecture.py
	$(PYTHON) -B verification/compile-fail/check.py

check-format: ## Check Rust source formatting
	$(CARGO) fmt --all --check
	$(CARGO) fmt --manifest-path $(QUALITY) --check
	$(CARGO) fmt --manifest-path $(ENV_HOST) --check
	$(CARGO) fmt --manifest-path verification/proofs/Cargo.toml --check

lint: ## Run Clippy on the SDK and development tools
	$(CARGO) clippy --locked --workspace --all-features --all-targets -- -D warnings
	$(CARGO) clippy --locked --manifest-path $(QUALITY) --all-targets -- -D warnings
	$(CARGO) clippy --locked --manifest-path $(ENV_HOST) --target-dir target --all-targets -- -D warnings

test-tools: ## Test the verification, release, coverage and documentation tools
	$(CARGO) test --locked --manifest-path $(QUALITY)
	$(PYTHON) -B -m unittest discover -s verification -p '*_unit_test.py'

test-docs: ## Run all workspace doctests
	$(CARGO) test --locked --workspace --all-features --doc

check-docs: ## Check Rustdoc, the full guide, Rust examples, links and search
	CARGO_TARGET_DIR="$(CURDIR)/target/guide-build" $(PYTHON) -B verification/book/build.py --html
	$(PYTHON) -B -m unittest discover -s verification -p 'docs_unit_test.py'

docs: ## Generate and open the SDK Rustdoc
	$(CARGO) doc --locked --workspace --all-features --no-deps --open

docs-errors: ## Regenerate the SDK error catalog and guide
	$(PYTHON) -B verification/catalog.py --write
	$(PYTHON) -B verification/book/build.py --write --html

.PHONY: coverage coverage-stable coverage-summary coverage-html coverage-lcov check-coverage check-crap test-coverage
coverage: ## Run branch coverage, CRAP and changed-line checks and generate HTML and LCOV
	$(PYTHON) -B verification/coverage.py --setup $(if $(filter true,$(GITHUB_ACTIONS)),--committed)
	$(MAKE) coverage-summary

coverage-stable: ## Run a second coverage pass with the pinned stable compiler
	$(PYTHON) -B verification/coverage.py --setup --stable

coverage-summary: ## Print the last full branch coverage and CRAP report without rerunning tests
	$(PYTHON) -B verification/coverage.py --summary
	$(CARGO) run --locked --manifest-path $(QUALITY) --bin sdk-tests -- report "$(COVERAGE)/llvm.json"

coverage-html: ## Generate fresh coverage and show the HTML report location
	$(MAKE) coverage
	@echo "Open $(CURDIR)/$(COVERAGE)/html/index.html"

coverage-lcov: ## Generate fresh coverage and show the LCOV file location
	$(MAKE) coverage
	@echo "$(CURDIR)/$(COVERAGE)/lines.lcov"

check-coverage: ## Verify the current LLVM results and executed branches
	$(PYTHON) -B verification/coverage.py --check

check-crap: ## Recalculate complexity and CRAP from the current coverage files
	$(PYTHON) -B verification/coverage.py --crap

test-coverage: ## Test branch, patch and CRAP analysis
	$(PYTHON) -B -m unittest discover -s verification -p 'coverage_report_unit_test.py'
	$(PYTHON) -B -m unittest discover -s verification -p 'branches_unit_test.py'
	$(PYTHON) -B -m unittest discover -s verification -p 'patch_coverage_unit_test.py'
	$(PYTHON) -B -m unittest discover -s verification -p 'quality_unit_test.py'

.PHONY: check-bindings check-examples test-examples check-consumers formal mutations check-packages
check-bindings: ## Verify the generated Rust clients
	$(CARGO) run --locked -p stellar-colibri-bindgen --example refresh-clients -- --check

check-examples: ## Verify the lesson index and run offline examples
	$(PYTHON) -B verification/examples.py --docs --run offline

test-examples: prepare-quickstart ## Run the local Quickstart examples
	COLIBRI_QUICKSTART_IMAGE=colibri-tests-ba6e77efbf5f $(PYTHON) -B verification/examples.py --run local --cached

check-consumers: ## Measure independent consumers, bandwidth and allocations
	$(PYTHON) -B verification/consumers.py --measure --throughput

formal: ## Verify the Rust harnesses, mathematical models and negative controls
	$(PYTHON) -B verification/formal.py --setup --jobs 2

mutations: ## Run the runtime mutation suite
	$(PYTHON) -B verification/runtime_mutations.py

check-packages: ## Build archives and run an isolated consumer without publishing
	$(PYTHON) -B verification/distribution.py $(if $(filter true,$(GITHUB_ACTIONS)),--committed)

.PHONY: check-fixtures prepare-quickstart prepare-integration test-public-examples
check-fixtures: ## Reproduce the guest Wasm and check embedded interfaces
	rustup target add wasm32v1-none
	$(PYTHON) -B examples/contracts.py --setup --check

test-public-examples: prepare-integration ## Run public reads and build examples against local Docker
	$(PYTHON) -B verification/examples.py --run public
	COLIBRI_QUICKSTART_IMAGE=colibri-tests-ba6e77efbf5f $(PYTHON) -B verification/examples.py --run builds --cached --prepared

# The Rust client does not depend on these tools. Build the environment for
# TypeScript separately to keep the native test suites Rust-only.
WASM_BINDGEN ?= wasm-bindgen
DENO ?= deno
ENV_WASM := target/wasm32-unknown-unknown/release/stellar_colibri_testkit.wasm
ENV_TYPESCRIPT := stellar-colibri-testkit/typescript
ENV_COMPILER = $(DENO) run --check --no-prompt --frozen --lock=$(ENV_TYPESCRIPT)/deno.lock '--allow-env=TSC_*,NODE_ENV,NODE_INSPECTOR_IPC,VSCODE_INSPECTOR_OPTIONS'

# Keep machine-specific source paths out of the embedded host and both JS builds.
ENV_WASM_FLAGS = --remap-path-prefix=$$HOME=/home/build --remap-path-prefix=$(CURDIR)=/colibri --remap-path-prefix=$${CARGO_HOME:-$$HOME/.cargo}=/cargo --remap-path-prefix=$$(rustc --print sysroot)=/rust
ENV_HOST := stellar-colibri-testkit/enforcing-host/Cargo.toml
ENV_GUEST := stellar-colibri-testkit/src/env/soroban/invoke/protocol30.wasm
ENV_GENERATED := target/host-bindings/colibri_protocol30_host_bg.wasm
# Feature unification with preflight would enable recording in the enforcing
# host and change the instruction counts of writes. Build it in isolation.
.PHONY: build-env-host env-host check-env-host
build-env-host:
	@test -d "$$(rustc --print sysroot)/lib/rustlib/src/rust/library" || { echo 'Install rust-src for reproducible diagnostics with rustup component add rust-src'; exit 1; }
	@test "$$($(WASM_BINDGEN) --version)" = 'wasm-bindgen 0.2.131' || { echo 'Install wasm-bindgen-cli 0.2.131'; exit 1; }
	CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="$(ENV_WASM_FLAGS)" \
		$(CARGO) build --locked --manifest-path $(ENV_HOST) --lib --release --target-dir target --target wasm32-unknown-unknown
	$(WASM_BINDGEN) --target web --remove-name-section --remove-producers-section --no-typescript --out-dir target/host-bindings target/wasm32-unknown-unknown/release/colibri_protocol30_host.wasm

env-host: build-env-host ## Rebuild the pinned Soroban execution host after changes
	cp $(ENV_GENERATED) $(ENV_GUEST)

check-env-host: build-env-host ## Compare release bytes on aarch64-apple-darwin
	cmp $(ENV_GENERATED) $(ENV_GUEST)

.PHONY: env-wasm env-package test-env-wasm
env-wasm: ## Build the ES module, TypeScript API and Node CommonJS bindings
	@test "$$($(WASM_BINDGEN) --version)" = 'wasm-bindgen 0.2.131' || { echo 'Install wasm-bindgen-cli 0.2.131'; exit 1; }
	CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="$(ENV_WASM_FLAGS)" \
		$(CARGO) rustc --locked --lib --crate-type cdylib --release --target-dir target --target wasm32-unknown-unknown -p stellar-colibri-testkit --features env
	$(WASM_BINDGEN) --target web --remove-name-section --remove-producers-section --out-name stellar_colibri_env --out-dir target/env-web $(ENV_WASM)
	$(WASM_BINDGEN) --target nodejs --remove-name-section --remove-producers-section --out-name stellar_colibri_env --out-dir target/env-node $(ENV_WASM)
	cp $(ENV_TYPESCRIPT)/mod.ts $(ENV_TYPESCRIPT)/server.js $(ENV_TYPESCRIPT)/server.d.ts target/env-web/
	printf '%s\n' '{"type":"module","private":true}' > target/env-web/package.json

env-package: env-wasm ## Add JavaScript and type declarations for local package imports
	$(DENO) check --frozen --lock=$(ENV_TYPESCRIPT)/deno.lock target/env-web/mod.ts
	lib="$$($(ENV_COMPILER) $(ENV_TYPESCRIPT)/package.ts --lib-dir)" && \
		$(ENV_COMPILER) --allow-read="target/env-web,Cargo.toml,$$lib" --allow-write=target/env-web $(ENV_TYPESCRIPT)/package.ts
	cp stellar-colibri-testkit/LICENSE stellar-colibri-testkit/src/env/soroban/invoke/THIRD_PARTY.txt $(ENV_TYPESCRIPT)/README.md target/env-web/

test-env-wasm: env-package ## Exercise the host and TypeScript bindings with Node and Deno
	$(DENO) test --lock=$(ENV_TYPESCRIPT)/deno.lock --frozen --coverage=target/env-ts-coverage --allow-read=target/env-web,examples/contract/contract --allow-net=127.0.0.1 $(ENV_TYPESCRIPT)/env_test.ts
	$(DENO) coverage target/env-ts-coverage --include='env-web/(mod\.ts|server\.js)$$' --threshold=100
	$(DENO) run --check --lock=$(ENV_TYPESCRIPT)/deno.lock --frozen --allow-read=target/env-web examples/environment/payment.ts
	node $(ENV_TYPESCRIPT)/node_test.cjs
	node $(ENV_TYPESCRIPT)/package_test.mjs
	$(DENO) check --frozen --lock=$(ENV_TYPESCRIPT)/deno.lock examples/environment/server.mts
	node --experimental-strip-types examples/environment/server.mts

.PHONY: test-environment test-env-networks test-env-replay
test-env-networks: ## Compare offline profiles with read-only Testnet and Mainnet RPC
	$(CARGO) run --locked -p stellar-colibri-testkit --features env --example compare-networks

test-env-replay: ## Require confirmed asset contract replays in the current rent window
	$(CARGO) run --locked -p stellar-colibri-testkit --features env --example compare-networks -- --require-host

test-environment: ## Run the SDK Quickstart client cases against in-memory HTTP services
	$(CARGO) run --locked -p stellar-colibri-testkit --features env --example test-environment
