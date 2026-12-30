# Test applications on an in-memory ledger

Use `StellarEnv` to test a client that funds accounts, signs transactions, polls RPC, or calls a deployed contract. The application can use the same `stellar_colibri::Client` that it uses with Quickstart. The test decides when a ledger closes and inspects what the client actually changed. Everything starts locally with empty application state.

A contract unit test with `soroban_sdk::Env` is a good place to check a guest function in isolation. Use this testkit when you need to cross the client boundary, including transaction construction, signatures, fees, resource estimates, persistence and recovery. The Rust Soroban host executes the Wasm. The testkit models the surrounding ledger, queue and RPC services. Use [Docker Quickstart](quickstart.md) when the actual Core and RPC processes are part of the test.

## Try the clock without a project

From the repository root, run the [clock example](../../examples/environment/time.rs). Cargo may fetch dependencies on the first build. The program needs no Docker, network credentials or public funds.

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-time
```

The program starts at Unix second 1,700,000,000 and jumps forward an hour. The height is still 1. To test the reverse situation, run [the ledger close example](environment-time.md). It reaches ledger 44 in 28 simulated seconds.

## Choose how the application connects

| Your starting point | Use | What the test controls |
| --- | --- | --- |
| A Rust function accepting a `Client` | `env.client()` | In-process RPC, local Friendbot and ledger time |
| A backend accepting a `NetworkConfig` | `env.serve().await?` and `server.network_config()` | Real loopback HTTP, port lifecycle and ledger state |
| An existing signed envelope | `env.submit` or `env.execute` | The boundary between admission and inclusion |
| An RPC adapter | `env.rpc` or `env.json_rpc` | Method results or full JSON-RPC envelopes |
| A TypeScript test | [Portable Wasm or bundled server](environment-rpc.md) | Direct ledger controls or a network configuration |

## Add a test dependency

Enable `env` in your development dependencies with Rust 1.93 or newer. Existing Quickstart and recorder code continues to work. The default testkit build leaves out the simulator and Soroban host. The `stellar-colibri` runtime has no feature flags.

```toml
[dev-dependencies]
stellar-colibri = "1.1.0"
stellar-colibri-testkit = { version = "1.1.0", features = ["env"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread", "time"] }
```

Save the program below as `examples/first_payment.rs` in your own crate. Cargo makes development dependencies available to examples and integration tests. Add `serde_json = "1"` to the same section for guides using JSON. For a standalone `src/main.rs`, use `[dependencies]` and a `main` function instead. Keep the environment in a separate test crate if the application ships a production binary.

Use **disposable keys and test data only**. The protocol 30 host depends on `crypto-bigint 0.5.5`, which has a [timing advisory](https://rustsec.org/advisories/RUSTSEC-2026-0387.html). Never provide production secrets. The fixed seeds used in the examples are public. Keep the standalone passphrase, including when selecting Mainnet settings.

## Pay an account and check the ledger

```rust
use stellar_colibri::{LocalSigner, TransactionConfig, TransactionFee};
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::with_config(EnvConfig {
        timestamp: 1_700_000_000,
        ..Default::default()
    })?;
    let client = env.client();
    let sender = LocalSigner::from_seed([1; 32]);
    let recipient = LocalSigner::from_seed([2; 32]).public_key();
    client.fund(&sender.public_key()).await?;
    client.fund(&recipient).await?;
    let config = TransactionConfig::signed_by(&sender)
        .fee(TransactionFee::Base(100))
        .timeout(60);
    let paid = client.native_xlm().transfer(recipient.clone(), "1", config).await?;

    assert_eq!(paid.fee_charged, 100);
    assert_eq!(env.balance(&recipient), Some(100_010_000_000));
    assert_eq!(env.balance(&sender.public_key()), Some(99_989_999_900));
    assert_eq!(env.header().ledger_seq, 2);
    Ok(())
}
```

Run `cargo run --example first_payment` in your application. To keep the assertions in your test suite, move the file to `tests/ledger.rs`, replace `#[tokio::main]` with `#[tokio::test]` and rename `main` to `payment_reaches_the_recipient`. Then run `cargo test --test ledger`.

Funding creates fixtures at the initial height. The payment closes the next ledger. The destination gains 10,000,000 stroops and the sender pays an additional 100 stroops. The client accepts a decimal display amount here. The direct ledger inspection returns integer stroops.

If the test stalls after a submit, check the close mode. A polling client needs a concurrent closer in manual mode. If the envelope is rejected, check the signing passphrase, source sequence, time bounds and bid. If the transaction is included but fails, inspect the XDR result before retrying.

## Find the behavior you need

| Test question | Walkthrough |
| --- | --- |
| How much XLM does a new account need? | [Create a fixture, read XDR and check reserves](environment-accounts.md) |
| Does this expire in seconds or ledgers? | [Control the clock and ledger closes](environment-time.md) |
| Can cases reuse the same deployment without leaking writes? | [Share a handle or fork state](environment-forks.md) |
| Can I preserve a failing test across processes? | [Save a checkpoint and replay pending work](environment-snapshots.md) |
| What if a second payment is already pending? | [Inspect admission and receipts](environment-submission.md) |
| What survives an operation failure? | [Exercise trustlines and rollback](environment-classic.md) |
| How do I reproduce Mainnet rent locally? | [Choose a preset or capture settings](environment-networks.md) |
| Which bid wins and what does the payer spend? | [Change fees and reproduce surge pricing](environment-fees.md) |
| What did the contract actually consume? | [Compare preflight and confirmed host metrics](environment-contracts.md) |
| How do I test an old contract value? | [Expire, extend and restore state](environment-archive.md) |
| Can the backend run unchanged? | [Connect Rust or TypeScript through RPC](environment-rpc.md) |
| Did a transaction land after the connection failed? | [Reconcile a lost response by hash](environment-recovery.md) |
| Why did a receipt disappear? | [Page history and check retention](environment-history.md) |
| Where do results differ from a public network? | [Check a replay against Core](environment-parity.md) |

Horizon is outside the environment. Use Stellar RPC for account entries, events and transaction status. For a test that needs Horizon, use a [Quickstart instance](quickstart.md) with that service enabled.

## Reference and examples

[Runtime payment guide](payments.md) · [Testkit package](../../stellar-colibri-testkit/README.md) · [Test recorder](recorder.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
