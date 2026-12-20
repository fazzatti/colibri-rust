# Parse closed ledgers and operation IDs

Use a closed ledger when you need the transaction order, results and operations as they appeared together. Supply the network passphrase to correlate envelopes with their result hashes.

```rust
use stellar_colibri::{Ledger, Result};

fn count(header: &[u8], meta: &[u8], passphrase: &str) -> Result<(u32, usize)> {
    let ledger = Ledger::from_bytes(header, meta, Some(passphrase))?;
    Ok((ledger.sequence(), ledger.transactions()?.len()))
}
```

Use `from_json` for an untyped RPC record, `from_entry` for a typed one and `from_native` for decoded XDR. Keep the owning `Ledger` alive while borrowing transaction and operation views. Read the transaction result before treating an operation as applied. A failed transaction may still contain the operation you searched for.

## Preserve position conventions

```rust
use stellar_colibri::{Result, Sep35OperationId, Toid};

fn main() -> Result<()> {
    let historical = Toid::new(42, 2, 1)?;
    let standard = Sep35OperationId::new(42, 2, 1)?;
    assert_eq!(historical.position(), standard.position());
    assert_ne!(historical.value(), standard.value());
    assert_eq!(historical.to_string().parse::<Toid>()?, historical);
    Ok(())
}
```

The constructors take a ledger sequence, transaction order and one-based operation index. The two encodings differ by one. Use the type requested by the consumer. Transaction orders run from 1 through 1,048,575 and operation positions from 1 through 4,095. A historical cursor can also contain reserved positions. Keep packed IDs as decimal text across systems that use floating-point JSON numbers.

## Reference and examples

[`stellar_colibri::ledger_parser`](../reference/runtime/ledger-parser.md) · [`stellar_colibri::toid`](../reference/runtime/toid.md)

[Follow transactions and their operations](../../examples/transaction-streamer/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
