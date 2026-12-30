# Run individual transaction processes

Own the individual processes when your application pauses for an external signature or persists an envelope across jobs. The caller is responsible for keeping the network, envelope and simulation together.

## Inspect a simulation before assembly

```no_run
use stellar_colibri::{Client, Result, processes::simulate_transaction, xdr::TransactionEnvelope};

async fn inspect(client: &Client, envelope: &TransactionEnvelope) -> Result<bool> {
    let simulation = simulate_transaction(envelope, client.rpc()).await?;
    Ok(simulation.result.is_some())
}
```

A result alone is insufficient to authorize a send. Review diagnostics, resource estimates, restoration and requested authorization first.

| Phase | Inputs and outputs |
| --- | --- |
| Build | `transaction::build_transaction` turns a builder and optional RPC lookup into an envelope |
| Simulate | `simulate_transaction` uses RPC. `parse_simulation` decodes an existing response |
| Authorize | `sign_auth_entries` handles contract authorization. `assemble_for_enforcement` and `enforce_simulation` check the signed request |
| Sign | `envelope_signing_requirements` finds required capabilities. `sign_envelope` signs for the network passphrase |
| Submit | `send_transaction` sends and waits. `parse_classic_transaction_outcome` separates operation results for a classic transaction |

Classic payments skip Soroban simulation and authorization. `SimulationOptions` leaves auth mode and instruction leeway unset and enables upgraded auth by default. Select an explicit recording or enforcement mode for your workflow.

## Recover after an interrupted send

```no_run
use stellar_colibri::{Client, Result, processes::{SendOptions, Submission, reconcile_transaction},
                      xdr::TransactionEnvelope};

async fn recover(client: &Client, signed: &TransactionEnvelope) -> Result<Submission> {
    reconcile_transaction(signed, client.rpc(), client.passphrase(), SendOptions::default()).await
}
```

Pass the original signed envelope and the original network. Reconciliation polls its hash without submitting a new payment. Check `TransactionStatus` and `SendTransactionStatus` separately. An RPC acknowledgement is earlier than a ledger outcome. Keep the original failure for diagnosis if the polling deadline expires.

## Reconcile a lost acknowledgement end to end

This [local test](environment.md#add-a-test-dependency) builds and signs an envelope, arms a fault for the very next RPC call and lets the service process the payment. The submitter receives an error. A later process uses the stored envelope and passphrase to recover the result without another submission.

```rust
use stellar_colibri::{
    LocalSigner, processes::{SendOptions, reconcile_transaction, send_transaction},
    transaction::TransactionBuilder
};
use stellar_colibri_testkit::env::{RpcFault, StellarEnv};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let client = env.client();
    let payer = LocalSigner::from_seed([1; 32]);
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    let account = env.fund(&payer.public_key())?;
    let before = env.fund(&payee)?.balance;
    let operation = client.native_xlm().transfer_operation(payee.clone(), "1", None)?;
    let draft = TransactionBuilder::new(payer.public_key())
        .sequence(account.seq_num.0).timeout(60).operation(operation)
        .build_at(env.header().scp_value.close_time.0)?;
    let signed = payer.sign_envelope(&draft, client.passphrase())?;

    env.fail_next(RpcFault::LostResponse);
    let lost = send_transaction(
        &signed, client.rpc(), client.passphrase(), SendOptions::default()
    ).await;
    assert!(lost.is_err());
    let recovered = reconcile_transaction(
        &signed, client.rpc(), client.passphrase(), SendOptions::default()
    ).await?;
    assert_eq!(recovered.ledger, 2);
    assert_eq!(env.balance(&payee), Some(before + 10_000_000));
    assert_eq!(env.header().ledger_seq, 2);
    Ok(())
}
```

The unchanged height after reconciliation matters. Polling read the committed transaction without creating another close. In a production workflow, store the envelope, application request ID, passphrase, hash and validity bounds together before handing off to the send worker. Protect that record and avoid printing it.

## Resume at the right point

| Persisted artifact | What can safely resume |
| --- | --- |
| Unsigned draft | Check sequence, bounds and current state before seeking signatures. |
| Simulation result | Review footprint, fees and authorization against the intended invocation. Re-simulate if the inputs changed. |
| Signed envelope with uncertain dispatch | Query the original hash on the same network. Reconcile any pending or ambiguous result. |
| Successful submission | Parse the saved outcome again if decoding failed. Preserve the original wire response. |

If an old hash has fallen outside RPC retention, [check your history coverage](environment-history.md). A new payment is a separate business action and needs its own decision.

## Reference and examples

[`stellar_colibri::processes`](../reference/runtime/processes.md)

[Deploy and invoke a counter](../../examples/contract/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
