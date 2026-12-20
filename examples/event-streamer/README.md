# Read live and historical events

A contract call can emit events indexed by contract ID and topic. Use an event filter to select candidates and the appropriate schema to decode their values. These examples make read-only public Mainnet requests to Lightsail’s live or archive RPC. They ignore the local Quickstart setting and need no signing key.

## Follow XLM transfers

Open [ingest-live.rs](ingest-live.rs). From the `examples` directory, run

```sh
cargo run --locked --bin ingest-live
```

The stream follows five ledgers starting at the current tip. It prints each matching transfer, including muxed destination information when present. The count depends on activity.

## Replay one KALE ledger

Open [ingest-archive.rs](ingest-archive.rs). From the `examples` directory, run

```sh
cargo run --locked --bin ingest-archive
```

The live server supplies its retention window. Colibri reads historical ledger 59,895,694 through the archive and checks that exactly nine KALE mint events decode.

If a public endpoint is unavailable, retry the read later. No transaction has to be resubmitted.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
