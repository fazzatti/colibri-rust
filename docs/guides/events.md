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

A provider accepts contract IDs as strings and exact topic segments as base64 XDR. Build the filter from the standard declaration and inspect the outgoing JSON locally. The sample ID is for native XLM on Mainnet.

```rust
use stellar_colibri::{ContractId, EventFilter, EventType, Result, event::sac::MintEvent};

fn mints(id: ContractId) -> Result<EventFilter> {
    Ok(EventFilter::new().contract(id).of_type(EventType::Contract)
        .topic(MintEvent::to_topic_filter(&[])?))
}

fn main() -> Result<()> {
    let xlm = "CAS3J7GYLGXMF6TDJBBYYSE3HQ6BBSMLNUQ34T6TZMYMW2EVH34XOWMA";
    let request = mints(xlm.parse()?)?.to_raw_event_filter()?;
    assert_eq!(request["contractIds"][0], xlm);
    assert_eq!(request["type"], "contract");
    assert!(request["topics"][0][0].is_string());
    Ok(())
}
```

Use `RpcStreamer::event(network, vec![filter])` with the result. The SAC and SEP-41 modules provide typed templates for standard layouts. Check the relevant variants for muxed recipients and extensions. For a custom deployment, `Contract::load_events` loads the registry. Compare the spec version against the ledger being replayed.

Keep the original `EventId`, topics and data until the record is durable. For a historical backfill use `parse_events_from_ledger_close_meta`. For live work see [stream checkpoints](streams.md).

## Match a declared contract event

Verify the negative case before using a registry to dispatch an arbitrary stream. This example feeds an actual transfer to the counter's event registry. An event can be valid for its emitter and still have no matching declaration in another contract.

```rust
use stellar_colibri::{Event, Result, Spec, contract::events::ContractEventRegistry};

fn recognized(spec: &Spec, event: &Event) -> Result<bool> {
    let registry = ContractEventRegistry::new(spec, Default::default())?;
    Ok(registry.parse(event)?.is_some())
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    use stellar_colibri::{EventFilter, event::{ledger_events, sac}, wire};

    let wasm = std::fs::read("examples/contract-bindings/contract/counter.wasm")?;
    let spec = Spec::from_wasm(&wasm)?;
    let bytes = std::fs::read("verification/fixtures/ledgers/xdr_lcm-v2_60044284.json")?;
    let row: serde_json::Value = serde_json::from_slice(&bytes)?;
    let ledger = wire::from_base64(row["metadataXdr"].as_str().ok_or("Missing metadata")?)?;
    let filter = EventFilter::new().topic(sac::TransferEvent::to_topic_filter(&[])?);
    let first = ledger_events(&ledger, &[filter])?.next().ok_or("No transfer")??;
    assert!(!recognized(&spec, &first)?);
    Ok(())
}
```

For the matching case, [deploy the counter and decode a change](generated.md#decode-a-generated-event). Both examples use the files bundled in the repository.

In an indexer, construct the registry once for each spec version. `list` exposes declarations. `get` expects one named definition and `at` selects an occurrence when names repeat. `parse` returns `None` when no declaration decodes the event. Multiple successful matches are ambiguous and return an error. To diagnose a malformed event against a known schema, choose the declaration explicitly. Use `try_decode_as` for a typed optional match and `decode_as` when that declaration is required. Check the emitting contract when using an unbound registry.

## Decode a recorded transfer from ledger metadata

For a repeatable indexer test, load [the captured Mainnet ledger](../../verification/fixtures/ledgers/xdr_lcm-v2_60044284.json) from the repository root. No public request is needed. The filter identifies the native Stellar Asset Contract on that network, then uses the transfer schema to select the expected topics.

```rust
use serde_json::Value;
use stellar_colibri::{EventFilter, EventType, event::{ledger_events, sac}, wire};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("verification/fixtures/ledgers/xdr_lcm-v2_60044284.json")?;
    let row: Value = serde_json::from_slice(&bytes)?;
    let ledger = wire::from_base64(row["metadataXdr"].as_str().ok_or("Missing metadata")?)?;
    let xlm = "CAS3J7GYLGXMF6TDJBBYYSE3HQ6BBSMLNUQ34T6TZMYMW2EVH34XOWMA";
    let filter = EventFilter::new()
        .contract(xlm.parse()?)
        .of_type(EventType::Contract)
        .topic(sac::TransferEvent::to_topic_filter(&[])?);
    let mut total = 0;
    let mut routed = 0;
    for row in ledger_events(&ledger, &[filter])? {
        let event = row?;
        assert_eq!(event.ledger, 60_044_284);
        let transfer = sac::TransferEvent::from_event(&event)?;
        total += 1;
        if transfer.to_muxed_id.is_some() {
            routed += 1;
        }
    }
    assert_eq!(total, 45);
    assert!(routed > 0 && routed < total);
    Ok(())
}
```

The fixture contains transfers with and without a muxed routing ID. Preserve that optional value before normalizing the address for an account lookup. Do not reuse the Mainnet contract ID when replaying on a standalone network. Resolve the contract for the network being indexed.

## Make a decoder failure recoverable

Persist the network identity, emitting contract, event ID, transaction hash, ledger and raw topics and payload. A new event variant can often be decoded later from these fields. If a transfer lacks a required field or has an unexpected type, quarantine the record with its original cursor before advancing the application checkpoint.

A transaction can emit several events. Deduplicating solely by transaction hash can drop legitimate transfers. Use the network and event identity together, then test [paging with a small limit](environment-history.md) to exercise resumption mid-ledger.

## Reference and examples

[`stellar_colibri::event`](../reference/runtime/event.md) · [`stellar_colibri::event::sac`](../reference/runtime/event-sac.md) · [`stellar_colibri::event::sep41`](../reference/runtime/event-sep41.md) · [`stellar_colibri::contract::events`](../reference/runtime/contract-events.md)

[Read live and historical events](../../examples/event-streamer/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
