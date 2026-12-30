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

## Parse a known document without a network call

A service can advertise several currencies. Resolve by code and issuer whenever you know both. In this local fixture the issuer is an explicitly generated test account. The custom field is intentionally outside the standard model.

```rust
use stellar_colibri::{LocalSigner, Result, StellarToml};

fn main() -> Result<()> {
    let issuer = LocalSigner::from_seed([4; 32]).public_key().to_string();
    let other = LocalSigner::from_seed([5; 32]).public_key().to_string();
    let text = format!(r#"
        VERSION = "2.0.0"
        DEMO_REGION = "test"
        [[CURRENCIES]]
        code = "USD"
        issuer = "{issuer}"
    "#);
    let doc = StellarToml::parse_with(&text, Some("example.org"), Default::default())?;
    assert_eq!(doc.domain(), Some("example.org"));
    assert!(doc.find_currency("USD", Some(&issuer)).is_some());
    assert!(doc.find_currency("USD", Some(&other)).is_none());
    assert_eq!(doc.raw()["DEMO_REGION"].as_str(), Some("test"));
    assert!(!doc.has_web_auth());
    Ok(())
}
```

A parsed domain supplies origin context to the SDK. A domain string supplied by the caller cannot establish that the document came from that site. In a live application fetch the document over the authenticated connection to the intended home domain. In tests make the provenance of the fixture explicit.

## Distinguish an absent service from a bad document

```rust
use stellar_colibri::{Result, StellarToml};

fn main() -> Result<()> {
    let partial = StellarToml::from_string("WEB_AUTH_ENDPOINT='https://example.org/auth'")?;
    assert!(!partial.has_web_auth());
    assert!(partial.web_auth_config().is_none());
    assert!(StellarToml::from_string("WEB_AUTH_ENDPOINT='http://example.org/auth'").is_err());
    Ok(())
}
```

An authentication URL by itself is insufficient. Check the advertised signing identity and service fields for the [protocol the account needs](webauth.md). Report an unsupported service separately from an invalid document or a transient download error. Refresh endpoint information when the operator changes it and keep the selected network explicit.

## Reference and examples

[`stellar_colibri::sep1`](../reference/runtime/sep1.md)

[Authenticate a Stellar account](../../examples/webauth/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
