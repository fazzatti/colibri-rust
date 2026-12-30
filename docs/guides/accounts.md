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

## Route deposits without losing precision

Store the routing ID next to the base account. A numeric ID of zero is valid. An ID near the top of the unsigned 64-bit range can lose precision when passed through a JavaScript number. Transfer it as text across that boundary.

```rust
use stellar_colibri::{LocalSigner, MuxedAccount, strkey, wire};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = LocalSigner::from_seed([8; 32]).public_key();
    let first = strkey::muxed_account(&base, 0);
    let last = strkey::muxed_account(&base, u64::MAX);
    assert_ne!(first.to_string(), last.to_string());
    for target in [first, last] {
        let encoded = target.to_string();
        let parsed = encoded.parse::<MuxedAccount>()?;
        assert_eq!(parsed, target);
        assert_eq!(strkey::muxed_to_base(&encoded)?, base);
        assert_eq!(strkey::parse_muxed_account(&wire::encode(&parsed)?)?, target);
    }
    Ok(())
}
```

In a payment service, store the full destination alongside the transaction hash and operation index. Use the G address to find the underlying balance. Credit the beneficiary identified by the M address. An account-level balance alone cannot tell the service which beneficiary to credit.

## Avoid confusing a key with its encoding

```rust
use stellar_colibri::{LocalSigner, Result, strkey, wire};

fn main() -> Result<()> {
    let id = LocalSigner::from_seed([9; 32]).public_key();
    let raw = strkey::public_key(&id);
    let xdr = wire::encode(&id)?;
    assert_eq!(raw.len(), 32);
    assert_eq!(xdr.len(), 36);
    assert_eq!(strkey::account_id(raw), id);
    assert_eq!(strkey::parse_account_id(&xdr)?, id);
    assert!(strkey::parse_account_id(&raw).is_err());
    Ok(())
}
```

XDR includes a discriminant. A printable StrKey carries a type and checksum. Decide which form the receiving API requires before decoding. If an input may also be a contract address, match its variant before attempting to use it as an account. A public address gives no authority to sign.

## Reference and examples

[`stellar_colibri::account`](../reference/runtime/account.md) · [`stellar_colibri::strkey`](../reference/runtime/strkey.md) · [`stellar_colibri::helpers`](../reference/runtime/helpers.md)

[Authorize through delegated accounts](../../examples/delegated-signers/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
