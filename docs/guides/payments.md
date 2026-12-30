# Build a payment and follow its receipt

For a single payment, give a funded source signer and an existing destination to `transfer`. For several operations that must succeed together, build them first and submit a single `TransactionInput`.

## Submit one XLM payment

The function below **moves funds** when called. Use accounts on [Testnet](networks.md) or [Stellar Quickstart](quickstart.md). Both accounts must exist. Creating an account is a different operation.

```no_run
use stellar_colibri::{AccountId, Client, LocalSigner, Result, TransactionConfig};

async fn pay(client: &Client, payer: &LocalSigner, destination: AccountId) -> Result<()> {
    let config = TransactionConfig::signed_by(payer).timeout(60);
    let outcome = client.native_xlm().transfer(destination, "1.25", config).await?;
    let receipt = outcome.submission;
    println!("{} in ledger {}, fee {} stroops",
             receipt.hash, receipt.ledger, outcome.fee_charged);
    Ok(())
}
```

The pipeline loads the source sequence, builds, signs, submits, polls and decodes the classic outcome. Store the hash and ledger before starting downstream work. For an uncertain submission, [check the hash](errors.md) before rebuilding.

## Build an atomic batch

```rust
use stellar_colibri::{Client, LocalSigner, NetworkConfig, Result, TransactionConfig};

fn main() -> Result<()> {
    let client = Client::new(NetworkConfig::testnet())?;
    let owner = LocalSigner::generate_random();
    let to = LocalSigner::generate_random().public_key();
    let asset = client.native_xlm();
    let first = asset.transfer_operation(to.clone(), "1", None)?;
    let second = asset.transfer_operation(to, "2", None)?;
    let input = TransactionConfig::signed_by(&owner).timeout(90).operations([first, second]);
    assert_eq!(input.operations.len(), 2);
    assert!(input.operations.iter().all(|op| op.source_account.is_none()));
    Ok(())
}
```

This only constructs input. Pass it to the [classic pipeline](pipelines.md) to execute. `None` uses the transaction source for each operation. Supply an operation source for a different account and satisfy its [signature requirements](signing.md).

## Configure a transaction

| Decision | Default or behavior | Override |
| --- | --- | --- |
| Signers | `new(source)` starts empty | `signed_by`, `from_account` or `with_signers` |
| Sequence | RPC lookup | `sequence(n)` supplies the **current** value before increment |
| Bid | `Base(100)` stroops per operation | [Choose a fee policy](fees.md) |
| Memo | `Memo::None` | `memo` sets a single transaction-wide value |
| Bounds | Relative timeout or explicit preconditions | `timeout` takes seconds. Use ledger and sequence bounds for finer control |
| Resources | No overrides | Supply a Soroban budget only for a contract pipeline |
| Polling | `SendOptions` starts with 45 s, 500 ms intervals and transaction timeout enabled | Use the [send process](processes.md) for independent control |

Serialize sequence allocation per source or [lease a channel](plugins.md) when submitting concurrently.

## Build an unsigned envelope offline

For a signing queue, store the network and source sequence alongside the unsigned envelope. This fixture uses an explicit clock and sequence. It does not load an account or submit anything.

```rust
use stellar_colibri::{Client, LocalSigner, NetworkConfig, Result, transaction::{self, TransactionBuilder}};

fn main() -> Result<()> {
    let client = Client::new(NetworkConfig::testnet())?;
    let owner = LocalSigner::generate_random();
    let to = LocalSigner::generate_random().public_key();
    let op = client.native_xlm().transfer_operation(to, "1", None)?;
    let tx = TransactionBuilder::new(owner.public_key()).sequence(40)
        .timeout(90).operation(op).build_at(1_800_000_000)?;
    assert_eq!(transaction::total_fee(&tx), 100);
    Ok(())
}
```

The envelope uses sequence 41 and a maximum time of 1,800,000,090 Unix seconds. `build` uses the system clock. `build_with` can ask RPC for a missing sequence. Relative timeouts and absolute `time_bounds` are mutually exclusive. No relative timeout and no explicit bounds leave the maximum time unlimited. Use a finite window for a queue that may delay signing.

## Run the batch and reconcile every balance

Use the [in-memory test dependency](environment.md#add-a-test-dependency) to verify what happens after construction. The client below sends a batch with two recipients. Their credits are independent of the fee the source pays.

```rust
use stellar_colibri::{LocalSigner, TransactionConfig, TransactionFee};
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let client = env.client();
    let source = LocalSigner::from_seed([1; 32]);
    let alice = LocalSigner::from_seed([2; 32]).public_key();
    let bob = LocalSigner::from_seed([3; 32]).public_key();
    let payer = env.fund(&source.public_key())?;
    let a = env.fund(&alice)?.balance;
    let b = env.fund(&bob)?.balance;

    let xlm = client.native_xlm();
    let tx = TransactionConfig::signed_by(&source)
        .timeout(60)
        .fee(TransactionFee::Base(100))
        .operations([
            xlm.transfer_operation(alice.clone(), "1.25", None)?,
            xlm.transfer_operation(bob.clone(), "0.75", None)?,
        ]);
    let paid = client.classic(tx).await?;
    assert_eq!(paid.operations.len(), 2);
    assert_eq!(paid.fee_charged, 200);
    assert_eq!(env.balance(&alice), Some(a + 12_500_000));
    assert_eq!(env.balance(&bob), Some(b + 7_500_000));
    assert_eq!(env.balance(&source.public_key()), Some(payer.balance - 20_000_200));
    Ok(())
}
```

The batch consumes the source sequence once. A different transaction racing for that same sequence can fail. Allocate the next sequence after reconciliation or use a [channel account](plugins.md) to isolate concurrent work.

For a negative case, [submit a batch with a missing second destination](environment-classic.md#check-atomic-rollback). Neither recipient gets paid. The source still pays for an included failure. For a transport timeout, [resolve the original hash](environment-recovery.md) before trying to send again. Store the hash alongside your application payment ID so a restart can resume reconciliation.

## Reference and examples

[`stellar_colibri::transaction`](../reference/runtime/transaction.md)

[Send a native payment](../../examples/getting-started/native-payment/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
