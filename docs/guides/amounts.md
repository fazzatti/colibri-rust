# Amounts, precision and rounding

Keep the number of decimal places with the asset. A classic amount has seven places. A token contract supplies its own scale. Use text for human input and integers for the smallest units.

```rust
use stellar_colibri::{Amount, Result, amount::{from_decimals, to_decimals}};

fn main() -> Result<()> {
    let payment: Amount = "0.0000001".parse()?;
    assert_eq!(payment.stroops(), 1);
    let token_units = from_decimals("1.230", 3)?;
    assert_eq!(token_units.to_string(), "1230");
    assert_eq!(to_decimals(token_units, 3)?, "1.23");
    Ok(())
}
```

`Amount::from_stroops` accepts a nonnegative value through `i64::MAX`. The parser rejects signs, whitespace and scientific notation. The type admits zero even when an operation requires a positive value. `DecimalInput` also accepts a `BigInt` as **already scaled**. Passing `1230` as an integer and `"1230"` as text produces different results at scale three.

## Decide where precision may be lost

```rust
use stellar_colibri::amount::{ExcessFraction, from_decimals, from_decimals_with};

assert!(from_decimals("1.239", 2).is_err());
let units = from_decimals_with("1.239", 2, ExcessFraction::Truncate).unwrap();
assert_eq!(units.to_string(), "123");
```

The default is `ExcessFraction::Error`. Explicit truncation drops excess digits toward zero. For display, `to_decimals_with` accepts `FormatOptions`. By default it trims trailing zeros and has no fractional cap. `max_fraction_digits` limits displayed digits by truncation. Retain the original units for signing.

## Reference and examples

[`stellar_colibri::amount`](../reference/runtime/amount.md)

[Manage an issued Stellar asset](../../examples/stellar-asset/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
