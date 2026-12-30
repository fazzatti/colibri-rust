# Recover a submission after a lost response

An I/O error tells a backend that it lost contact with the service. The transaction might already have committed. Test both possibilities before automating retries. The [payment recovery example](../../examples/environment/recovery.rs) deliberately makes the same request fail in each way.

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-recovery
```

## Target the exact request

`fail_next` arms the next **RPC method** on a shared ledger. A helper may fetch the source sequence, query fees or simulate before submitting. Prepare everything first, then arm the fault next to the intended request. Avoid concurrent polling through a clone while that fault is armed.

```rust
use serde_json::json;
use stellar_colibri_testkit::env::{EnvError, RpcFault, StellarEnv};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::new();
    env.fail_next(RpcFault::Unavailable);
    assert_eq!(env.header().ledger_seq, 1);
    assert!(matches!(env.rpc("getHealth", json!({})), Err(EnvError::Io(_))));
    assert_eq!(env.rpc("getHealth", json!({}))?["status"], "healthy");
    Ok(())
}
```

Direct ledger inspection leaves the pending fault in place. `Unavailable` fails before dispatch. `LostResponse` discards the reply after a successful method dispatch. Both are consumed by the next RPC call. Use a fork to isolate fault injection from unrelated clients.

## Keep the original transaction identity

The helper below accepts an already signed envelope. Its caller builds the payment with the Rust SDK. For the raw XDR version see the [signing example](../../examples/environment/support/payment.rs). Store the hash, signed bytes and application payment ID before sending. This allows recovery even when no acknowledgement reaches the caller.

```rust
use serde_json::{Value, json};
use stellar_colibri::signer::transaction_hash;
use stellar_colibri_testkit::env::{
    EnvError, RpcFault, StellarEnv, xdr::{Hash, Limits, TransactionEnvelope, WriteXdr}
};

fn lose_reply(env: &StellarEnv, signed: &TransactionEnvelope)
    -> Result<Value, Box<dyn std::error::Error>>
{
    let hash = Hash(transaction_hash(signed, &env.config().passphrase)?);
    let bytes = signed.to_xdr_base64(Limits::none())?;
    env.fail_next(RpcFault::LostResponse);
    let result = env.rpc("sendTransaction", json!({"transaction": bytes}));
    assert!(matches!(result, Err(EnvError::Io(_))));
    let status = env.rpc("getTransaction", json!({"hash": hash.to_string()}))?;
    Ok(status)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use stellar_colibri::{LocalSigner, transaction::TransactionBuilder};

    let env = StellarEnv::new();
    let payer = LocalSigner::from_seed([1; 32]);
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    let source = env.fund(&payer.public_key())?;
    let before = env.fund(&payee)?.balance;
    let op = env.client().native_xlm().transfer_operation(payee.clone(), "1", None)?;
    let draft = TransactionBuilder::new(payer.public_key()).sequence(source.seq_num.0)
        .timeout(60).operation(op).build_at(env.header().scp_value.close_time.0)?;
    let signed = payer.sign_envelope(&draft, &env.config().passphrase)?;
    let status = lose_reply(&env, &signed)?;
    assert_eq!(status["status"], "SUCCESS");
    assert_eq!(env.balance(&payee), Some(before + 10_000_000));
    Ok(())
}
```

The inline test loses the reply to a 1 XLM transfer. Querying the saved hash recovers the result without submitting a second payment.

The [`env-recovery` program](../../examples/environment/recovery.rs) first injects `Unavailable`. Neither a receipt nor a credit exists in that controlled case. It retries the same signed bytes with `LostResponse`. In automatic mode the second request closes the ledger and the lookup returns `SUCCESS`. The account gained exactly 100 stroops.

## Decide what the backend should do

| Evidence | What it establishes | Next action |
| --- | --- | --- |
| `SUCCESS` for the original hash | The ledger confirmed the transaction | Check the result and record the business effect once. |
| `FAILED` for the original hash | The transaction was included and failed | Inspect the XDR reason, fee and source sequence before deciding whether to build a new transaction. |
| `NOT_FOUND` with the envelope still pending | No retained receipt yet | Advance the local ledger or wait for confirmation. |
| `NOT_FOUND` outside retained history | The queried service cannot resolve the old hash | Reconcile with durable records or a history source that covers the missing interval. |
| `DUPLICATE` on retry | The hash is already known | Continue looking up the same hash. |

A missing receipt alone is insufficient evidence that a payment never landed. The test harness can inspect `pending()` and known fault placement. A production client typically cannot. Bound polling by the envelope's validity window and the application's deadline. Keep a durable reconciliation path for ambiguous outcomes. A new sequence or fee can give a rebuilt payment a different hash.

## Reference and examples

[Recovery source](../../examples/environment/recovery.rs) · [Transaction processes](processes.md) · [SDK error handling](errors.md)

[Admit, queue and confirm a transaction](environment-submission.md) · [Page through receipts, ledgers and events](environment-history.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
