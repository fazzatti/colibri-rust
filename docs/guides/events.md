# Filter events and decode their payloads

Choose the event kind and emitting contract first. Narrow the results with topic positions, then decode the payload using the emitter’s schema. A matching symbol by itself is insufficient to identify a token transfer.

## Test a filter without a stream

```rust
use stellar_colibri::{EventFilter, EventType, Result, ScVal, event::Segment, values};

fn main() -> Result<()> {
    let filter = EventFilter::new()
        .of_type(EventType::Contract)
        .topic(vec![Segment::Exact(values::symbol("count")?), Segment::Any]);
    assert!(filter.matches_topics(&[values::symbol("count")?, ScVal::U32(7)])?);
    assert!(!filter.matches_topics(&[values::symbol("reset")?, ScVal::U32(7)])?);
    Ok(())
}
```

`Segment::Exact` matches a typed value. `Any` consumes one topic. `Rest` can match zero or more. Check `to_raw_event_filter` before sending a filter to RPC. Local matching and the RPC topic grammar have separate validation.

## Subscribe to a standard event

```rust
use stellar_colibri::{ContractId, EventFilter, EventType, Result, event::sac::MintEvent};

fn mints(id: ContractId) -> Result<EventFilter> {
    Ok(EventFilter::new().contract(id).of_type(EventType::Contract)
        .topic(MintEvent::to_topic_filter(&[])?))
}
```

Use `RpcStreamer::event(network, vec![filter])` with the result. The SAC and SEP-41 modules provide typed templates for standard layouts. Check the relevant variants for muxed recipients and extensions. For a custom deployment, `Contract::load_events` loads the registry. Compare the spec version against the ledger being replayed.

Keep the original `EventId`, topics and data until the record is durable. For a historical backfill use `parse_events_from_ledger_close_meta`. For live work see [stream checkpoints](streams.md).

## Match a declared contract event

```rust
use stellar_colibri::{Event, Result, Spec, contract::events::ContractEventRegistry};

fn recognized(spec: &Spec, event: &Event) -> Result<bool> {
    let registry = ContractEventRegistry::new(spec, Default::default())?;
    Ok(registry.parse(event)?.is_some())
}
```

In an indexer, construct the registry once for each spec version. `list` exposes declarations. `get` expects one named definition and `at` selects an occurrence when names repeat. `parse` separates a nonmatch from a decoding failure. Use `try_decode_as` for a typed optional match and `decode_as` when that declaration is required. Check the emitting contract when using an unbound registry.

## Reference and examples

[`stellar_colibri::event`](../reference/runtime/event.md) · [`stellar_colibri::event::sac`](../reference/runtime/event-sac.md) · [`stellar_colibri::event::sep41`](../reference/runtime/event-sep41.md) · [`stellar_colibri::contract::events`](../reference/runtime/contract-events.md)

[Read live and historical events](../../examples/event-streamer/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
