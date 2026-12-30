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

Supply a callback that persists a completed sequence. Here the callback checks the value in memory. In your application it should return success only after the checkpoint has been durably stored.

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

#[tokio::main]
async fn main() -> Result<()> {
    let save = Arc::new(|completed: u32| async move {
        assert_eq!(completed, 80);
        Ok(())
    });
    let options = resume(74, save);
    assert_eq!(options.start_ledger, Some(74));
    assert_eq!(options.checkpoint_interval, 10);
    let checkpoint = options.on_checkpoint.expect("writer was configured");
    checkpoint(80).await?;
    Ok(())
}
```

Store the completed ledger durably. On restart, start at its checked successor. The interval is measured against ledger sequence multiples, so a crash can replay part of the last interval. Deduplicate by a stable record identifier. Treat checkpoint failure (`RPC_023`) as a stop condition. Returning `true` from `on_error` permits skipping a failed ledger. Record the gap before opting in.

`StreamOptions` defaults to limit 10, a five-second ledger wait, 100 ms between pages and 500 ms for the archival interval. Skipping the wait when behind is off. `StartOptions` has no checkpoint handler by default and an interval of 100. Use a cancellation signal or a cloned `StreamHandle` to request shutdown, then await the running stream.

## Restart from a completed ledger

Exercise checkpoint recovery against the [local ledger](environment.md#add-a-test-dependency). Passing `&client` preserves its in-process RPC transport and passphrase. This example uses empty ledgers so the test can prove that progress does not depend on seeing a payment.

```rust
use std::sync::{Arc, Mutex};
use stellar_colibri::{RpcStreamer, error::codes::RPC_014,
    streamer::{StartOptions, StreamConfig}};
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    env.advance_ledgers(4)?;
    let client = env.client();
    let log = Arc::new(Mutex::new(Vec::new()));
    let saved = Arc::new(Mutex::new(0_u32));

    let early = RpcStreamer::ledger(&client)?.start_live(
        StartOptions::range(2, 3), |_| async { Ok(()) }
    ).await.unwrap_err();
    assert!(early.is(RPC_014));

    // The fixture retains all five ledgers, so it can fill both provider roles.
    let sources = StreamConfig::from(&client).with_archive(client.rpc().clone());
    let first = log.clone();
    let checkpoint = saved.clone();
    let options = StartOptions::range(2, 3).on_checkpoint(1, move |completed| {
        *checkpoint.lock().unwrap() = completed;
        async { Ok(()) }
    });
    RpcStreamer::ledger(sources)?.start(options, move |ledger| {
        first.lock().unwrap().push(ledger.sequence());
        async { Ok(()) }
    }).await?;

    let completed = *saved.lock().unwrap();
    assert_eq!(completed, 3);
    let resume = completed.checked_add(1).ok_or("Ledger overflow")?;
    let next = log.clone();
    RpcStreamer::ledger(&client)?.start_live(
        StartOptions::range(resume, 5), move |ledger| {
            next.lock().unwrap().push(ledger.sequence());
            async { Ok(()) }
        }
    ).await?;
    assert_eq!(*log.lock().unwrap(), [2, 3, 4, 5]);
    Ok(())
}
```

The live streamer uses `oldestLedger + 2` as its lower boundary. At a reported oldest ledger of 1, a live-only request for 2 returns `RPC_014`. With automatic selection the archive serves 2 and the live RPC serves 3. The next run starts at 4 and ends at 5. A start beyond the current tip can return `RPC_015`.

The example reuses the local RPC for both roles because the fixture retains the entire interval. A production archive must actually cover the requested records. Declaring an ordinary live RPC as its own archive cannot recover data it no longer retains.

The mutex is an in-memory stand-in for a durable checkpoint store. In an application, commit the ledger's effects before advancing the checkpoint. Use an idempotency key for replay, for example the network and event ID. A process that dies between the store commit and checkpoint update can legitimately see the same input again.

`StartOptions::range` includes its last ledger. Raw RPC `endLedger` is exclusive. Keep the conventions separate when moving between the streamer and [manual pagination](environment-history.md).

## Handle a gap or a stop

| Situation | Response |
| --- | --- |
| The initial ledger is older than live retention | Use an archive covering the gap or a newer complete application snapshot. |
| A callback failed after writing part of a page | Resume from the last durable completion and deduplicate the repeated writes. |
| The checkpoint write failed | Treat the checkpoint as uncommitted. Preserve the original failure for the operator. |
| The service is stopping | Pass a cancellation signal through `with_signal` and await the stream's return before releasing resources. |

Keep the stored network and filter definition with the checkpoint. A newly broadened filter can require reprocessing earlier ledgers to pick up events excluded from the first run.

## Reference and examples

[`stellar_colibri::streamer`](../reference/runtime/streamer.md)

[Follow transactions and their operations](../../examples/transaction-streamer/README.md) · [Read live and historical events](../../examples/event-streamer/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
