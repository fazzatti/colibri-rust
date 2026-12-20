# stellar_colibri::identicon

[API reference](../README.md) · [Create and style an identicon](../../guides/identicons.md)

Deterministic 7 by 7 Stellar identicons. Account and contract addresses with the same payload have the same icon. An icon is not an identity check.

## On this page

**Type alias** [`Matrix`](#type-alias-matrix)

**Struct** [`Color`](#struct-color) · [`Identicon`](#struct-identicon) · [`IdenticonOptions`](#struct-identiconoptions)

**Enum** [`Format`](#enum-format)

**Function** [`encode_png`](#function-encode_png) · [`generate_identicon`](#function-generate_identicon) · [`identicon_svg`](#function-identicon_svg)

## Struct Color

Opaque eight-bit RGB color.

`pub struct Color` · [Source](../../../stellar-colibri/src/identicon/mod.rs#L13)

| Public field | Behavior |
| --- | --- |
| [`r: u8`](../../../stellar-colibri/src/identicon/mod.rs#L15) | Red channel. |
| [`g: u8`](../../../stellar-colibri/src/identicon/mod.rs#L17) | Green channel. |
| [`b: u8`](../../../stellar-colibri/src/identicon/mod.rs#L19) | Blue channel. |

| Method | Behavior |
| --- | --- |
| [`pub const fn rgb(self) -> [u8; 3]`](../../../stellar-colibri/src/identicon/mod.rs#L40) | Return channels as a red, green, blue byte triplet. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/identicon/mod.rs#L12) | Write the value through a Serde serializer. |

## Function encode_png

Encode a square RGBA8 image. The supplied data must be exactly `4 * size * size` bytes, in row-major order.

`pub fn encode_png(size: u32, pixels: &[u8]) -> Result<Vec<u8>>` · [Source](../../../stellar-colibri/src/identicon/mod.rs#L146)

## Enum Format

Image encoding used to construct a data URL.

`pub enum Format` · [Source](../../../stellar-colibri/src/identicon/options.rs#L30)

| Variant and payload | Behavior |
| --- | --- |
| [`Png`](../../../stellar-colibri/src/identicon/options.rs#L32) | Raster RGBA image. |
| [`Svg`](../../../stellar-colibri/src/identicon/options.rs#L34) | Scalable vector image. |

## Function generate_identicon

Derive the address’s deterministic icon without rendering it.

`pub fn generate_identicon(address: &str) -> Result<Identicon>` · [Source](../../../stellar-colibri/src/identicon/mod.rs#L137)

## Struct Identicon

An immutable projection of the address. Byte one encodes the hue. The next 28 bits encode the four leftmost cells per row.

`pub struct Identicon` · [Source](../../../stellar-colibri/src/identicon/mod.rs#L51)

| Method | Behavior |
| --- | --- |
| [`pub fn new(address: &str) -> Result<Self>`](../../../stellar-colibri/src/identicon/mod.rs#L59) | Validate a G or C address and derive its hue and mirrored cell pattern. |
| [`pub fn public_key(&self) -> &str`](../../../stellar-colibri/src/identicon/mod.rs#L85) | Original checksummed account or contract address. |
| [`pub fn hue(&self) -> f64`](../../../stellar-colibri/src/identicon/mod.rs#L89) | Normalized hue derived from the second raw address byte. |
| [`pub fn matrix(&self) -> &Matrix`](../../../stellar-colibri/src/identicon/mod.rs#L93) | Borrow the symmetric seven-by-seven pattern. |
| [`pub fn color(&self) -> Color`](../../../stellar-colibri/src/identicon/mod.rs#L97) | Foreground color using the default saturation and value. |
| [`pub fn to_svg(&self, options: &IdenticonOptions) -> Result<String>`](../../../stellar-colibri/src/identicon/mod.rs#L101) | Render a scalable image with the requested padding and background. |
| [`pub fn to_png(&self, options: &IdenticonOptions) -> Result<Vec<u8>>`](../../../stellar-colibri/src/identicon/mod.rs#L107) | Encode a square RGBA PNG in memory. |
| [`pub fn to_data_url(&self, format: Format, options: &IdenticonOptions) -> Result<String>`](../../../stellar-colibri/src/identicon/mod.rs#L113) | Render and wrap the output in a base64 image data URL. |
| [`pub fn data_url_from_json(&self, options: &Value) -> Result<String>`](../../../stellar-colibri/src/identicon/mod.rs#L124) | Accept external options with a required lowercase `format` field. |

| Trait implementation | Behavior |
| --- | --- |
| `Serialize` · [`fn serialize<__S>(&self, __serializer: __S) -> Result<__S::Ok, __S::Error> where __S: Serializer`](../../../stellar-colibri/src/identicon/mod.rs#L49) | Write the value through a Serde serializer. |

## Function identicon_svg

Validate the address before interpreting the render options.

`pub fn identicon_svg(address: &str, options: &IdenticonOptions) -> Result<String>` · [Source](../../../stellar-colibri/src/identicon/mod.rs#L141)

## Struct IdenticonOptions

Output geometry and color controls for both image encoders.

`pub struct IdenticonOptions` · [Source](../../../stellar-colibri/src/identicon/options.rs#L5)

[Default implementation](../../../stellar-colibri/src/identicon/options.rs#L17).

| Public field | Initial value | Behavior |
| --- | --- | --- |
| [`size: u32`](../../../stellar-colibri/src/identicon/options.rs#L7) | `210` | Square output dimension in pixels, from 7 to 4,096. The default is 210. |
| [`padding: u32`](../../../stellar-colibri/src/identicon/options.rs#L9) | `0` | Inset in pixels around the icon. |
| [`background: String`](../../../stellar-colibri/src/identicon/options.rs#L11) | `"transparent"` | Background color or `transparent` for alpha transparency. |
| [`saturation: f64`](../../../stellar-colibri/src/identicon/options.rs#L13) | `0.7` | HSV saturation, default 0.7. |
| [`value: f64`](../../../stellar-colibri/src/identicon/options.rs#L15) | `0.8` | HSV brightness, default 0.8. |

**Conversions and other implementations**

- [`impl TryFrom<&Value> for IdenticonOptions`](../../../stellar-colibri/src/identicon/options.rs#L97)

## Type alias Matrix

Seven rows of seven cells, true for foreground pixels.

`pub type Matrix = [[bool; 7]; 7];` · [Source](../../../stellar-colibri/src/identicon/mod.rs#L45)
