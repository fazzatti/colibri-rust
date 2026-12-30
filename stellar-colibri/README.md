# Stellar Colibri

Build off-chain Stellar applications in Rust. Send payments, call Soroban contracts, and stream ledger history. Use a client method for a complete workflow, customize a typed Convee pipeline, or call individual processes.

[SDK guide](https://github.com/fazzatti/colibri-rust/blob/main/docs/README.md) · [API reference](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/runtime/README.md) · [Runnable examples](https://github.com/fazzatti/colibri-rust/tree/main/examples)

## Install

Use Rust 1.93 or newer. Add the runtime to `Cargo.toml`. Include Tokio for the async examples in this guide.

```toml
[dependencies]
stellar-colibri = "1.1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Import the crate as `stellar_colibri`. The runtime includes the protocol types under `xdr` and the pipeline library under `convee`. You can use the full API without selecting feature flags.

## Sign and verify a message offline

Save this program as `src/main.rs` and run `cargo run`. It parses an amount exactly and signs a message with an ephemeral key. No funds move.

```rust
use stellar_colibri::{Amount, LocalSigner, Result, signer::verify_message};

fn main() -> Result<()> {
    let amount: Amount = "1.2500000".parse()?;
    assert_eq!(amount.stroops(), 12_500_000);
    assert_eq!(amount.to_string(), "1.25");

    let signer = LocalSigner::generate_random();
    let message = b"invoice 42";
    let signature = signer.sign_message(message)?;
    assert!(verify_message(&signer.public_key(), message, &signature));
    println!("Verified a message from {}", signer.public_key());
    Ok(())
}
```

Use decimal text for classic asset amounts. SEP-41 methods take integer units as `i128`. Use `from_decimals` and `to_decimals` with the token’s own scale.

## Inspect a payment before signing

A service preparing a signing request can build and examine the envelope offline. Use the source's **current** sequence from the ledger. The builder increments it, applies the timeout using the supplied clock and leaves signatures empty. This example uses disposable identities and makes no RPC call.

```rust
use stellar_colibri::{
    Client, LocalSigner, NetworkConfig, Result,
    transaction::{self, TransactionBuilder}, xdr::TransactionEnvelope,
};

fn main() -> Result<()> {
    let client = Client::new(NetworkConfig::testnet())?;
    let payer = LocalSigner::generate_random().public_key();
    let payee = LocalSigner::generate_random().public_key();
    let payment = client.native_xlm().transfer_operation(payee, "1.25", None)?;
    let now = 1_800_000_000;
    let draft = TransactionBuilder::new(payer).sequence(40)
        .timeout(90).operation(payment).build_at(now)?;
    assert_eq!(transaction::timeout_seconds(&draft, now), Some(90));
    assert_eq!(transaction::total_fee(&draft), 100);
    let TransactionEnvelope::Tx(envelope) = draft else { unreachable!() };
    assert_eq!(envelope.tx.seq_num.0, 41);
    assert!(envelope.signatures.is_empty());
    Ok(())
}
```

The fee is in stroops and is separate from the amount sent. Use the correct passphrase when [signing](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/signing.md). If a delayed request expires, refresh the account sequence and bounds and get fresh signatures. When submission has an uncertain outcome, [look up the original hash](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-recovery.md) before rebuilding.

## Test payments locally

With the `env` feature of `stellar-colibri-testkit`, [the in-memory environment](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment.md) supplies a Colibri client through `env.client()`. Its RPC transport provides ledger time to builders and submission timeouts. Other transports default to the system clock. If the application constructs its own client, use the network configuration returned by the environment's loopback server.

Keep the optional environment under `[dev-dependencies]`. It includes the Soroban host for tests. Only use disposable keys with this feature. See the [host advisory and setup instructions](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment.md#add-a-test-dependency).

```toml
[dev-dependencies]
stellar-colibri-testkit = { version = "1.1.0", features = ["env"] }
```

| Question to test | Walkthrough |
| --- | --- |
| Did the sender pay the right fee and did everyone receive the expected amount? | [Submit a batch and reconcile balances](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/payments.md#run-the-batch-and-reconcile-every-balance) |
| Who can claim the funds at an exact deadline? | [Fork a funded balance and test the boundary](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/claims.md#test-who-can-collect-at-the-cutoff) |
| Does a preview write to storage? | [Run a contract, then read it back](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/environment-contracts.md) |
| Can the consumer resume after a crash? | [Test checkpoints and recovery](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/streams.md) |

## Make a payment on Testnet

This program creates two disposable accounts through Friendbot and spends test XLM. Substitute a standalone configuration from `StellarQuickstart` to keep the entire transaction on a local ledger.

```no_run
use stellar_colibri::{Client, LocalSigner, NetworkConfig, Result, TransactionConfig};

#[tokio::main]
async fn main() -> Result<()> {
    let client = Client::new(NetworkConfig::testnet())?;
    let sender = LocalSigner::generate_random();
    let recipient = LocalSigner::generate_random();
    client.fund(&sender.public_key()).await?;
    client.fund(&recipient.public_key()).await?;

    let config = TransactionConfig::signed_by(&sender).timeout(60);
    let receipt = client.native_xlm().transfer(recipient.public_key(), "1", config).await?;
    println!("Confirmed {} in ledger {}", receipt.submission.hash, receipt.submission.ledger);
    Ok(())
}
```

The client loads the source sequence, builds, signs, sends and polls for a result. A transport failure can occur **after** a server accepted an envelope. Inspect the error and reconcile its transaction hash before deciding to submit again. Keep the confirmed receipt if application-level decoding or follow-up processing fails.

## Preview a contract call

A read simulates an invocation. An invocation signs and submits a transaction. Both can use typed Rust values, named JSON with a loaded contract spec, or raw `ScVal` arguments. Here a counter has a `get` method returning `u32`.

```no_run
use stellar_colibri::{Client, ContractId, Result};

async fn count(client: &Client, id: ContractId) -> Result<u32> {
    client.contract(id).read_as("get", vec![]).await
}
```

For a generated client, `counter.increment(3).read().await` previews the change and `counter.increment(3).invoke(config).await` submits it. [Follow the typed counter example](https://github.com/fazzatti/colibri-rust/tree/main/examples/contract-bindings).

## Control the pipeline

Build the transaction input once and retain the context to inspect the run. Use `run_with` to retain Convee errors or map them to `ColibriError` as below. A pipeline can serve concurrent calls, each with its own context.

```no_run
use stellar_colibri::{AccountId, Client, LocalSigner, Result, TransactionConfig};

async fn pay(client: &Client, sender: &LocalSigner, destination: AccountId) -> Result<()> {
    let payment = client.native_xlm().transfer_operation(destination, "1", None)?;
    let input = TransactionConfig::signed_by(sender).timeout(90).operation(payment);
    let pipeline = client.classic_pipeline();
    let context = pipeline.context();
    let receipt = pipeline.run_with(&context, input).await
        .map_err(stellar_colibri::pipelines::domain_error)?;
    println!("Charged {} stroops", receipt.fee_charged);
    Ok(())
}
```

- Use `Client::with_clients` for custom transports, `Signers` for external signing capabilities and `TransactionPlugin` for reusable transaction behavior.
- Use `pipeline.steps` to replace or decorate a stage, `pipeline.convee()` for native hooks, and a `PipelineObserver` to collect evidence. The SDK also exposes the underlying `processes`, `steps` and `pipelines::connectors`.
- Match `ColibriError` using `error::codes`. Inspect the cause and structured data when needed. Treat captured envelopes, signed authorizations, tokens and raw transport data as sensitive.

For example, attach a budget observer to the transaction builder in a high-level payment pipeline. It sees the exact envelope that the signer will consume.

```no_run
use stellar_colibri::{
    Client, LocalSigner, AccountId, TransactionConfig, Result, convee::plugin,
    pipelines::Stage, steps, transaction, xdr::TransactionEnvelope,
};

async fn trace_fee(client: &Client, payer: &LocalSigner, to: AccountId) -> Result<()> {
    let mut xlm = client.native_xlm();
    let inspect = plugin().named("fee").inspect_output(|tx: &TransactionEnvelope| {
        println!("Bid {} stroops", transaction::total_fee(tx));
    });
    xlm.transaction_pipe.steps.build_transaction =
        Stage::new(steps::build_transaction().with_plugin(inspect));
    xlm.transfer(to, "0.1", TransactionConfig::signed_by(payer).timeout(60)).await?;
    Ok(())
}
```

An input hook can reject the operation before execution. Body-error hooks can return a replacement result. Finalizers run in registration order on both success and failure. With `run_with`, check `domain()` for the primary failure and `cleanup` for finalizer diagnostics. For `TransactionPlugin` cleanup, `diagnostic.cause::<stellar_colibri::pipelines::TransactionCleanup>()` lists every failure by plugin position. Use a drop guard to release resources if the caller cancels an in-flight future.

## API reference

Use the [guide index](https://github.com/fazzatti/colibri-rust/blob/main/docs/SUMMARY.md) to find a workflow or the [module reference](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/runtime/README.md) for method signatures, defaults and enum variants.

| Task | Imports | Guide |
| --- | --- | --- |
| Select a network, service or fixture | `Client`, `NetworkConfig`, `http::Transport`, `rpc::RpcTransport` | [Inject a transport](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/transport.md) |
| Build exact amounts and contract arguments | `Amount`, `SorobanValue`, `Spec` | [Precision](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/amounts.md) and [value conversion](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/values.md) |
| Send a classic transaction | `TransactionConfig`, `Signers`, `StellarAsset` | [Payment options and defaults](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/payments.md) |
| Authorize a contract | `Contract`, `auth`, `TransactionResources` | [Simulation and submission](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/contracts.md) |
| Customize execution | `pipelines::Stage`, `steps`, `processes` | [Convee](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/pipelines.md) and [plugins](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/plugins.md) |
| Follow changes | `LedgerEntries`, `Ledger`, `RpcStreamer`, `EventFilter` | [Checkpoints and replay](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/streams.md) |
| Connect to an anchor | `StellarToml`, `WebAuthClient` | [Discovery](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/discovery.md) and [authentication](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/webauth.md) |
| Trade or manage reserves | `Sdex`, `NativeLiquidityPool`, `claimable_balance`, `sponsorship` | [Offers and pools](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/markets.md) and [sponsored reserves](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/claims.md) |

Stream checkpoints represent application progress. Make downstream effects idempotent so a restart can replay a partially consumed ledger. When using WebAuth, verify challenges and token context. Reading decoded claims alone does not authenticate a JWT signature.

### Read a balance with its observation

`get` returns `Ok(None)` when the key is absent. `require` returns a typed failure for absence. If the account must exist, `account` gives a typed entry directly. Keep the observation with the balance when displaying a snapshot.

```no_run
use stellar_colibri::{AccountId, Client, Result, ledger::keys};

async fn balance(client: &Client, account: &AccountId) -> Result<Option<(i64, u32)>> {
    let found = client.ledger_entries().get(keys::account(account)).await?;
    Ok(found.map(|entry| (entry.value.balance, entry.observation.observed_at_ledger)))
}
```

The balance is in stroops. It includes funds subject to reserves or liabilities. For a batch, `query_many` preserves input order, including missing and duplicate keys. See [ledger reads](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/ledger.md) and [the typed keys](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/runtime/ledger-keys.md).

### Configure a bid

`Base` sets a per-operation bid. `Inclusion` fixes the total inclusion bid. Both add the Soroban resource fee once. `Max` places that fee inside the total cap. With two operations, a per-operation bid of 150 and no resource charge, the signed bid is 300 stroops.

```rust
use stellar_colibri::transaction::{FeeStage, TransactionFee};

let bid = TransactionFee::Base(150);
assert_eq!(bid.total(2, 0, FeeStage::Build).unwrap(), 300);
```

The default is `Base(100)`. Supply `TransactionConfig::fee` to change it. Compare the result with `fee_charged` on the classic receipt. See [fees and resources](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/fees.md) for pricing simulated work.

### Handle a failure

For typed validation errors, branch on `error.is` and preserve the original error for the caller. For a failed send, use `processes::reconcile_transaction` with the signed envelope and network before deciding to retry.

```rust
use stellar_colibri::{Amount, error::codes::AMNT_002};

let error = "0.00000001".parse::<Amount>().unwrap_err();
assert!(error.is(AMNT_002));
```

Browse [conditions by context](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/runtime/error-codes.md) or [choose a recovery action](https://github.com/fazzatti/colibri-rust/blob/main/docs/guides/errors.md).

### Companion crates

Use the [testkit](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/testkit/README.md) for a local ledger and execution records. Use [bindings](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/bindings/README.md) to generate a client from a contract spec. Use the [verifier](https://github.com/fazzatti/colibri-rust/blob/main/docs/reference/verifier/README.md) to reproduce builds and compare Wasm bytes.
