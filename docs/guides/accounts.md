# Accounts, addresses and muxed recipients

Use an `AccountId` for a classic account, a `MuxedAccount` for a destination with an optional routing ID and an `ScAddress` for the Soroban address union. A `ContractId` identifies a contract. Choose the target type before parsing user input.

## Keep the routing ID

A deposit service can distinguish transfers to the same account by assigning a different numeric ID to each recipient. Preserve the M address as part of your payment record.

```rust
use stellar_colibri::{LocalSigner, Result, account::NativeAccount, strkey};

fn main() -> Result<()> {
    let owner = LocalSigner::generate_random();
    let account = NativeAccount::new(owner.public_key());
    let deposit = account.muxed_address(42);
    let encoded = deposit.to_string();
    assert!(encoded.starts_with('M'));
    assert_eq!(&strkey::muxed_to_base(&encoded)?, account.address());
    assert!(account.signer().is_err());
    Ok(())
}
```

`muxed_to_base` deliberately discards routing information. Use it for account lookups. Forward the original muxed destination for operations that accept it. `muxed_sc_address` builds the corresponding Soroban form.

## Choose who owns the key

- `NativeAccount::new` and `from_address` create address handles. Use `account_key` or `trustline_key` to query state.
- `from_master_signer` attaches a signing capability. Use `shared_signer` when several components need the same keypair.
- `StrKeyType::detect` classifies encoded text. Use the corresponding parser or `validate` for the expected type before accepting a key. For binary input, `parse_account_id` and `parse_muxed_account` check byte forms.

See [signer capabilities](signing.md) before adding a private key to a process that only reads the ledger.

## Reference and examples

[`stellar_colibri::account`](../reference/runtime/account.md) · [`stellar_colibri::strkey`](../reference/runtime/strkey.md) · [`stellar_colibri::helpers`](../reference/runtime/helpers.md)

[Authorize through delegated accounts](../../examples/delegated-signers/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
