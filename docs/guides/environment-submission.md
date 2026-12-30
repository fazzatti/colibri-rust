# Admit, queue and confirm a transaction

Use `client.classic` or a contract invocation when testing the application's normal submit-and-poll loop. Use the environment directly when you need to inspect the gap between acceptance and execution. The same ledger backs both interfaces.

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-queue
```

## Keep a payment pending

The [setup](environment.md#add-a-test-dependency) includes the client and the testkit. In this example the SDK builds the operation. The test supplies the current sequence, fee and signature so it can choose the moment of submission.

```rust
use stellar_colibri::LocalSigner;
use stellar_colibri_testkit::env::{Admission, CloseMode, StellarEnv, xdr::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    env.set_mode(CloseMode::Manual);
    let payer = LocalSigner::from_seed([1; 32]);
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    let source = env.fund(&payer.public_key())?;
    let before = env.fund(&payee)?.balance;
    let op = env.client().native_xlm()
        .transfer_operation(payee.clone(), "1", None)?;
    let draft = TransactionEnvelope::Tx(TransactionV1Envelope {
        tx: Transaction {
            source_account: payer.public_key().into(),
            seq_num: SequenceNumber(source.seq_num.0 + 1),
            fee: env.fees().base,
            operations: vec![op].try_into()?,
            ..Default::default()
        },
        ..Default::default()
    });
    let signed = payer.sign_envelope(&draft, &env.config().passphrase)?;
    let Admission::Pending(hash) = env.submit(signed.clone())? else {
        return Err("Payment refused".into());
    };
    assert_eq!(env.submit(signed)?, Admission::Duplicate(hash));
    assert_eq!(env.pending().len(), 1);
    assert!(env.receipt(&hash).is_none());
    assert_eq!(env.balance(&payee), Some(before));

    let included = env.close_ledger()?;
    assert_eq!(included.len(), 1);
    let result = env.receipt(&hash).ok_or("Missing receipt")?;
    assert!(result.is_success());
    assert_eq!(result.index, 1);
    assert_eq!(env.balance(&payee), Some(before + 10_000_000));
    Ok(())
}
```

This minimal test envelope omits time bounds so a delayed close cannot invalidate it by time. In application code choose appropriate bounds. Always sign against the environment's actual passphrase. The hash depends on that domain.

## Read the acknowledgement

| `Admission` | RPC status | Test action |
| --- | --- | --- |
| `Pending(hash)` | `PENDING` | Save the hash. In manual mode inspect the queue, then close. |
| `Duplicate(hash)` | `DUPLICATE` | Find the existing pending transaction or retained receipt. |
| `TryAgainLater(hash)` | `TRY_AGAIN_LATER` | Check queue capacity and other pending work from the same source. Resolve the conflict before another attempt. |
| `Error(hash, result)` | `ERROR` | Read `result.result` or decode `errorResultXdr`. Correct the sequence, signatures, bounds, fee or operation as indicated. |

Automatic mode closes on successful admission **before** returning the initial `Pending` acknowledgement. In manual mode, a lookup can return `NOT_FOUND` until inclusion. Simply switching modes with `set_mode` never flushes the queue. A polling client awaiting confirmation cannot also drive its own next close on that blocked path. Use another task, a [timer](environment-time.md#drive-a-polling-client-from-tokio) or automatic mode.

## Force a close and inspect the outcome

The builder takes the current account sequence and increments it when building the draft. Use the environment clock for the validity window. This test deliberately leaves automatic closing disabled, then checks that `execute` itself caused inclusion.

```rust
use stellar_colibri_testkit::env::{EnvError, EnvResult, Receipt, StellarEnv, xdr::*};

fn execute_or_wait(env: &StellarEnv, signed: TransactionEnvelope) -> EnvResult<Receipt> {
    match env.execute(signed) {
        Err(EnvError::Deferred(hash)) => {
            // Give a losing bid one more close in this bounded test.
            env.close_ledger()?;
            env.receipt(&hash).ok_or(EnvError::Deferred(hash))
        }
        result => result,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use stellar_colibri::{LocalSigner, transaction::TransactionBuilder};
    use stellar_colibri_testkit::env::CloseMode;

    let env = StellarEnv::new();
    env.set_mode(CloseMode::Manual);
    let payer = LocalSigner::from_seed([1; 32]);
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    let source = env.fund(&payer.public_key())?;
    let before = env.fund(&payee)?.balance;
    let op = env.client().native_xlm().transfer_operation(payee.clone(), "1", None)?;
    let draft = TransactionBuilder::new(payer.public_key()).sequence(source.seq_num.0)
        .timeout(60).operation(op).build_at(env.header().scp_value.close_time.0)?;
    let signed = payer.sign_envelope(&draft, &env.config().passphrase)?;
    let receipt = execute_or_wait(&env, signed)?;
    assert!(receipt.is_success());
    assert_eq!(receipt.ledger, 2);
    assert_eq!(env.balance(&payee), Some(before + 10_000_000));
    assert!(env.pending().is_empty());
    Ok(())
}
```

The payment has no competitor, so the first close includes it. The [surge example](../../examples/environment/surge.rs) creates competition for a slot. In a real polling loop, inspect the original hash over time instead of trying to force a network close.

`execute` admits a new envelope and forces a close even in manual mode. Earlier admissions participate too. Calling it on an envelope already admitted by `submit` attempts admission again and can return `EnvError::Rejected`. Use `close_ledger` to apply existing work. A deferred transaction lost a capacity contest and can land later. A returned receipt can contain an included failure.

Use the receipt's hash to correlate requests. For fee bumps this is the outer hash. `ledger`, `created_at` and the 1-based `index` locate application. `result` contains the settled fee and XDR result. `fee_changes`, `meta` and `refund_changes` let you distinguish the initial charge, operation effects and refund.

## Reference and examples

[Queue source](../../examples/environment/queue.rs) · [Signing helper](../../examples/environment/support/payment.rs) · [Classic pipeline](payments.md)

[Test classic operations and rollback](environment-classic.md) · [Set prices and reproduce a surge](environment-fees.md) · [Recover a submission after a lost response](environment-recovery.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
