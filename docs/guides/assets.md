# Classic assets, trustlines and token contracts

A classic asset is either native XLM or a code paired with an issuer. Two issuers can use the same code. Include the issuer in stored identifiers and compare typed assets before acting on them.

## Build a trustline operation offline

```rust
use stellar_colibri::{Client, LocalSigner, NetworkConfig, Result, asset};

fn main() -> Result<()> {
    let issuer = LocalSigner::generate_random().public_key();
    let credit = asset::issued_asset("USD", issuer)?;
    let name = asset::canonical(&credit);
    assert!(name.starts_with("USD:"));
    let client = Client::new(NetworkConfig::testnet())?;
    let usd = client.asset(credit);
    let _operation = usd.change_trust_operation("1000", None)?;
    Ok(())
}
```

The holder sets the limit, expressed here in display units. The operation inherits the transaction source. Submit it from the holder before transferring credit. Check the issuer’s authorization policy and the holder’s remaining limit. XLM has no trustline.

## Choose the right handle

| Handle | Identity | Amount returned by `balance` |
| --- | --- | --- |
| `client.native_xlm()` or `client.asset(asset)` | Classic asset | `i64` in stroops |
| `asset.to_contract()?` | Network-specific Stellar Asset Contract | Contract representation of the classic asset |
| `client.token(id)` | Deployed SEP-41 contract | `i128` in the token’s smallest units |

Deriving a contract handle does not deploy the contract. Confirm availability on the chosen network. The [asset reference](../reference/runtime/asset.md) separates shared `TokenMethod` variants from SAC-specific `SacMethod` operations.

```no_run
use stellar_colibri::{Client, ColibriError, ContractId, Result, to_decimals, xdr::ScAddress};

async fn display(client: &Client, id: ContractId, holder: &ScAddress) -> Result<String> {
    let token = client.token(id);
    let scale = i32::try_from(token.decimals().await?).map_err(ColibriError::from_error)?;
    let units = token.balance(holder).await?;
    to_decimals(units, scale)
}
```

Check a third-party token’s interface and expected decimal range before using it. `transfer` authorizes the owner’s movement. `transfer_from` uses a spender and an allowance. Distinguish the token owner, the transaction source and the account paying fees.

## Reference and examples

[`stellar_colibri::asset`](../reference/runtime/asset.md)

[Manage an issued Stellar asset](../../examples/stellar-asset/README.md) · [Spend a token allowance](../../examples/sep41-token/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
