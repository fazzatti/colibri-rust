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

fn main() {
    assert!(from_decimals("1.239", 2).is_err());
    let units = from_decimals_with("1.239", 2, ExcessFraction::Truncate).unwrap();
    assert_eq!(units.to_string(), "123");
}
```

The default is `ExcessFraction::Error`. Explicit truncation drops excess digits toward zero. For display, `to_decimals_with` accepts `FormatOptions`. By default it trims trailing zeros and has no fractional cap. `max_fraction_digits` limits displayed digits by truncation. Retain the original units for signing.

## Keep the invoice amount separate from its display

Consider a token with three decimal places. A summary screen may show two places, but a payment or a refund must keep the original integer units.

```rust
use stellar_colibri::{Result, amount::{FormatOptions, from_decimals, to_decimals_with}};

fn main() -> Result<()> {
    let units = from_decimals("19.999", 3)?;
    let short = to_decimals_with(units.clone(), 3, FormatOptions {
        max_fraction_digits: Some(2),
        ..Default::default()
    })?;
    assert_eq!(short, "19.99");
    assert_eq!(units.to_string(), "19999");
    assert_ne!(from_decimals(short.as_str(), 3)?, units);
    let fixed = to_decimals_with(12_500_i64, 3, FormatOptions {
        trim_trailing_zeros: false,
        ..Default::default()
    })?;
    assert_eq!(fixed, "12.500");
    Ok(())
}
```

Truncating to two displayed places drops nine smallest units in this example. A display policy cannot decide whether a ledger operation may discard those units. For transfers, reject excess precision or obtain an explicit business rule before scaling.

## Validate boundaries before building the operation

```rust
use stellar_colibri::Amount;

fn main() {
    assert!(Amount::from_stroops(-1_i64).is_err());
    assert_eq!(Amount::from_stroops(i64::MAX).unwrap().stroops(), i64::MAX);
    assert!(Amount::from_stroops(i128::from(i64::MAX) + 1).is_err());
    assert!("1e-7".parse::<Amount>().is_err());
    assert_eq!("0.1000000".parse::<Amount>().unwrap().stroops(), 1_000_000);
}
```

A valid quantity can still be invalid for a particular operation. A transfer needs a positive amount, while a zero trustline limit requests removal. A sender also needs the balance to cover reserves and fees. Read [classic assets](assets.md) before choosing the amount type for a token or an issued asset.

## Reference and examples

[`stellar_colibri::amount`](../reference/runtime/amount.md)

[Manage an issued Stellar asset](../../examples/stellar-asset/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
