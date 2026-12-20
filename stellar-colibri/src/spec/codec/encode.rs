use super::*;
use crate::values::{I256, SorobanValue, U256};
use ScSpecTypeDef as Type;
use std::str::FromStr;

pub(super) fn array(input: &Value) -> Result<&[Value]> {
    input
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| invalid("Expected an array"))
}
fn text(input: &Value) -> Result<&str> {
    input.as_str().ok_or_else(|| invalid("Expected text"))
}
pub(super) fn num<T: FromStr>(v: &Value) -> Result<T> {
    let n = match v {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        _ => return Err(invalid("Expected an integer")),
    };
    n.parse().map_err(|_| {
        invalid(format!(
            "Integer outside {} range",
            std::any::type_name::<T>()
        ))
    })
}
fn binary(input: &Value) -> Result<Vec<u8>> {
    array(input)?.iter().map(num::<u8>).collect()
}
fn number(ty: &Type, v: &Value) -> Result<ScVal> {
    match ty {
        Type::I32 => num(v).map(ScVal::I32),
        Type::U32 => num(v).map(ScVal::U32),
        Type::U64 => num(v).map(ScVal::U64),
        Type::I64 => num(v).map(ScVal::I64),
        Type::I128 => num::<i128>(v).map(ScVal::from),
        Type::U128 => num::<u128>(v).map(ScVal::from),
        Type::U256 => num::<U256>(v).and_then(|n| n.to_scval()),
        Type::I256 => num::<I256>(v).and_then(|n| n.to_scval()),
        Type::Duration => num(v).map(|n| ScVal::Duration(Duration(n))),
        Type::Timepoint => num(v).map(|n| ScVal::Timepoint(TimePoint(n))),
        _ => Err(invalid("Expected a numeric spec type")),
    }
}
fn error_value(raw: &Value) -> Result<ScVal> {
    let kind = text(&raw["type"])?;
    let code = num::<u32>(&raw["code"])?;
    if kind == "sceContract" {
        return Ok(ScVal::Error(ScError::Contract(code)));
    }
    let host =
        ScErrorCode::try_from(code as i32).map_err(|_| invalid("Unknown host error code"))?;
    host_error(kind, host).map(ScVal::Error)
}
fn host_error(name: &str, code: ScErrorCode) -> Result<ScError> {
    let ctor = match name {
        "sceWasmVm" => ScError::WasmVm,
        "sceContext" => ScError::Context,
        "sceStorage" => ScError::Storage,
        "sceObject" => ScError::Object,
        "sceCrypto" => ScError::Crypto,
        "sceEvents" => ScError::Events,
        "sceBudget" => ScError::Budget,
        "sceValue" => ScError::Value,
        "sceAuth" => ScError::Auth,
        _ => return Err(invalid("Unknown host error domain")),
    };
    Ok(ctor(code))
}

// ScString can contain arbitrary bytes. Preserve undecodable UTF-8.
fn string_value(v: &Value) -> Result<ScVal> {
    match v {
        Value::String(s) => val::string(s),
        _ => binary(v)?
            .try_into()
            .map(|s| ScVal::String(ScString(s)))
            .map_err(val::invalid_xdr),
    }
}
fn fixed_bytes(v: &Value, expected: usize) -> Result<ScVal> {
    let data = binary(v)?;
    arity(expected, data.len())?;
    val::bytes(data)
}

fn scalar(ty: &Type, v: &Value) -> Result<ScVal> {
    match ty {
        Type::Bool => v
            .as_bool()
            .map(ScVal::Bool)
            .ok_or_else(|| invalid("Expected bool")),
        Type::Void if v.is_null() => Ok(ScVal::Void),
        Type::Symbol => val::symbol(text(v)?),
        Type::String => string_value(v),
        Type::Error => error_value(v),
        Type::Address | Type::MuxedAddress => {
            let a = val::address(text(v)?)?;
            val::address_value(&a, matches!(ty, Type::MuxedAddress)).map(ScVal::Address)
        }
        Type::Bytes => binary(v).and_then(val::bytes),
        Type::BytesN(n) => fixed_bytes(v, n.n as usize),
        _ => number(ty, v),
    }
}
fn generic(input: &Value, level: usize) -> Result<ScVal> {
    depth(level)?;
    match input {
        Value::Bool(b) => Ok(ScVal::Bool(*b)),
        Value::Null => Ok(ScVal::Void),
        Value::Number(n) => generic_number(n),
        Value::String(text) => val::string(text),
        Value::Array(list) => list
            .iter()
            .map(|v| generic(v, level + 1))
            .collect::<Result<Vec<_>>>()
            .and_then(val::vector),
        Value::Object(obj) => obj
            .iter()
            .map(|(k, v)| {
                val::string(k).and_then(|key| generic(v, level + 1).map(|item| (key, item)))
            })
            .collect::<Result<Vec<_>>>()
            .and_then(val::map),
    }
}
fn generic_number(n: &serde_json::Number) -> Result<ScVal> {
    if let Some(n) = n.as_u64() {
        return Ok(ScVal::U64(n));
    }
    if let Some(n) = n.as_i64() {
        return Ok(ScVal::I64(n));
    }
    if let Some(n) = n.as_u128() {
        return Ok(ScVal::from(n));
    }
    if let Some(n) = n.as_i128() {
        return Ok(ScVal::from(n));
    }
    let digits = n.to_string();
    let ty = if digits.starts_with('-') {
        Type::I256
    } else {
        Type::U256
    };
    number(&ty, &Value::String(digits))
}

impl Codec {
    pub(super) fn encode_at(&self, ty: &Type, input: &Value, level: usize) -> Result<ScVal> {
        depth(level)?;
        let next = level + 1;
        match ty {
            Type::Val => generic(input, level),
            Type::Option(opt) => {
                if input.is_null() {
                    Ok(ScVal::Void)
                } else {
                    self.encode_at(&opt.value_type, input, next)
                }
            }
            Type::Result(res) => self.encode_result(res, input, next),
            Type::Vec(vec) => array(input)?
                .iter()
                .map(|v| self.encode_at(&vec.element_type, v, next))
                .collect::<Result<Vec<_>>>()
                .and_then(val::vector),
            Type::Map(map) => array(input)?
                .iter()
                .map(|p| self.encode_pair(map, p, next))
                .collect::<Result<Vec<_>>>()
                .and_then(val::map),
            Type::Tuple(t) => self
                .encode_fields(&t.value_types, array(input)?, next)
                .and_then(val::vector),
            Type::Udt(d) => self.encode_custom(&d.name.to_utf8_string_lossy(), input, next),
            _ => scalar(ty, input),
        }
    }
    fn encode_pair(
        &self,
        ty: &ScSpecTypeMap,
        pair: &Value,
        level: usize,
    ) -> Result<(ScVal, ScVal)> {
        let pair = array(pair)?;
        arity(2, pair.len())?;
        let k = self.encode_at(&ty.key_type, &pair[0], level)?;
        let v = self.encode_at(&ty.value_type, &pair[1], level)?;
        Ok((k, v))
    }
    fn encode_result(&self, ty: &ScSpecTypeResult, input: &Value, level: usize) -> Result<ScVal> {
        match (input.get("ok"), input.get("error")) {
            (Some(data), None) => self
                .encode_at(&ty.ok_type, data, level)
                .and_then(|raw| val::wrap_result(false, raw)),
            (None, Some(err)) => self
                .encode_at(&ty.error_type, err, level)
                .and_then(|raw| val::wrap_result(true, raw)),
            _ => Err(invalid("Expected exactly one of ok or error")),
        }
    }
    pub(super) fn encode_fields(
        &self,
        types: &[Type],
        fields: &[Value],
        level: usize,
    ) -> Result<Vec<ScVal>> {
        arity(types.len(), fields.len())?;
        types
            .iter()
            .zip(fields)
            .map(|(t, v)| self.encode_at(t, v, level))
            .collect()
    }
}
