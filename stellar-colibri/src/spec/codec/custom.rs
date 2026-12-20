use super::encode::{array, num};
use super::*;
use crate::values::SorobanValue;
use ScSpecEntry as Entry;
use ScSpecTypeDef as Type;

fn tuple_struct(structure: &ScSpecUdtStructV0) -> Result<bool> {
    let fields = &structure.fields;
    let positional = fields
        .iter()
        .any(|f| !f.name.is_empty() && f.name.iter().all(u8::is_ascii_digit));
    if positional
        && !fields
            .iter()
            .enumerate()
            .all(|(i, f)| f.name.as_slice() == i.to_string().as_bytes())
    {
        return Err(schema_error(
            "Tuple struct positions must be consecutive from zero",
        ));
    }
    Ok(positional)
}
fn fields(structure: &ScSpecUdtStructV0) -> Result<BTreeSet<String>> {
    let names: BTreeSet<String> = structure
        .fields
        .iter()
        .map(|f| f.name.to_utf8_string_lossy())
        .collect();
    if names.len() != structure.fields.len() {
        return Err(schema_error("Duplicate struct field"));
    }
    Ok(names)
}
fn check_enum(entry: &Entry, code: u32) -> Result<u32> {
    if super::super::enum_name(entry, code).is_some() {
        Ok(code)
    } else {
        Err(invalid(format!("Unknown enum code {code}")))
    }
}
fn variant<'a>(union: &'a ScSpecUdtUnionV0, tag: &str) -> Result<Option<&'a [Type]>> {
    union
        .cases
        .iter()
        .find_map(|case| match case {
            ScSpecUdtUnionCaseV0::VoidV0(v) if v.name.as_slice() == tag.as_bytes() => Some(None),
            ScSpecUdtUnionCaseV0::TupleV0(t) if t.name.as_slice() == tag.as_bytes() => {
                Some(Some(&t.type_[..]))
            }
            _ => None,
        })
        .ok_or_else(|| invalid(format!("Unknown union tag {tag}")))
}
impl Codec {
    pub(super) fn encode_custom(&self, name: &str, input: &Value, level: usize) -> Result<ScVal> {
        match &self.types[name] {
            Entry::UdtStructV0(s) => self.encode_struct(s, input, level),
            Entry::UdtUnionV0(u) => self.encode_union(u, input, level),
            e => num(input)
                .and_then(|code| check_enum(e, code))
                .map(ScVal::U32),
        }
    }
    pub(super) fn decode_custom(&self, name: &str, raw: &ScVal, level: usize) -> Result<Value> {
        match &self.types[name] {
            Entry::UdtStructV0(s) => self.decode_struct(s, raw, level),
            Entry::UdtUnionV0(u) => self.decode_union(u, raw, level),
            e => u32::from_scval(raw)
                .and_then(|code| check_enum(e, code))
                .map(Value::from),
        }
    }
    fn encode_union(&self, union: &ScSpecUdtUnionV0, input: &Value, level: usize) -> Result<ScVal> {
        let tag = input["tag"]
            .as_str()
            .ok_or_else(|| invalid("Expected a union tag"))?;
        let payload = match variant(union, tag)? {
            None if input.get("values").is_some() => {
                return Err(invalid("Void variant cannot have a payload"));
            }
            None => vec![],
            Some(types) => self.encode_fields(types, array(&input["values"])?, level)?,
        };
        val::union(tag, payload)
    }
    fn decode_union(&self, union: &ScSpecUdtUnionV0, raw: &ScVal, level: usize) -> Result<Value> {
        let (tag, values) = val::split_union(raw)?;
        let tag = tag.as_str();
        match variant(union, tag)? {
            None => arity(0, values.len()).map(|()| json!({"tag":tag})),
            Some(types) => self
                .decode_fields(types, values, level)
                .map(|v| json!({"tag":tag,"values":v})),
        }
    }
    fn encode_struct(&self, s: &ScSpecUdtStructV0, input: &Value, level: usize) -> Result<ScVal> {
        if tuple_struct(s)? {
            let items = array(input)?;
            arity(s.fields.len(), items.len())?;
            return s
                .fields
                .iter()
                .zip(items)
                .map(|(f, v)| self.encode_at(&f.type_, v, level))
                .collect::<Result<Vec<_>>>()
                .and_then(val::vector);
        }
        let names = fields(s)?;
        let obj = input
            .as_object()
            .ok_or_else(|| invalid("Expected struct fields"))?;
        if obj.keys().any(|k| !names.contains(k)) {
            return Err(invalid("Unknown struct field"));
        }
        let entries = s
            .fields
            .iter()
            .map(|f| {
                let name = f.name.to_utf8_string_lossy();
                let value = self.encode_at(&f.type_, &input[&name], level)?;
                Ok((name, value))
            })
            .collect::<Result<Vec<_>>>()?;
        val::record(entries)
    }
    fn decode_struct(&self, s: &ScSpecUdtStructV0, raw: &ScVal, level: usize) -> Result<Value> {
        if tuple_struct(s)? {
            let items = val::exact_vector(raw, s.fields.len())?;
            return s
                .fields
                .iter()
                .zip(items)
                .map(|(f, v)| self.decode_at(&f.type_, v, level))
                .collect();
        }
        let names = fields(s)?;
        let entries = val::map_ref(raw)?;
        let mut record = std::collections::BTreeMap::new();
        for entry in entries {
            let key = val::Symbol::from_scval(&entry.key)?;
            record.insert(key.to_string(), &entry.val);
        }
        if self.fields == StructFields::Strict && !record.keys().eq(names.iter()) {
            return Err(invalid("Struct fields differ from specification"));
        }
        let mut decoded = serde_json::Map::new();
        for f in s.fields.iter() {
            let name = f.name.to_utf8_string_lossy();
            let value = record.get(&name).copied().unwrap_or(&ScVal::Void);
            decoded.insert(name, self.decode_at(&f.type_, value, level)?);
        }
        Ok(Value::Object(decoded))
    }
}
