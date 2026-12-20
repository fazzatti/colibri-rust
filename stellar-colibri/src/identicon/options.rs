use super::*;

/// Output geometry and color controls for both image encoders.
#[derive(Clone, Debug, PartialEq)]
pub struct IdenticonOptions {
    /// Square output dimension in pixels, from 7 to 4,096. The default is 210.
    pub size: u32,
    /// Inset in pixels around the icon.
    pub padding: u32,
    /// Background color or `transparent` for alpha transparency.
    pub background: String,
    /// HSV saturation, default 0.7.
    pub saturation: f64,
    /// HSV brightness, default 0.8.
    pub value: f64,
}
impl Default for IdenticonOptions {
    fn default() -> Self {
        Self {
            size: 210,
            padding: 0,
            background: "transparent".into(),
            saturation: 0.7,
            value: 0.8,
        }
    }
}
/// Image encoding used to construct a data URL.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Format {
    /// Raster RGBA image.
    Png,
    /// Scalable vector image.
    Svg,
}
#[derive(Debug, Copy, Clone)]
pub(super) struct Settings {
    pub size: u32,
    pub padding: u32,
    pub background: Option<Color>,
    pub foreground: Color,
}

pub(super) fn failure(code: ErrorCode, data: Value) -> ColibriError {
    code.data(data)
        .with_name(format!("IdenticonError {}", code.code))
}
fn background(s: &str) -> Result<Option<Color>> {
    if s == "transparent" {
        return Ok(None);
    }
    let invalid = || failure(IDICON_008, json!({"background":s}));
    let mut rgb = [0; 3];
    s.strip_prefix('#')
        .and_then(|s| hex::decode_to_slice(s, &mut rgb).ok())
        .ok_or_else(invalid)?;
    let [r, g, b] = rgb;
    Ok(Some(Color { r, g, b }))
}
impl IdenticonOptions {
    pub(super) fn resolve(&self, hue: f64) -> Result<Settings> {
        if !(7..=4096).contains(&self.size) {
            return Err(failure(IDICON_003, json!({"size":self.size})));
        }
        if self.padding > (self.size - 7) / 2 {
            return Err(failure(
                IDICON_005,
                json!({"size":self.size,"padding":self.padding}),
            ));
        }
        if !(0.0..=1.0).contains(&self.saturation) {
            return Err(failure(IDICON_006, json!({"saturation":self.saturation})));
        }
        if !(0.0..=1.0).contains(&self.value) {
            return Err(failure(IDICON_007, json!({"value":self.value})));
        }
        Ok(Settings {
            size: self.size,
            padding: self.padding,
            background: background(&self.background)?,
            foreground: Color::hsv(hue, self.saturation, self.value),
        })
    }
}
fn field<T: serde::de::DeserializeOwned>(
    obj: &serde_json::Map<String, Value>,
    name: &str,
    code: ErrorCode,
    fallback: T,
) -> Result<T> {
    match obj.get(name) {
        None => Ok(fallback),
        Some(val) => serde_json::from_value(val.clone())
            .map_err(|e| failure(code, json!({(name):val})).with_cause(e)),
    }
}
impl TryFrom<&Value> for IdenticonOptions {
    type Error = ColibriError;
    fn try_from(value: &Value) -> Result<Self> {
        let obj = value
            .as_object()
            .ok_or_else(|| failure(IDICON_002, json!({})))?;
        let defaults = Self::default();
        let options = Self {
            size: field(obj, "size", IDICON_003, defaults.size)?,
            padding: field(obj, "padding", IDICON_004, defaults.padding)?,
            saturation: field(obj, "saturation", IDICON_006, defaults.saturation)?,
            value: field(obj, "value", IDICON_007, defaults.value)?,
            background: field(obj, "background", IDICON_008, defaults.background)?,
        };
        options.resolve(0.).map(|_| options)
    }
}
