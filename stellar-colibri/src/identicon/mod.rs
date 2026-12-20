//! Deterministic 7 by 7 Stellar identicons. Account and contract addresses
//! with the same payload have the same icon. An icon is not an identity check.
use crate::{ColibriError, ErrorCode, Result, error::codes::*, strkey::public_key, xdr::ScAddress};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
mod options;
pub use options::*;
mod render;

/// Opaque eight-bit RGB color.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Color {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}
impl Color {
    fn hsv(hue: f64, s: f64, v: f64) -> Self {
        let sector = hue * 6.;
        let fraction = sector.fract();
        let low = v * (1. - s);
        let falling = v * (1. - fraction * s);
        let rising = v * (1. - (1. - fraction) * s);
        let [r, g, b] = [
            [v, rising, low],
            [falling, v, low],
            [low, v, rising],
            [low, falling, v],
            [rising, low, v],
            [v, low, falling],
        ][sector as usize % 6]
            .map(|c| (255. * c).round() as u8);
        Self { r, g, b }
    }
    /// Return channels as a red, green, blue byte triplet.
    pub const fn rgb(self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }
}
/// Seven rows of seven cells, true for foreground pixels.
pub type Matrix = [[bool; 7]; 7];

/// An immutable projection of the address. Byte one encodes the hue.
/// The next 28 bits encode the four leftmost cells per row.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Identicon {
    public_key: String,
    hue: f64,
    color: Color,
    matrix: Matrix,
}
impl Identicon {
    /// Validate a G or C address and derive its hue and mirrored cell pattern.
    pub fn new(address: &str) -> Result<Self> {
        let bytes = match address.parse::<ScAddress>() {
            Ok(ScAddress::Account(a)) => public_key(&a),
            Ok(ScAddress::Contract(c)) => c.0.0,
            _ => {
                return Err(failure(IDICON_001, json!({}))
                    .with_details("Expected a checksummed Stellar G or C address"));
            }
        };
        let hue = f64::from(bytes[1]) / 255.;
        let mut matrix = [[false; 7]; 7];
        for bit in 0..28 {
            let column = bit % 4;
            let row = &mut matrix[bit / 4];
            let filled = bytes[2 + bit / 8] & (0x80 >> (bit % 8)) != 0;
            row[column] = filled;
            row[6 - column] = filled;
        }
        Ok(Self {
            public_key: address.into(),
            hue,
            color: Color::hsv(hue, 0.7, 0.8),
            matrix,
        })
    }
    /// Original checksummed account or contract address.
    pub fn public_key(&self) -> &str {
        &self.public_key
    }
    /// Normalized hue derived from the second raw address byte.
    pub fn hue(&self) -> f64 {
        self.hue
    }
    /// Borrow the symmetric seven-by-seven pattern.
    pub fn matrix(&self) -> &Matrix {
        &self.matrix
    }
    /// Foreground color using the default saturation and value.
    pub fn color(&self) -> Color {
        self.color
    }
    /// Render a scalable image with the requested padding and background.
    pub fn to_svg(&self, options: &IdenticonOptions) -> Result<String> {
        options
            .resolve(self.hue)
            .map(|settings| render::svg(&self.matrix, settings))
    }
    /// Encode a square RGBA PNG in memory.
    pub fn to_png(&self, options: &IdenticonOptions) -> Result<Vec<u8>> {
        let settings = options.resolve(self.hue)?;
        let pixels = render::rgba(&self.matrix, settings);
        encode_png(settings.size, &pixels)
    }
    /// Render and wrap the output in a base64 image data URL.
    pub fn to_data_url(&self, format: Format, options: &IdenticonOptions) -> Result<String> {
        let (kind, bytes) = match format {
            Format::Png => ("png", self.to_png(options)?),
            Format::Svg => ("svg+xml", self.to_svg(options)?.into_bytes()),
        };
        Ok(format!(
            "data:image/{kind};base64,{}",
            STANDARD.encode(bytes)
        ))
    }
    /// Accept external options with a required lowercase `format` field.
    pub fn data_url_from_json(&self, options: &Value) -> Result<String> {
        let object = options
            .as_object()
            .ok_or_else(|| failure(IDICON_002, json!({})))?;
        let format = match object.get("format").and_then(Value::as_str) {
            Some("svg") => Format::Svg,
            Some("png") => Format::Png,
            _ => return Err(failure(IDICON_009, json!({"format":options["format"]}))),
        };
        self.to_data_url(format, &IdenticonOptions::try_from(options)?)
    }
}
/// Derive the address’s deterministic icon without rendering it.
pub fn generate_identicon(address: &str) -> Result<Identicon> {
    Identicon::new(address)
}
/// Validate the address before interpreting the render options.
pub fn identicon_svg(address: &str, options: &IdenticonOptions) -> Result<String> {
    Identicon::new(address)?.to_svg(options)
}
/// Encode a square RGBA8 image. The supplied data must be exactly
/// `4 * size * size` bytes, in row-major order.
pub fn encode_png(size: u32, pixels: &[u8]) -> Result<Vec<u8>> {
    if size > 4096 {
        return Err(failure(IDICON_010, json!({"size":size})));
    }
    let mut out = vec![];
    let mut encoder = png::Encoder::new(&mut out, size, size);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder
        .write_header()
        .and_then(|mut w| w.write_image_data(pixels).and_then(|()| w.finish()))
        .map_err(|e| failure(IDICON_010, json!({"size":size})).with_cause(e))?;
    Ok(out)
}
