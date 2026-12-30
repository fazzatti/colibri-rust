# Install the SDK and run a local program

Build a small **off-chain** program. This example works without a network, a wallet or Docker. It converts display text to integer units, then round-trips a typed value through the same encoding used for a contract argument.

## Create the project

Use Rust 1.93 or newer. Create a project with `cargo new --bin hello-colibri`. Add the following dependency under the existing `[dependencies]` heading in `hello-colibri/Cargo.toml`.

```toml
stellar-colibri = "1.1.0"
```

Rust imports use `stellar_colibri`. No feature flags are required. You can run this first program with the runtime alone. For the later async and JSON examples, add these lines under the same heading.

```toml
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
serde_json = "1"
```

## Make an input round trip

Replace `hello-colibri/src/main.rs` with the following program.

```rust
use stellar_colibri::{Amount, Result, values::SorobanValue};

fn main() -> Result<()> {
    let amount: Amount = "1.25".parse()?;
    let encoded = amount.stroops().to_base64()?;
    let decoded = i64::from_base64(&encoded)?;
    assert_eq!(decoded, 12_500_000);
    println!("{amount} XLM = {decoded} stroops");
    Ok(())
}
```

Run `cargo run` inside `hello-colibri`. After Cargo builds the dependencies, the program prints `1.25 XLM = 12500000 stroops`. Try changing the amount to `"1.00000001"`. Parsing fails before encoding because classic amounts allow seven decimal places. A contract may use a different scale and integer width. Check its spec before choosing the argument type.

## Keep the check in your test suite

The program above proves the happy path once. A useful first regression test also checks that excessive precision cannot become a silent rounding error. Save this file as `tests/amount.rs` and run `cargo test --test amount`.

```no_run
use stellar_colibri::{Amount, error::codes::AMNT_002};

#[test]
fn xlm_precision() {
    let minimum: Amount = "0.0000001".parse().unwrap();
    assert_eq!(minimum.stroops(), 1);
    let rejected = "0.00000001".parse::<Amount>().unwrap_err();
    assert!(rejected.is(AMNT_002));
}
```

The smallest positive XLM amount is a stroop. The second input has an extra decimal place. The [amount guide](amounts.md) explains how to choose an explicit rounding policy when the input comes from a calculation.

## Pick the crate that owns the work

| What you are building | Add to the application | What executes |
| --- | --- | --- |
| A service accepting payments | `stellar-colibri` | The application builds transactions and asks an RPC to submit them. |
| An offline integration test | `stellar-colibri-testkit` with `env` under `[dev-dependencies]` | A fresh local ledger runs the client and real Soroban Wasm. |
| A typed interface for a known contract | [Bindings CLI](bindings.md) at generation time | The generated code calls the runtime. |
| A check that deployed Wasm matches a build | [Verification tool](verification.md) | A policy-controlled build and comparison, which can require Docker. |

If Rust reports an unresolved import, check the dependency's hyphenated Cargo name, the underscored Rust import and the section of the manifest. A development dependency is available to `tests/` and `examples/`. Normal `src/main.rs` code needs a regular dependency. If an example uses `#[tokio::main]`, include the Tokio features shown above.

## Choose your next step

- [Run a payment in memory](environment.md) to see a signed transaction without public network access.
- [Connect a client](networks.md) to fund a disposable Testnet account, then [submit a payment](payments.md).
- [Preview a contract call](contracts.md) if you already have a contract ID.
- [Start Stellar Quickstart](quickstart.md) for isolated integration tests.
- [Browse the entire API](../reference/README.md) to find a type, its constructors and each return type.

## Work from source

For an application beside the `colibri-rust` repository, replace the versioned dependency with the path below. Adjust the path relative to your application’s manifest.

```toml
stellar-colibri = { path = "../colibri-rust/stellar-colibri" }
```

When building the companion crates from source, use their sibling directories the same way. For a generated client that depends on the registry runtime, see [sharing one runtime](generated.md#share-one-runtime-when-building-from-source).

## Reference and examples

[`stellar_colibri`](../reference/runtime/README.md)

[Sign a message](../../examples/message-signing/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
