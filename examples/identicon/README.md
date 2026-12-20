# Render an address identicon

An identicon is a repeatable visual pattern computed from an address. This example writes two representations of the same pattern. Another run generates a new address and therefore a different icon.

## Create SVG and PNG files

Run locally after dependencies are available. No network, image service or browser is required.

Open [render.rs](render.rs). From the `examples` directory, run

```sh
cargo run --locked --bin render
```

Find `identicon/.output/account.svg` and `identicon/.output/account.png`. The PNG is 224 pixels square. Running again replaces both example files.

Always compare the actual address before signing a transaction. Many addresses can share the same visual pattern.

See the [lesson setup](../README.md) and the [Rust SDK guide](../../stellar-colibri/README.md).
