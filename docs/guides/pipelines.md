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

## Reference and examples

[`stellar_colibri::pipelines`](../reference/runtime/pipelines.md) · [`stellar_colibri::pipelines::connectors`](../reference/runtime/pipelines-connectors.md) · [`stellar_colibri::steps`](../reference/runtime/steps.md)

[Sponsor a payment fee](../../examples/fee-bump/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
