# Stream, checkpoint and resume

Choose `RpcStreamer::ledger`, `transaction`, `operation` or `event` for the item your handler consumes. Pass a network configuration to associate envelopes with results. An event stream also needs a list of [filters](events.md).

## Read an inclusive range

```no_run
use stellar_colibri::{NetworkConfig, Result, RpcStreamer, streamer::StartOptions};

async fn follow(network: NetworkConfig, first: u32, last: u32) -> Result<()> {
    let stream = RpcStreamer::transaction(network)?;
    stream.start_live(StartOptions::range(first, last), |tx| {
        println!("{} {} {:?}", tx.ledger_sequence(), tx.transaction_hash(), tx.transaction_status());
        async { Ok(()) }
    }).await
}
```

`start_live` reads the live window. Configure an archive client or archive RPC URL for `start_archive`. `start` lets the streamer choose the route. `start_with` accepts a mode and a data handler. A ledger can contain no matching records and still advance the checkpoint.

## Save progress after processing

```rust
use stellar_colibri::{Result, streamer::StartOptions};
use std::{future::Future, sync::Arc};

fn resume<F, Fut>(first_unprocessed: u32, save: Arc<F>) -> StartOptions
where
    F: Fn(u32) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<()>> + Send + 'static,
{
    StartOptions::from_ledger(first_unprocessed)
        .on_checkpoint(10, move |completed| save(completed))
}
```

Store the completed ledger durably. On restart, start at its checked successor. The interval is measured against ledger sequence multiples, so a crash can replay part of the last interval. Deduplicate by a stable record identifier. Treat checkpoint failure (`RPC_023`) as a stop condition. Returning `true` from `on_error` permits skipping a failed ledger. Record the gap before opting in.

`StreamOptions` defaults to limit 10, a five-second ledger wait, 100 ms between pages and 500 ms for the archival interval. Skipping the wait when behind is off. `StartOptions` has no checkpoint handler by default and an interval of 100. Use a cancellation signal or a cloned `StreamHandle` to request shutdown, then await the running stream.

## Reference and examples

[`stellar_colibri::streamer`](../reference/runtime/streamer.md)

[Follow transactions and their operations](../../examples/transaction-streamer/README.md) · [Read live and historical events](../../examples/event-streamer/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
