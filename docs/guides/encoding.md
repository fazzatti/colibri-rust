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

## Reference and examples

[`stellar_colibri::wire`](../reference/runtime/wire.md) · [`stellar_colibri::wire::diagnostics`](../reference/runtime/wire-diagnostics.md) · [`stellar_colibri::validation`](../reference/runtime/validation.md)

[Deploy and invoke a counter](../../examples/contract/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
