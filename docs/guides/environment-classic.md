# Test classic operations and rollback

Test a classic flow by writing through the client and checking the actual XDR that the next client would read. Use [fixture accounts](environment-accounts.md) for unrelated setup. When the business rule concerns account creation, sponsorship, trust or authorization, submit the real operations.

## Issue credit and read the trustline

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-asset
```

```rust
use stellar_colibri::{LocalSigner, TransactionConfig, asset, ledger::keys};
use stellar_colibri_testkit::env::{StellarEnv, xdr::{LedgerEntryData, LedgerKey}};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = StellarEnv::new();
    let issuer = LocalSigner::from_seed([3; 32]);
    let holder = LocalSigner::from_seed([4; 32]);
    env.fund(&issuer.public_key())?;
    env.fund(&holder.public_key())?;

    let credit = asset::issued_asset("DEMO", issuer.public_key())?;
    let key = LedgerKey::Trustline(keys::trustline(
        &holder.public_key(), asset::trustline_asset(&credit)
    ));
    let token = env.client().asset(credit);
    token.change_trust("25", TransactionConfig::signed_by(&holder).timeout(60)).await?;
    token.mint(holder.public_key(), "12.5",
        TransactionConfig::signed_by(&issuer).timeout(60)).await?;

    let stored = env.entry(&key).ok_or("Missing trustline")?;
    let LedgerEntryData::Trustline(line) = stored.data else {
        return Err("Wrong ledger entry type".into());
    };
    assert_eq!(line.limit, 250_000_000);
    assert_eq!(line.balance, 125_000_000);
    assert_eq!(token.balance(&holder.public_key()).await?, line.balance);
    Ok(())
}
```

The holder authorizes the limit. The issuer signs the issuance. The code and issuer together identify the trustline. Display amounts are scaled to seven decimal places. A holder with enough XLM for the payment fee can still lack the extra reserve for the line.

## Check atomic rollback

```sh
cargo run --locked --manifest-path examples/Cargo.toml --bin env-rollback
```

The [rollback program](../../examples/environment/rollback.rs) sends a payment to an existing account and another to an absent destination in the same transaction. The envelope passes admission. The second operation fails with `PaymentResult::NoDestination`. The ledger records a failed transaction.

| What to inspect | Expected in this case |
| --- | --- |
| `receipt.is_success()` | `false` |
| `receipt.result.result` | `TxFailed` with a payment failure at operation index 1 |
| First recipient's XLM balance | Unchanged, even though the first operation could succeed in isolation |
| Payer's XLM balance | Lower by the 200-stroop fee |
| Payer's sequence | Incremented by 1 |

A missing signature or an invalid sequence can prevent admission instead. In that case inspect the [admission result](environment-submission.md#read-the-acknowledgement). Do not assume an operation charged a fee until you know it was included.

## Choose assertions for other operations

Look for the `OperationBody` variant your application builds. These are the classic operations handled by the [local dispatcher](../../stellar-colibri-testkit/src/env/classic.rs) and its [offer handler](../../stellar-colibri-testkit/src/env/classic/offers.rs). The last column links to executable cases showing the setup and failure paths.

| Workflow | XDR operation | What to assert |
| --- | --- | --- |
| [Accounts](environment-accounts.md) | `CreateAccount`, `AccountMerge`, `BumpSequence` | [Check the destination credit](../../stellar-colibri-testkit/tests/unit/accounts.rs), the merged account's removal and the next accepted source sequence. |
| [Account policy](signing.md) | `SetOptions`, `ManageData` | [Change a threshold or signer](../../stellar-colibri-testkit/tests/unit/accounts.rs) and sign the next envelope under the new policy. Creating and deleting account data changes reserve requirements. |
| [Credit assets](assets.md) | `Payment`, `ChangeTrust`, `AllowTrust`, `SetTrustLineFlags`, `Clawback` | [Inspect trustline flags and balances](../../stellar-colibri-testkit/tests/unit/assets.rs) after issuance, authorization, transfer or clawback. Try an unauthorized recipient. |
| [Offers](markets.md) | `ManageSellOffer`, `ManageBuyOffer`, `CreatePassiveSellOffer` | [Check partial fills](../../stellar-colibri-testkit/tests/unit/markets.rs), residual offer IDs and liabilities. A passive offer at the same price is a useful boundary case. |
| [Routed payments](markets.md#set-a-bound-on-a-routed-payment) | `PathPaymentStrictReceive`, `PathPaymentStrictSend` | [Set the source maximum or destination minimum](../../stellar-colibri-testkit/tests/unit/markets.rs). If a later hop fails, inspect both assets and the intermediate offers for rollback. |
| [Pools](markets.md) | `LiquidityPoolDeposit`, `LiquidityPoolWithdraw` | [Compare the pool and share trustline](../../stellar-colibri-testkit/tests/unit/markets.rs) before deposit and after withdrawal. |
| [Claims](claims.md) | `CreateClaimableBalance`, `ClaimClaimableBalance`, `ClawbackClaimableBalance` | [Keep the balance ID](../../stellar-colibri-testkit/tests/unit/claims.rs). Test each predicate at its deadline, then check removal and release of the reserve. |
| [Sponsorship](claims.md#sponsor-a-reserve) | `BeginSponsoringFutureReserves`, `EndSponsoringFutureReserves`, `RevokeSponsorship` | [Check both reserve counters](../../stellar-colibri-testkit/tests/unit/accounts.rs) after adding or removing a sponsored entry. |

[Fee bumps](plugins.md) use an outer envelope. Check the outer fee source separately from the inner transaction source and any reserve sponsor. The [queue tests](../../stellar-colibri-testkit/tests/unit/queue.rs) also exercise replacement and the distinction between inner and outer hashes.

Inflation is disabled and produces `OpNotSupported`. Legacy V0 envelopes are rejected. Use V1 envelopes for ordinary transactions. Classic operations do not use Soroban simulation. To inspect fees and failure codes, execute the signed transaction on an [isolated fork](environment-forks.md).

### Run the market cases locally

From the repository root, run the market tests with the testkit feature enabled. These exercise the in-memory ledger without Docker or a public account.

```sh
cargo test --locked -p stellar-colibri-testkit --features env --lib env::tests::markets::
```

To isolate a failure, replace `markets::` with `accounts::`, `assets::`, `claims::` or `queue::`. Check that the runner found matching tests before interpreting a successful exit.

## Reference and examples

[Credit source](../../examples/environment/asset.rs) · [Rollback source](../../examples/environment/rollback.rs) · [Asset examples](../../examples/stellar-asset/README.md)

[Create accounts and inspect ledger entries](environment-accounts.md) · [Admit, queue and confirm a transaction](environment-submission.md) · [Page through receipts, ledgers and events](environment-history.md)

[`stellar_colibri_testkit::env`](../reference/testkit/env.md) · [Runnable ledger examples](../../examples/environment/README.md) · [All guides](../SUMMARY.md) · [API reference](../reference/README.md)
