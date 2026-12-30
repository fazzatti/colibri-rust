# Create and style an identicon

Render a stable visual cue beside an account address without a browser or RPC connection. Keep the address visible for confirmation. Different keys can have similar-looking icons.

```rust
use stellar_colibri::{Identicon, IdenticonOptions, LocalSigner, Result, identicon_svg};

fn main() -> Result<()> {
    let address = LocalSigner::generate_random().public_key().to_string();
    let style = IdenticonOptions { size: 112, padding: 7, ..Default::default() };
    let svg = identicon_svg(&address, &style)?;
    let png = Identicon::new(&address)?.to_png(&style)?;
    assert!(svg.contains("<svg"));
    assert!(png.starts_with(b"\x89PNG"));
    Ok(())
}
```

Use SVG text for scalable output. Use PNG bytes for raster consumers. Keep an `Identicon` to render the same account in several sizes, or use the lower-level matrix and color functions for a custom renderer.

| Option | Default | Meaning |
| --- | --- | --- |
| `size` | 210 | Square dimension in pixels, from 7 to 4,096 |
| `padding` | 0 | Inset in pixels. Leave room for the grid |
| `background` | `transparent` | Alpha transparency or a background color |
| `saturation` | 0.7 | HSV saturation |
| `value` | 0.8 | HSV brightness |

Cache rendered bytes by address, format and all style settings. Invalid input returns a typed failure before output.

## Render an avatar for two consumers

Use a fixed public address for repeatable rendering tests. A web view may accept an SVG data URL while an export needs raster bytes. Keep the same identity and explicitly set each size.

```rust
use stellar_colibri::{Identicon, IdenticonOptions, LocalSigner, Result, identicon::Format};

fn main() -> Result<()> {
    let account = LocalSigner::from_seed([1; 32]).public_key().to_string();
    let icon = Identicon::new(&account)?;
    let small = IdenticonOptions {
        size: 56, padding: 7, background: "#ffffff".into(), ..Default::default()
    };
    let large = IdenticonOptions { size: 224, ..small.clone() };
    let url = icon.to_data_url(Format::Svg, &small)?;
    assert!(url.starts_with("data:image/svg+xml;base64,"));
    assert_eq!(url, Identicon::new(&account)?.to_data_url(Format::Svg, &small)?);
    let png = icon.to_png(&large)?;
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let invalid = IdenticonOptions { size: 6, ..small };
    assert!(icon.to_svg(&invalid).is_err());
    Ok(())
}
```

A size that leaves no drawable grid after padding should be rejected during configuration. If a renderer fails, keep the verified address visible and use a neutral placeholder. Never choose a different address just to produce an image.

## Display identity with the right context

Use the same [address representation](accounts.md) for rendering and cache lookup. A product that groups deposits by base account may deliberately share an icon between routing IDs. Still display the routing ID separately. An icon helps people recognize an account, but a visual match cannot authenticate a destination. Show the network and exact address in the final confirmation.

## Reference and examples

[`stellar_colibri::identicon`](../reference/runtime/identicon.md)

[Render an address identicon](../../examples/identicon/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
