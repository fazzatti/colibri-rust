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

let change = ResourceChange::Pad(Adjustment::Amount(500));
assert_eq!(change.resolve(10_000, "instructions").unwrap(), 10_500);
```

`Keep` retains the simulated value, `Override` supplies an absolute amount and `Pad` adds units or a percentage. Configure `instructions`, `disk_read_bytes`, `write_bytes` and `resource_fee` independently. `TransactionResources::apply` changes the requested dimensions. To price the extra work, use `get_network_resource_settings` and `calculate_resource_padding` and apply the resulting configuration once after the last simulation. Recalculate after changing the invocation.

## Reference and examples

[`stellar_colibri::resources`](../reference/runtime/resources.md)

[Choose a transaction fee](../../examples/fees/README.md) · [Control a Soroban resource budget](../../examples/resources/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
