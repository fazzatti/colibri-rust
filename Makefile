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
	$(CARGO) fmt --manifest-path verification/proofs/Cargo.toml --check

lint: ## Run Clippy on the SDK and development tools
	$(CARGO) clippy --locked --workspace --all-features --all-targets -- -D warnings
	$(CARGO) clippy --locked --manifest-path $(QUALITY) --all-targets -- -D warnings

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
