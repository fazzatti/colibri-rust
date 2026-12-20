# Typed values, dynamic maps and specifications

Choose a codec by what you know about the contract. A known Rust type can implement `SorobanValue`. A runtime-loaded interface supplies parameter names and ABI types. An event indexer may need to preserve unknown values unchanged.

## Decode a record without losing type information

```rust
use stellar_colibri::{Result, values::{self, SorobanValue}, xdr::ScVal};

fn main() -> Result<()> {
    let value = values::record([("count", ScVal::U32(7))])?;
    let fields = values::map_ref(&value)?;
    let count = values::record_field(fields, "count")?;
    assert_eq!(u32::from_scval(count)?, 7);
    assert!(bool::from_scval(count).is_err());
    Ok(())
}
```

A symbol key and a string key with the same text have different tags. `record` builds symbol-keyed fields. `map` accepts explicit `ScVal` keys. `parse_entries` preserves mixed and duplicate keys when inspecting input. Use `parse_scval` for a dynamic view and retain the original for lossless forwarding.

## Encode a tagged alternative

```rust
use stellar_colibri::{Result, values, xdr::ScVal};

fn main() -> Result<()> {
    let value = values::union("Count", vec![ScVal::U32(7)])?;
    let (_, payload) = values::split_union(&value)?;
    assert_eq!(payload, &[ScVal::U32(7)]);
    Ok(())
}
```

Check the tag before decoding a payload, even when two alternatives have the same shape. For vectors, `exact_vector` checks the required length. See [contract calls](contracts.md) for named input and [generated bindings](generated.md) for checking the same shapes at compile time.

## Inspect a specification before preparing a call

```rust
use serde_json::Value;
use stellar_colibri::{Result, ScVal, Spec};

fn encode(wasm: &[u8], method: &str, arguments: &Value) -> Result<Vec<ScVal>> {
    let spec = Spec::from_wasm(wasm)?;
    spec.encode_arguments(method, arguments)
}
```

`from_wasm` reads the interface embedded in the executable. Use `from_xdr` for encoded spec entries or `from_base64` for a list of base64 entries. `functions` enumerates callable declarations. `encode_arguments` arranges named fields in ABI order. On the return path, `decode_result` uses the method’s declared output. Reuse the same spec for both directions.

## Reference and examples

[`stellar_colibri::values`](../reference/runtime/values.md) · [`stellar_colibri::spec`](../reference/runtime/spec.md)

[Generate a typed counter client](../../examples/contract-bindings/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
