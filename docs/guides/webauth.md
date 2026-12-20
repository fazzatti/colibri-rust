# Authenticate with SEP-10 or SEP-45

A G or M address uses SEP-10. A C address uses SEP-45. `protocol_for_account` parses an address. `WebAuthClient::protocol_for` also considers the configured service. Inspect support before asking the user to sign.

```rust
use stellar_colibri::{LocalSigner, Result, webauth::{protocol_for_account, Protocol}};

fn main() -> Result<()> {
    let address = LocalSigner::generate_random().public_key().to_string();
    assert_eq!(protocol_for_account(&address)?, Protocol::Sep10);
    assert!(protocol_for_account("invalid").is_err());
    Ok(())
}
```

## Authenticate a classic account

```no_run
use stellar_colibri::{Client, LocalSigner, Result, WebAuthClient, WebAuthToken,
                      webauth::{Sep10Credentials, Sep10Request}};

async fn login(home: &str, client: &Client, wallet: &LocalSigner) -> Result<WebAuthToken> {
    let service = WebAuthClient::from_domain(home, client).await?;
    let request = Sep10Request::new(wallet.public_key());
    service.sep10()?.authenticate(&request, &Sep10Credentials::new(wallet)).await
}
```

`from_domain` uses discovery. Choose `from_toml` for a parsed document or `new` for explicit configuration. `WebAuthOptions` defaults to JSON submission, a 30-second request timeout and the network’s HTTP policy. Supply a controlled clock when replaying fixtures.

| Phase | SEP-10 | SEP-45 |
| --- | --- | --- |
| Challenge | Server-signed Stellar transaction | Soroban authorization entries |
| Verify | `verify_sep10_challenge` checks challenge context | Verify the server signature, challenge arguments and expected footprint |
| Authorize | Sign the verified transaction with the required account signers | Use `ContractAuth` and `Sep45Credentials` for the account contract |
| Submit | Exchange the signed challenge with the server | Check the prepared entries and submit to the authentication endpoint |

Use the high-level flow unless your wallet needs a separate interaction. Check the domain, network, client domain and time window before authorization. A challenge belongs to the authentication service. Never submit it as an ordinary payment. Keep bearer credentials private. Reading claims does not establish a JWT signature’s validity.

## Authenticate a contract account

A contract wallet provides its own authorization handler. Pass that handler as a capability so the SDK can verify the server’s request before requesting the account’s proof.

```no_run
use stellar_colibri::{ContractId, Result, WebAuthClient, WebAuthToken,
                      webauth::{ContractAuth, Sep45Credentials, Sep45Request}};

async fn contract_login(service: &WebAuthClient, account: ContractId,
                        authorize: ContractAuth<'_>) -> Result<WebAuthToken> {
    let request = Sep45Request::new(account);
    let credentials = Sep45Credentials::new(authorize);
    service.sep45()?.authenticate(&request, &credentials).await
}
```

Use `ContractAuth::custom` to integrate an account-specific proof. Review the authorization entry and use the supplied network passphrase and validity ledger. The resulting signature value must match the account contract’s expected ABI. The [SEP-45 example](../../examples/webauth/sep45.rs) includes a disposable test authenticator.

## Reference and examples

[`stellar_colibri::webauth`](../reference/runtime/webauth.md) · [`stellar_colibri::webauth::sep10`](../reference/runtime/webauth-sep10.md) · [`stellar_colibri::webauth::sep45`](../reference/runtime/webauth-sep45.md)

[Authenticate a Stellar account](../../examples/webauth/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
