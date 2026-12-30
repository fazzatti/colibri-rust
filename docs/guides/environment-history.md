# Page through receipts, ledgers and events

A receipt is a record of a transaction at inclusion. A live ledger entry is the state an application would read now. Configure a short history window to exercise an indexer that falls behind or a poller that starts too late.

## Resume a bounded page

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-history
```

```rust
use serde_json::json;
use stellar_colibri_testkit::env::{EnvConfig, StellarEnv};

fn main() -> stellar_colibri_testkit::env::EnvResult<()> {
    let env = StellarEnv::with_config(EnvConfig {
        sequence: 40, history: 3, ..Default::default()
    })?;
    env.advance_ledgers(2)?;
    let first = env.rpc("getLedgers", json!({
        "startLedger": 40, "endLedger": 42, "pagination": {"limit": 1}
    }))?;
    assert_eq!(first["ledgers"][0]["sequence"], 40);
    let next = env.rpc("getLedgers", json!({
        "endLedger": 42, "pagination": {"limit": 1, "cursor": first["cursor"]}
    }))?;
    assert_eq!(next["ledgers"][0]["sequence"], 41);

    env.close_ledger()?;
    let health = env.rpc("getHealth", json!({}))?;
    assert_eq!(health["oldestLedger"], 41);
    assert_eq!(health["latestLedger"], 43);
    assert!(env.rpc("getLedgers", json!({"startLedger": 40})).is_err());
    Ok(())
}
```

`startLedger` is inclusive and `endLedger` is exclusive. The query above covers 40 and 41. Use the response's opaque cursor on subsequent calls and omit `startLedger`. Keep the method, filters and end bound consistent. A cursor from the event stream cannot resume the transactions stream.

| Method | Result array | Maximum page size | Useful assertion |
| --- | --- | ---: | --- |
| `getLedgers` | `ledgers` | 200 | Compare the sequence and close time with the expected close. |
| `getTransactions` | `transactions` | 200 | Match `txHash` and inspect `resultXdr` and `resultMetaXdr`. |
| `getEvents` | `events` | 10,000 | Decode `topic` and `value` as XDR and correlate with the transaction hash. |

Pages default to 100 rows. Persist the cursor **after** committing the corresponding records to your application store. Save the cursor returned by a filtered event scan even when the page is empty. An empty page can still mean the service scanned a range. At the tip, wait for a new ledger before polling again.

## Distinguish expiry from a missing payment

The [history program](../../examples/environment/history.rs) uses a two-ledger window. It pays 10 and 20 stroops on successive ledgers and retrieves each by paging through `getTransactions`. An empty close ages the first receipt out. The payee still has the full 30-stroop increase.

If your saved cursor predates `oldestLedger`, identify the missing interval and backfill it from a suitable history source or a checkpoint with that coverage. Advancing to the oldest available ledger without accounting for the gap loses events. Increasing retention for a new test will help reproduce the original interval.

## Select a transfer without its fee event

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-events
```

```rust
use serde_json::json;
use stellar_colibri::{Event, LocalSigner, TransactionConfig};
use stellar_colibri_testkit::env::{StellarEnv, xdr::{Limits, ScSymbol, ScVal, WriteXdr}};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let payer = LocalSigner::from_seed([1; 32]);
    let to = LocalSigner::from_seed([2; 32]).public_key();
    env.fund(&payer.public_key())?;
    env.fund(&to)?;
    let tx = TransactionConfig::signed_by(&payer).timeout(60);
    let paid = env.client().native_xlm().transfer(to, "1", tx).await?;

    let symbol = ScVal::Symbol(ScSymbol("transfer".try_into()?));
    let topic = symbol.to_xdr_base64(Limits::none())?;
    let page = env.rpc("getEvents", json!({
        "startLedger": 2,
        "filters": [{"type": "contract", "topics": [[topic, "**"]]}]
    }))?;
    let events = page["events"].as_array().ok_or("Missing events")?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["txHash"], paid.submission.hash);
    let event = Event::from_json(events[0].clone())?;
    assert_eq!(event.ledger, 2);
    Ok(())
}
```

`*` matches a single topic. A trailing `**` accepts the remaining topics. The first topic uses an encoded `ScVal::Symbol`. Passing the plain text `transfer` would not match that XDR value. For a production filter, also constrain the contract ID and validate the emitting contract before acting on the event.

## Reference and examples

[Transaction pages](../../examples/environment/history.rs) · [Transfer event](../../examples/environment/events.rs) · [Stream checkpoints](streams.md) · [Closed ledger parsing](history.md)

[Admit, queue and confirm a transaction](environment-submission.md) · [Recover a submission after a lost response](environment-recovery.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
