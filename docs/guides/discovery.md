# Discover an anchor and its endpoints

Start with the anchor’s home domain, such as `example.org`. The discovery helper constructs the well-known path. Supplying a full URL, user information or an arbitrary path is an input error.

```rust
use stellar_colibri::{Result, sep1::stellar_toml_url};

fn main() -> Result<()> {
    let (_, url) = stellar_toml_url("example.org", false)?;
    assert_eq!(url.as_str(), "https://example.org/.well-known/stellar.toml");
    assert!(stellar_toml_url("https://example.org", false).is_err());
    Ok(())
}
```

## Check which authentication services are advertised

```no_run
use stellar_colibri::{Client, Result, StellarToml, sep1::StellarTomlOptions};

async fn supported(client: &Client, home: &str) -> Result<(bool, bool)> {
    let doc = StellarToml::fetch(home, client.http(), StellarTomlOptions::default()).await?;
    Ok((doc.has_web_auth(), doc.has_web_auth_for_contracts()))
}
```

By default discovery validates the document, disallows plain HTTP and uses a ten-second timeout. `from_domain` is the convenience path. `from_string` parses saved TOML. Use `parse_with` to include the source domain and control validation.

Inspect typed currencies, principals and validators for known fields, and `raw()` for extensions. A missing service may be entirely valid. Check `web_auth_config` for usable configuration before initiating [WebAuth](webauth.md). Keep the expected domain and network with any cached discovery record.

## Reference and examples

[`stellar_colibri::sep1`](../reference/runtime/sep1.md)

[Authenticate a Stellar account](../../examples/webauth/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
