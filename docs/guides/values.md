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

Read the [counter's Wasm](../../examples/contract/contract/counter.wasm) from the repository root. Its `increment` function takes a `u32` named `by`. A JSON number carries neither the expected width nor the signedness, so use the contract's spec to choose the XDR variant.

```rust
use serde_json::Value;
use stellar_colibri::{Result, ScVal, Spec};

fn encode(wasm: &[u8], method: &str, arguments: &Value) -> Result<Vec<ScVal>> {
    let spec = Spec::from_wasm(wasm)?;
    spec.encode_arguments(method, arguments)
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let wasm = std::fs::read("examples/contract/contract/counter.wasm")?;
    let valid = serde_json::json!({"by": 3});
    assert_eq!(encode(&wasm, "increment", &valid)?, [ScVal::U32(3)]);
    let negative = serde_json::json!({"by": -1});
    assert!(encode(&wasm, "increment", &negative).is_err());
    Ok(())
}
```

`from_wasm` reads the interface embedded in the executable. Use `from_xdr` for encoded spec entries or `from_base64` for a list of base64 entries. `functions` enumerates callable declarations. `encode_arguments` arranges named fields in ABI order. On the return path, `decode_result` uses the method’s declared output. Reuse the same spec for both directions.

## Canonicalize a map and detect duplicate keys

A map must have a unique, ordered sequence of typed keys. Construct the map through `values::map` when insertion order comes from a JSON object or a database. This also prevents a later value from silently overwriting an earlier value for the same key.

```rust
use stellar_colibri::{Result, values, wire, xdr::ScVal};

fn main() -> Result<()> {
    let a = (ScVal::I32(-1), ScVal::U32(2));
    let b = (ScVal::I32(3), ScVal::U32(4));
    let first = values::map([a.clone(), b.clone()])?;
    let second = values::map([b, a.clone()])?;
    assert_eq!(wire::base64(&first)?, wire::base64(&second)?);
    assert_eq!(values::map_ref(&first)?[0].key, ScVal::I32(-1));
    assert!(values::map([a.clone(), a]).is_err());
    Ok(())
}
```

## Check a response shape before taking fields

```rust
use stellar_colibri::{Result, values::{self, SorobanValue}, xdr::ScVal};

fn main() -> Result<()> {
    let answer = values::vector(vec![ScVal::Bool(true), ScVal::U32(12)])?;
    let pair = values::exact_vector(&answer, 2)?;
    assert!(bool::from_scval(&pair[0])?);
    assert_eq!(u32::from_scval(&pair[1])?, 12);
    assert!(values::exact_vector(&answer, 3).is_err());
    assert!(i32::from_scval(&pair[1]).is_err());
    Ok(())
}
```

Even a small positive `U32` is a different wire type from `I32`. If decoding breaks after an upgrade, compare the function signature, record field names, union alternatives and value tags with the deployed specification. Use [generated bindings](generated.md) when that interface is part of the application's build.

## Reference and examples

[`stellar_colibri::values`](../reference/runtime/values.md) · [`stellar_colibri::spec`](../reference/runtime/spec.md)

[Generate a typed counter client](../../examples/contract-bindings/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
