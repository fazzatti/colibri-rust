# Record a Rust test run

Rust’s test runner reports whether each assertion passed. Colibri’s recorder adds the pipeline calls behind the result, including simulated resources, authorization, events, confirmed hashes and fees. The same tests run under all three output modes.

Use Testnet or the [local Quickstart network](../stellar-quickstart/README.md). Each run creates disposable accounts and sends real test transactions. The [capture settings](recording.rs) enable trace evidence and omit authorization signatures. The recorder and output commands live in the [testkit](../../stellar-colibri-testkit/README.md).

## Run without retained output

Read [classic.rs](tests/classic.rs) for an existing pipeline with an observer attached. It combines account creation with a payment, then tests account data separately. [token.rs](tests/token.rs) uses observed client construction, three balance simulations and a one-XLM transfer with a balance assertion. Run either test file directly from `examples`.

```sh
cargo test --locked -p colibri-examples-test-recorder --test classic -- --ignored --nocapture
cargo test --locked -p colibri-examples-test-recorder --test token -- --ignored --nocapture
```

These commands collect in memory and print the ordinary test results. The tests are opt-in because they provision accounts and submit transactions.

## Show a summary

Open [output/summary.rs](output/summary.rs). From the `examples` directory, run

```sh
cargo run --locked --bin record-summary
```

Expect four passed tests and eight pipeline executions. Temporary runner evidence is discarded after reconciliation.

## Retain JSON

Open [output/json.rs](output/json.rs). From the `examples` directory, run

```sh
cargo run --locked --bin record-json
```

The command prints the path to `report.json`. Keep the surrounding run directory, including its manifest, fragments and native verdicts, to reproduce the report.

## Inspect a standalone HTML report

Open [output/html.rs](output/html.rs). From the `examples` directory, run

```sh
cargo run --locked --bin record-html
```

Open the printed path to `report.html` in a browser. Select the transfer to examine its simulation and confirmed charge. The JSON and native runner records stay in the same directory.

## Rebuild HTML from saved evidence

From the repository root replace `RUN_ID` with a retained directory name.

```sh
cargo run --locked -p stellar-colibri-testkit --bin colibri-recorder -- aggregate examples/test-recorder/.local/colibri/RUN_ID --html
```

Aggregation reads the saved journals without submitting another transaction. Treat detailed traces as sensitive and inspect them before sharing.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
