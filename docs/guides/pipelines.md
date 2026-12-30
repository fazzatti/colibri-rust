# Change a pipeline with Convee

Start with a high-level action that already does what you need. Replace one stage to observe its typed input or output. This example records the final classic bid without copying the whole envelope.

```no_run
use stellar_colibri::{AccountId, Client, LocalSigner, Result, TransactionConfig,
    convee::plugin, pipelines::Stage, steps, transaction, xdr::TransactionEnvelope};

async fn traced(client: &Client, payer: &LocalSigner, to: AccountId) -> Result<()> {
    let mut xlm = client.native_xlm();
    let bid = plugin().named("inspect-bid").inspect_output(|tx: &TransactionEnvelope| {
        println!("Bid {} stroops", transaction::total_fee(tx));
    });
    xlm.transaction_pipe.steps.build_transaction =
        Stage::new(steps::build_transaction().with_plugin(bid));
    xlm.transfer(to, "0.1", TransactionConfig::signed_by(payer).timeout(60)).await?;
    Ok(())
}
```

The observer runs on the build output. A fee bump or later assembly step can change the final fee. Use the confirmed receipt for accounting.

## Select an execution boundary

| Need | Boundary |
| --- | --- |
| One high-level transfer or method call | Asset or contract handle |
| Reusable policy across calls | [Transaction plugin](plugins.md) |
| Modify an individual operation in the graph | Replace a field in `steps` with a `Stage` |
| Inspect the graph or add Convee hooks | `pipeline.convee()` or `PipelineObserver` |
| Own sequencing and persistence | [Processes](processes.md) and typed [connectors](../reference/runtime/pipelines-connectors.md) |

## Keep the execution context

```no_run
use stellar_colibri::{Client, Result, pipelines::{TransactionInput, domain_error}};

async fn submit(client: &Client, input: TransactionInput) -> Result<()> {
    let pipeline = client.classic_pipeline();
    let context = pipeline.context();
    let result = pipeline.run_with(&context, input).await.map_err(domain_error)?;
    println!("{}", result.submission.hash);
    Ok(())
}
```

Create a context per execution. Mapping with `domain_error` is convenient at a runtime boundary. For detailed evidence keep the Convee error before mapping. Inspect `domain()` for the primary failure and `cleanup` for finalizer diagnostics. Check `TransactionCleanup` for plugin positions. Use a drop guard for cancellation because an abandoned future may never reach asynchronous finalization.

## Test the stage you replaced

Use the [local testkit](environment.md#add-a-test-dependency) to exercise the actual payment and assert that your observer saw the intended intermediate value. This test bids above the inclusion floor. A ledger with spare capacity can settle for less than the bid.

```rust
use std::sync::{Arc, atomic::{AtomicI64, Ordering}};
use stellar_colibri::{
    LocalSigner, TransactionConfig, TransactionFee, convee::plugin, pipelines::Stage,
    steps, transaction, xdr::TransactionEnvelope
};
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let payer = LocalSigner::from_seed([3; 32]);
    let recipient = LocalSigner::from_seed([4; 32]).public_key();
    env.fund(&payer.public_key())?;
    env.fund(&recipient)?;

    let observed = Arc::new(AtomicI64::new(0));
    let captured = observed.clone();
    let trace = plugin().named("capture-bid").inspect_output(
        move |tx: &TransactionEnvelope| {
            captured.store(transaction::total_fee(tx), Ordering::Relaxed);
        }
    );
    let mut xlm = env.client().native_xlm();
    xlm.transaction_pipe.steps.build_transaction =
        Stage::new(steps::build_transaction().with_plugin(trace));
    let tx = TransactionConfig::signed_by(&payer)
        .fee(TransactionFee::Base(500)).timeout(60);
    let result = xlm.transfer(recipient, "1", tx).await?;
    assert_eq!(observed.load(Ordering::Relaxed), 500);
    assert_eq!(result.fee_charged, 100);
    Ok(())
}
```

This hook sees the build output on the configured asset handle. Recreating that handle from the client would use its own pipeline. Attach the observer before executing the action. For a service with parallel requests, keep the observation in the per-run context or key it by execution ID.

## Choose what to record

A build stage can answer which fee was proposed. A simulation stage can explain an authorization request. A submission stage can supply the transaction hash. The [test recorder](recorder.md) is useful when you need to see the order, durations and failures together. Record a narrow result at each boundary. Keep secrets, authorization payloads and signed envelopes out of general logs.

If a custom step succeeds but the following step receives unexpected input, inspect the typed connector between them. If a later plugin fails, retain the stage name and any finalizer error so an operator can tell whether a submission was already made.

## Reference and examples

[`stellar_colibri::pipelines`](../reference/runtime/pipelines.md) · [`stellar_colibri::pipelines::connectors`](../reference/runtime/pipelines-connectors.md) · [`stellar_colibri::steps`](../reference/runtime/steps.md)

[Sponsor a payment fee](../../examples/fee-bump/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
