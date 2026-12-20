use super::*;

const FIELDS: [&str; 4] = ["instructions", "diskReadBytes", "writeBytes", "resourceFee"];

fn object<'a>(
    value: &'a Value,
    name: &str,
    keys: &[&str],
) -> Result<&'a serde_json::Map<String, Value>> {
    value
        .as_object()
        .filter(|o| o.keys().all(|k| keys.contains(&k.as_str())))
        .ok_or_else(|| invalid(name, value))
}
fn amount(name: &str, input: &Value) -> Result<u64> {
    let value = match name {
        "resourceFee" | "refundableFee" => input
            .as_str()
            .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse().ok()),
        _ => input.as_u64().filter(|n| *n < 1 << 53),
    };
    value.ok_or_else(|| invalid(name, input))
}
fn adjustment(name: &str, input: &Value) -> Result<Adjustment> {
    let o = object(input, name, &["amount", "percent"])?;
    match (o.get("amount"), o.get("percent")) {
        (Some(v), None) => amount(name, v).map(Adjustment::Amount),
        (None, Some(v)) => v
            .as_f64()
            .filter(|v| *v >= 0.0)
            .map(Adjustment::Percent)
            .ok_or_else(|| invalid(name, input)),
        _ => Err(invalid(name, input)),
    }
}
impl TransactionResources {
    /// Parse the TypeScript configuration shape at an external JSON boundary.
    pub fn from_json(input: &Value) -> Result<Self> {
        let root = object(input, "resources", &["override", "padding"])?;
        let overrides = root
            .get("override")
            .map(|v| object(v, "override", &FIELDS))
            .transpose()?;
        let pads = root
            .get("padding")
            .map(|v| object(v, "padding", &FIELDS))
            .transpose()?;
        let change = |key: &str| match (
            overrides.and_then(|o| o.get(key)),
            pads.and_then(|p| p.get(key)),
        ) {
            (Some(v), None) => amount(key, v).map(ResourceChange::Override),
            (None, Some(v)) => adjustment(key, v).map(ResourceChange::Pad),
            (None, None) => Ok(ResourceChange::Keep),
            _ => Err(invalid(key, input)),
        };
        Ok(Self {
            instructions: change("instructions")?,
            disk_read_bytes: change("diskReadBytes")?,
            write_bytes: change("writeBytes")?,
            resource_fee: change("resourceFee")?,
        })
    }
}
impl ResourcePaddingRequest {
    /// Decode untyped resource settings and reject conflicting or malformed adjustments.
    pub fn from_json(input: &Value) -> Result<Self> {
        let fields = object(
            input,
            "calculator.padding",
            &[
                "instructions",
                "diskReadBytes",
                "writeBytes",
                "refundableFee",
            ],
        )?;
        let pad = |key: &str| {
            fields
                .get(key)
                .map_or(Ok(Adjustment::default()), |v| adjustment(key, v))
        };
        Ok(Self {
            instructions: pad("instructions")?,
            disk_read_bytes: pad("diskReadBytes")?,
            write_bytes: pad("writeBytes")?,
            refundable_fee: pad("refundableFee")?,
        })
    }
}
