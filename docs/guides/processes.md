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

## Reference and examples

[`stellar_colibri::processes`](../reference/runtime/processes.md)

[Deploy and invoke a counter](../../examples/contract/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
