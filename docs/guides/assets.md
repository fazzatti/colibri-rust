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

## Issue and redeem credit locally

Try this with the [in-memory ledger](environment.md#add-a-test-dependency). The issuer creates credit by paying the holder. The holder redeems it by returning the credit to the issuer. A zero-limit change can remove a trustline once its balance and liabilities permit removal.

```rust
use stellar_colibri::{LocalSigner, TransactionConfig, asset, ledger::keys, xdr::LedgerKey};
use stellar_colibri_testkit::env::StellarEnv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let issuer = LocalSigner::from_seed([4; 32]);
    let holder = LocalSigner::from_seed([5; 32]);
    env.fund(&issuer.public_key())?;
    env.fund(&holder.public_key())?;
    let usd = asset::issued_asset("USD", issuer.public_key())?;
    let key = LedgerKey::Trustline(keys::trustline(
        &holder.public_key(), asset::trustline_asset(&usd)
    ));
    let credits = env.client().asset(usd);
    let holder_tx = || TransactionConfig::signed_by(&holder).timeout(60);
    credits.change_trust("20", holder_tx()).await?;
    credits.mint(holder.public_key(), "12.50",
        TransactionConfig::signed_by(&issuer).timeout(60)).await?;
    assert_eq!(credits.balance(&holder.public_key()).await?, 125_000_000);
    credits.burn("12.50", holder_tx()).await?;
    assert_eq!(credits.balance(&holder.public_key()).await?, 0);
    assert!(env.entry(&key).is_some());
    credits.change_trust("0", holder_tx()).await?;
    assert!(env.entry(&key).is_none());
    Ok(())
}
```

Zero credit and an absent trustline are different states. If the final change fails, inspect open offers, liabilities and any remaining credit. For an issuer requiring authorization, [authorize the line](../../examples/stellar-asset/authorization.rs) before issuing. Test clawback settings on a new trustline established after the issuer enables the relevant flags.

## Identify who can authorize the movement

| Flow | Authority to check | Useful postcondition |
| --- | --- | --- |
| Classic issuance | Issuer and holder's trustline policy | Holder's balance increased within its limit. |
| Classic redemption | Holder | Credit fell and the line remains until explicitly removed. |
| SEP-41 `transfer` | Owner of the balance | Sender and recipient balances reflect the token's own precision. |
| SEP-41 `transfer_from` | Authorized spender | The allowance and its expiration ledger cover the transfer. |

For contract tokens, query `decimals` at the contract boundary. An issued asset with the same display code is not proof of token identity. Store the network and exact asset or contract ID with the amount.

## Reference and examples

[`stellar_colibri::asset`](../reference/runtime/asset.md)

[Manage an issued Stellar asset](../../examples/stellar-asset/README.md) · [Spend a token allowance](../../examples/sep41-token/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
