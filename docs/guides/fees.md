# Fee policies and Soroban resources

Separate the inclusion bid from the Soroban resource charge. All fee values here are integer **stroops**. The signed bid and the confirmed fee charged can differ.

```rust
use stellar_colibri::{Result, transaction::{FeeStage, TransactionFee}};

fn main() -> Result<()> {
    let stage = FeeStage::Build;
    assert_eq!(TransactionFee::default().total(2, 0, stage)?, 200);
    assert_eq!(TransactionFee::Inclusion(301).total(2, 0, stage)?, 301);
    assert_eq!(TransactionFee::Max(500).total(2, 100, stage)?, 500);
    Ok(())
}
```

| Policy | Calculation | Useful when |
| --- | --- | --- |
| `Base(n)` | Multiply by operation count and add resource fees once | Each operation has the same bid. Default `n = 100` |
| `Inclusion(n)` | Add the resource charge to a total inclusion bid | The total may have a remainder across operations |
| `Max(n)` | Reserve resource fees inside a fixed total | You have an absolute spending ceiling |

Supply the policy with `TransactionConfig::fee`. A cap too small for the resources and required inclusion bid fails validation. `FeeStage` selects construction or assembly diagnostics.

## Pad a simulated limit

```rust
use stellar_colibri::resources::{Adjustment, ResourceChange};

fn main() {
    let change = ResourceChange::Pad(Adjustment::Amount(500));
    assert_eq!(change.resolve(10_000, "instructions").unwrap(), 10_500);
}
```

`Keep` retains the simulated value, `Override` supplies an absolute amount and `Pad` adds units or a percentage. Configure `instructions`, `disk_read_bytes`, `write_bytes` and `resource_fee` independently. `TransactionResources::apply` changes the requested dimensions. To price the extra work, use `get_network_resource_settings` and `calculate_resource_padding` and apply the resulting configuration once after the last simulation. Recalculate after changing the invocation.

## Evaluate a spending ceiling before asking for a signature

Imagine an invocation whose simulated resource fee is 3,400 stroops. For a single operation at the standard 100-stroop floor, the minimum total in this example is 3,500. Increasing the inclusion bid while retaining a hard total changes how much room is available for resources.

```rust
use serde_json::json;
use stellar_colibri::{Result, transaction::{FeeStage, TransactionFee}};

fn main() -> Result<()> {
    let stage = FeeStage::Assemble;
    assert_eq!(TransactionFee::Base(250).total(1, 3_400, stage)?, 3_650);
    assert_eq!(TransactionFee::Inclusion(400).total(1, 3_400, stage)?, 3_800);
    let cap = TransactionFee::from_json(&json!({"max": "3500"}), stage)?;
    assert_eq!(cap.total(1, 3_400, stage)?, 3_500);
    assert!(cap.total(1, 3_401, stage).is_err());
    assert!(TransactionFee::from_json(&json!({"max": 3500}), stage).is_err());
    Ok(())
}
```

The JSON policy accepts a single field and a string of decimal stroops. Preserve integer units across service boundaries. If the cap is too small, report the required amount or seek a revised cap. Repeating the same calculation cannot create more room.

## Check what the network actually charged

Use [the local auction](environment-fees.md#reproduce-surge-pricing) to see a 900-stroop bid clear at 500. Then [measure a contract invocation](environment-contracts.md) to separate inclusion, actual resources and refunds. Compare these values in order.

- The signed envelope records the offered total. The Soroban extension identifies the resource component.
- The receipt records the inclusion rate and the final charge. The fee payer can differ from the operation source.
- The host counters describe execution. A padded simulation limit does not prove that the contract consumed that amount.

If the budget changes after signing, prepare the transaction again before requesting signatures. A fee bump can alter the inclusion bid while keeping the original signed transaction intact.

## Reference and examples

[`stellar_colibri::resources`](../reference/runtime/resources.md)

[Choose a transaction fee](../../examples/fees/README.md) · [Control a Soroban resource budget](../../examples/resources/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
