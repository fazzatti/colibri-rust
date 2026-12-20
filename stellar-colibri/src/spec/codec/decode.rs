use super::*;
use crate::values::{Parsed, SorobanValue};
use ScSpecTypeDef as Type;

fn exact_number(value: impl ToString) -> Value {
    Value::Number(
        value
            .to_string()
            .parse()
            .expect("an integer is a JSON number"),
    )
}
fn generic(value: Parsed) -> Value {
    match value {
        Parsed::Null => Value::Null,
        Parsed::Bool(v) => Value::Bool(v),
        Parsed::Integer(v) => exact_number(v),
        Parsed::Text(v) => Value::String(v),
        Parsed::Bytes(v) => json!(v),
        Parsed::List(v) => Value::Array(v.into_iter().map(generic).collect()),
        Parsed::Record(v) => Value::Object(v.into_iter().map(|(k, v)| (k, generic(v))).collect()),
        Parsed::Map(v) => Value::Array(
            v.into_iter()
                .map(|(k, v)| json!([generic(k), generic(v)]))
                .collect(),
        ),
    }
}
fn decode_scalar(ty: &Type, data: &ScVal) -> Result<Value> {
    match (ty, data) {
        (Type::Bool, ScVal::Bool(b)) => Ok(Value::Bool(*b)),
        (Type::Void, ScVal::Void) => Ok(Value::Null),
        (Type::String, _) => String::from_scval(data).map(Value::String),
        (Type::Symbol, _) => val::Symbol::from_scval(data).map(|s| json!(s.as_str())),
        (Type::Bytes, ScVal::Bytes(bytes)) => Ok(json!(bytes.0.as_slice())),
        (Type::BytesN(n), ScVal::Bytes(bytes)) => {
            arity(n.n as usize, bytes.len())?;
            Ok(json!(bytes.0.as_slice()))
        }
        (Type::Address | Type::MuxedAddress, _) => {
            val::address_value(data, matches!(ty, Type::MuxedAddress))
                .map(|a| Value::String(a.to_string()))
        }
        (Type::Error, ScVal::Error(error)) => {
            let (kind, code) = val::error_parts(error);
            Ok(json!({"type":kind,"code":code}))
        }
        _ => numeric(ty, data),
    }
}
fn numeric(ty: &Type, data: &ScVal) -> Result<Value> {
    if let Some(v) = val::integer(data)
        && ty.name() == data.name()
    {
        return Ok(exact_number(v));
    }
    Err(val::mismatch(ty.name(), data))
}
impl Codec {
    pub(super) fn decode_at(&self, ty: &Type, value: &ScVal, level: usize) -> Result<Value> {
        depth(level)?;
        let next = level + 1;
        match ty {
            Type::Val => {
                val::require_contract_value(value).map(|()| generic(val::parse_scval(value)))
            }
            Type::Option(o) => {
                if *value == ScVal::Void {
                    Ok(Value::Null)
                } else {
                    self.decode_at(&o.value_type, value, next)
                }
            }
            Type::Result(r) => self.decode_result(r, value, next),
            Type::Vec(v) => val::vector_ref(value)?
                .iter()
                .map(|raw| self.decode_at(&v.element_type, raw, next))
                .collect(),
            Type::Map(m) => val::map_ref(value)?
                .iter()
                .map(|item| self.decode_pair(m, item, next))
                .collect(),
            Type::Tuple(t) => self
                .decode_fields(&t.value_types, val::vector_ref(value)?, next)
                .map(Value::Array),
            Type::Udt(d) => self.decode_custom(&d.name.to_utf8_string_lossy(), value, next),
            _ => decode_scalar(ty, value),
        }
    }
    fn decode_pair(&self, ty: &ScSpecTypeMap, item: &ScMapEntry, level: usize) -> Result<Value> {
        let k = self.decode_at(&ty.key_type, &item.key, level)?;
        let v = self.decode_at(&ty.value_type, &item.val, level)?;
        Ok(json!([k, v]))
    }
    fn decode_result(&self, r: &ScSpecTypeResult, value: &ScVal, level: usize) -> Result<Value> {
        let ScVal::Error(e) = value else {
            return self
                .decode_at(&r.ok_type, value, level)
                .map(|v| json!({"ok":v}));
        };
        let error = match (&*r.error_type, e) {
            (Type::Error, _) => self.decode_at(&r.error_type, value, level),
            (_, ScError::Contract(n)) => self.decode_at(&r.error_type, &ScVal::U32(*n), level),
            _ => Err(invalid("Expected a contract error code")),
        }?;
        Ok(json!({"error":error}))
    }
    pub(super) fn decode_fields(
        &self,
        types: &[Type],
        fields: &[ScVal],
        level: usize,
    ) -> Result<Vec<Value>> {
        arity(types.len(), fields.len())?;
        types
            .iter()
            .zip(fields)
            .map(|(t, v)| self.decode_at(t, v, level))
            .collect()
    }
}
