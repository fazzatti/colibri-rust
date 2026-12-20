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

## Reference and examples

[`stellar_colibri::identicon`](../reference/runtime/identicon.md)

[Render an address identicon](../../examples/identicon/README.md)

[All guides](../SUMMARY.md) · [API reference](../reference/README.md)
