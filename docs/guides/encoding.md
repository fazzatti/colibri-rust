# XDR, validation and diagnostic data

Stellar RPC often carries XDR in base64. Choose the **inner type** from the response field first. An envelope, a transaction result and a Soroban value are different wire objects.

```rust
use stellar_colibri::{Result, wire, xdr::ScVal};

fn main() -> Result<()> {
    let input = ScVal::U32(42);
    let text = wire::base64(&input)?;
    let decoded: ScVal = wire::from_base64(&text)?;
    assert_eq!(decoded, input);
    assert!(wire::from_base64::<ScVal>("!").is_err());
    Ok(())
}
```

## Pick a representation

| Source | Read | Write |
| --- | --- | --- |
| Raw bytes | `decode::<T>` | `encode` |
| RPC text | `from_base64::<T>` | `base64` |
| Hex fixture | `from_hex::<T>` or `from_hex_with_limit` | `to_hex` |

The codecs apply XDR limits. Set a tighter hex limit when your application knows the maximum size of a field. Use [validation predicates](../reference/runtime/validation.md) for early checks on untyped values and the concrete decoder for a typed result. A syntactically valid hash alone tells you nothing about which network contains it.

## Preserve diagnostic context

At an adapter boundary, identify which field failed, keep the source error and attach only the public identifiers needed to reproduce it. [Diagnostic constructors](../reference/runtime/wire-diagnostics.md) let another wallet or RPC implementation report the same conditions. Avoid dumping the original payload into logs. Once you have an `ScVal`, use [the value codecs](values.md) to interpret it.

## Decode RPC fields in context

An RPC row can contain several base64 strings with different XDR types. Keep the JSON field name beside each decoder. An envelope signature must be checked against the intended network even when the envelope decodes successfully.

| RPC method and field | Rust XDR type |
| --- | --- |
| `getLedgerEntries.entries[].key` | `LedgerKey` |
| `getLedgerEntries.entries[].xdr` | `LedgerEntryData` |
| `getLedgerEntries.entries[].extXdr` | `LedgerEntryExt` |
| `simulateTransaction.transactionData` | `SorobanTransactionData` |
| `getTransaction.envelopeXdr` | `TransactionEnvelope` |
| `getTransaction.resultXdr` | `TransactionResult` |
| `getTransaction.resultMetaXdr` | `TransactionMeta` |
| `getEvents.events[].value` | `ScVal` |

The following [local ledger test](environment.md#add-a-test-dependency) reads an account through RPC and rebuilds the full entry. It checks the returned key and metadata against a direct handle.

```rust
use serde_json::json;
use stellar_colibri::{LocalSigner, wire, xdr::*};
use stellar_colibri_testkit::env::StellarEnv;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let id = LocalSigner::from_seed([1; 32]).public_key();
    env.fund(&id)?;
    let key = LedgerKey::Account(LedgerKeyAccount { account_id: id });
    let encoded = wire::base64(&key)?;
    let result = env.rpc("getLedgerEntries", json!({"keys": [encoded]}))?;
    let row = &result["entries"][0];
    assert_eq!(row["key"], encoded);
    let rebuilt = LedgerEntry {
        data: wire::from_base64(row["xdr"].as_str().ok_or("Missing entry")?)?,
        ext: wire::from_base64(row["extXdr"].as_str().ok_or("Missing extension")?)?,
        last_modified_ledger_seq: u32::try_from(
            row["lastModifiedLedgerSeq"].as_u64().ok_or("Missing ledger")?
        )?,
    };
    assert_eq!(env.entry(&key), Some(rebuilt));
    Ok(())
}
```

A missing row can indicate that the key is absent or expired. Handle the absence before decoding. If several keys were requested, match by the returned key. For a contract value also preserve [the associated TTL](environment-archive.md).

## Enforce a field-specific size limit

```rust
use stellar_colibri::{Result, wire, xdr::ScVal};

fn main() -> Result<()> {
    let v = ScVal::U32(42);
    let hex = wire::to_hex(&v)?;
    let bytes = wire::encode(&v)?.len();
    assert_eq!(hex.len(), bytes * 2);
    assert_eq!(wire::from_hex_with_limit::<ScVal>(&hex, bytes)?, v);
    assert!(wire::from_hex_with_limit::<ScVal>(&hex, bytes - 1).is_err());
    Ok(())
}
```

The limit counts decoded bytes. Enforce a known upper bound before accepting a large user-supplied field and report conversion failures separately from semantic validation errors.

## Reference and examples

[`stellar_colibri::wire`](../reference/runtime/wire.md) · [`stellar_colibri::wire::diagnostics`](../reference/runtime/wire-diagnostics.md) · [`stellar_colibri::validation`](../reference/runtime/validation.md)

[Deploy and invoke a counter](../../examples/contract/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
