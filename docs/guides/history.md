# Parse closed ledgers and operation IDs

Use a closed ledger when you need the transaction order, results and operations as they appeared together. Supply the network passphrase to correlate envelopes with their result hashes.

If your archive stores raw XDR buffers, give `Ledger::from_bytes` the header history entry and the close metadata in that order. This example gets them from a [captured Mainnet record](../../verification/fixtures/ledgers/xdr_lcm-v2_60044284.json) and compares the result with parsing the original JSON directly. Run it from the repository root.

```rust
use stellar_colibri::{Ledger, Result};

fn count(header: &[u8], meta: &[u8], passphrase: &str) -> Result<(u32, usize)> {
    let ledger = Ledger::from_bytes(header, meta, Some(passphrase))?;
    Ok((ledger.sequence(), ledger.transactions()?.len()))
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    use stellar_colibri::{NetworkConfig, wire, xdr::{LedgerCloseMeta, LedgerHeaderHistoryEntry}};

    let bytes = std::fs::read("verification/fixtures/ledgers/xdr_lcm-v2_60044284.json")?;
    let row: serde_json::Value = serde_json::from_slice(&bytes)?;
    let header: LedgerHeaderHistoryEntry =
        wire::from_base64(row["headerXdr"].as_str().ok_or("Missing header")?)?;
    let meta: LedgerCloseMeta =
        wire::from_base64(row["metadataXdr"].as_str().ok_or("Missing metadata")?)?;
    let network = NetworkConfig::mainnet();
    let parsed = count(&wire::encode(&header)?, &wire::encode(&meta)?, network.passphrase())?;
    let direct = Ledger::from_json(row, Some(network.passphrase()))?;
    assert_eq!(parsed, (60_044_284, direct.transactions()?.len()));
    assert!(parsed.1 > 0);
    Ok(())
}
```

The decode and re-encode here stand in for reading binary files. When you have the JSON, pass it directly to `from_json`. When an upstream service already decoded both types, use `from_native` to avoid the extra conversions.

For a typed RPC record, use `from_entry`. Keep the owning `Ledger` alive while borrowing transaction and operation views. Read the transaction result before treating an operation as applied. A failed transaction may still contain the operation you searched for.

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

## Match a confirmed transaction to its ledger

Use [the local ledger](environment.md#add-a-test-dependency) to generate a known payment. Retrieve exactly the ledger of inclusion with `getLedgers`, then parse its header, transaction set and result metadata. This is a useful regression test for an indexer that must link a row back to the original client receipt.

```rust
use serde_json::json;
use stellar_colibri::{Ledger, LocalSigner, TransactionConfig};
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let client = env.client();
    let payer = LocalSigner::from_seed([1; 32]);
    let payee = LocalSigner::from_seed([2; 32]).public_key();
    env.fund(&payer.public_key())?;
    env.fund(&payee)?;
    let tx = TransactionConfig::signed_by(&payer).timeout(60);
    let paid = client.native_xlm().transfer(payee, "1", tx).await?;
    let height = paid.submission.ledger;
    let page = env.rpc("getLedgers", json!({
        "startLedger": height, "endLedger": height + 1
    }))?;
    let ledger = Ledger::from_json(page["ledgers"][0].clone(), Some(client.passphrase()))?;
    assert_eq!(ledger.sequence(), height);
    let transactions = ledger.transactions()?;
    assert_eq!(transactions.len(), 1);
    let row = transactions[0];
    assert_eq!(row.hash(), paid.submission.hash);
    assert_eq!(row.operation_count()?, 1);
    assert_eq!(row.source_account()?, payer.public_key().into());
    Ok(())
}
```

Ledger views borrow their owning `Ledger`. Extract the values you need to keep or retain the owner while processing. For a fee bump, distinguish the transaction source from `fee_source()`. Use the outer hash for reconciliation. For a failed transaction retain the XDR result and operation positions even when the expected balance changes were rolled back.

## Protect indexer identities

Persist the network and the position encoding alongside the numeric ID. A consumer that interprets a historical TOID as a SEP-35 operation ID can match the wrong operation. Keep the encoded value as a decimal string when the storage layer cannot represent a 64-bit integer exactly.

A parsed header alone does not guarantee successful transaction matching. If the hash does not line up, confirm the passphrase and that the header and metadata came from the same response. If a range fell out of retention, switch to an appropriate [history source](streams.md) before checkpointing past it.

## Reference and examples

[`stellar_colibri::ledger_parser`](../reference/runtime/ledger-parser.md) · [`stellar_colibri::toid`](../reference/runtime/toid.md)

[Follow transactions and their operations](../../examples/transaction-streamer/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
