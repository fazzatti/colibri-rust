//! Contract specifications from Wasm or XDR, checked dynamically or through
//! generated Rust types. Reading a spec never instantiates or executes a guest.
mod metadata;
pub use metadata::*;
mod codec;
pub use codec::{BoundValue, Codec, StructFields, normalized_entry};

use crate::{
    ErrorCode, Result,
    error::codes::*,
    values::{SorobanValue, invalid, schema_error},
    wire,
    xdr::*,
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};
use wasmparser::{Parser, Payload, Validator};

/// Return validated custom sections in module order. Use the supplied diagnostic
/// for malformed modules so callers can distinguish metadata and ABI failures.
pub fn custom_sections<'a>(bytes: &'a [u8], name: &str, code: ErrorCode) -> Result<Vec<&'a [u8]>> {
    Validator::new()
        .validate_all(bytes)
        .map_err(|err| code.caused_by(err))?;
    let sections = Parser::new(0)
        .parse_all(bytes)
        .filter_map(|item| match item {
            Ok(Payload::CustomSection(section)) if section.name() == name => Some(section.data()),
            _ => None,
        });
    Ok(sections.collect())
}
/// Decode a concatenated stream of XDR entries in a contract custom section.
pub fn decode_section<T: ReadXdr>(bytes: &[u8], index: usize, code: ErrorCode) -> Result<Vec<T>> {
    let mut reader = Limited::new(bytes, wire::limits());
    T::read_xdr_iter(&mut reader)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| code.data(json!({"sectionIndex":index})).with_cause(e))
}

/// Immutable snapshot. Instances can be shared between independent clients.
///
/// Read the interface once with [Self::from_wasm] and keep it with the matching
/// executable version. Names, parameter order and integer widths are part of the ABI.
/// Here a minimal declaration lets a test check argument conversion without a ledger.
///
/// ```rust
/// use serde_json::json;
/// use stellar_colibri::{ScVal, Spec, xdr::*};
///
/// fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let by = ScSpecFunctionInputV0 {
///         name: "by".try_into()?,
///         type_: ScSpecTypeDef::U32,
///         ..Default::default()
///     };
///     let spec = Spec::new([ScSpecEntry::FunctionV0(ScSpecFunctionV0 {
///         name: "increment".try_into().map_err(|_| "Invalid function name")?,
///         inputs: vec![by].try_into()?,
///         ..Default::default()
///     })]);
///     let args = spec.encode_arguments("increment", &json!({"by": 4}))?;
///     assert_eq!(args, [ScVal::U32(4)]);
///     assert!(spec.validate_arguments("increment", &[ScVal::I32(4)]).is_err());
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub struct Spec(Arc<[ScSpecEntry]>);
impl Spec {
    /// Create a cheaply shared specification from already decoded entries.
    pub fn new(entries: impl Into<Arc<[ScSpecEntry]>>) -> Self {
        Self(entries.into())
    }
    /// Borrow all ABI entries in original order.
    pub fn entries(&self) -> &[ScSpecEntry] {
        &self.0
    }
    /// Extract and concatenate all `contractspecv0` sections, rejecting a missing spec.
    pub fn from_wasm(wasm: &[u8]) -> Result<Self> {
        let sections = custom_sections(wasm, "contractspecv0", CONTR_019)?;
        if sections.is_empty() {
            return Err(CONTR_007.failure());
        }
        let mut entries = Vec::new();
        for (index, data) in sections.into_iter().enumerate() {
            entries.extend(decode_section::<ScSpecEntry>(data, index, CONTR_020)?);
        }
        Ok(Self::new(entries))
    }
    /// Decode the concatenated XDR entry stream of a contract specification.
    pub fn from_xdr(bytes: &[u8]) -> Result<Self> {
        decode_section::<ScSpecEntry>(bytes, 0, CONTR_020).map(Self::new)
    }
    /// Assemble a spec from one base64 XDR string per entry.
    pub fn from_base64(entries: &[impl AsRef<str>]) -> Result<Self> {
        entries
            .iter()
            .map(wire::from_base64::<ScSpecEntry>)
            .collect::<Result<Vec<_>>>()
            .map(Self::new)
    }
    /// Return one base64 XDR value per declaration.
    pub fn to_base64(&self) -> Result<Vec<String>> {
        self.0.iter().map(wire::base64).collect()
    }
    /// Encode an ordered stream of specification entries for embedding in Wasm.
    pub fn to_xdr(&self) -> Result<Vec<u8>> {
        let mut output = Vec::new();
        let mut writer = Limited::new(&mut output, wire::limits());
        self.0
            .iter()
            .try_for_each(|e| e.write_xdr(&mut writer))
            .map(|()| output)
            .map_err(Into::into)
    }
    /// Iterate function and constructor declarations.
    pub fn functions(&self) -> impl Iterator<Item = &ScSpecFunctionV0> {
        self.0.iter().filter_map(|e| match e {
            ScSpecEntry::FunctionV0(f) => Some(f),
            _ => None,
        })
    }
    /// Iterate event declarations, preserving duplicate names.
    pub fn events(&self) -> impl Iterator<Item = &ScSpecEventV0> {
        self.0.iter().filter_map(|e| match e {
            ScSpecEntry::EventV0(f) => Some(f),
            _ => None,
        })
    }
    /// Require exactly one function with the given ABI name.
    pub fn function(&self, name: &str) -> Result<&ScSpecFunctionV0> {
        let mut matches = self
            .functions()
            .filter(|f| f.name.0.as_slice() == name.as_bytes());
        let f = matches
            .next()
            .ok_or_else(|| schema_error(format!("Unknown method {name}")))?;
        if matches.next().is_some() {
            return Err(schema_error(format!("Ambiguous method {name}")));
        }
        Ok(f)
    }
    /// Resolve an unambiguous user-defined type by its original name.
    pub fn find_type(&self, name: &str) -> Result<&ScSpecEntry> {
        let mut matches = self.entries().iter().filter(|e| type_name(e) == Some(name));
        let first = matches
            .next()
            .ok_or_else(|| schema_error(format!("Unknown custom type {name}")))?;
        if matches.next().is_some() {
            return Err(schema_error(format!("Ambiguous custom type {name}")));
        }
        Ok(first)
    }
    /// Retain all matching error definitions. A number alone can be ambiguous.
    pub fn errors(&self) -> BTreeMap<u32, Vec<ContractError>> {
        let mut errors = BTreeMap::<u32, Vec<ContractError>>::new();
        for e in self.entries() {
            if let ScSpecEntry::UdtErrorEnumV0(error) = e {
                for case in error.cases.iter() {
                    errors.entry(case.value).or_default().push(ContractError {
                        enum_name: error.name.to_utf8_string_lossy(),
                        name: case.name.to_utf8_string_lossy(),
                        code: case.value,
                        doc: case.doc.to_utf8_string_lossy(),
                    });
                }
            }
        }
        errors
    }
    /// Compile the requested ABI type and its transitive dependencies.
    pub fn codec(&self, ty: &ScSpecTypeDef) -> Result<Codec> {
        Codec::new(self.clone(), ty.clone())
    }
    /// Compile a codec for a named user-defined contract type.
    pub fn custom(&self, name: &str) -> Result<Codec> {
        Codec::new(self.clone(), user_type(name)?)
    }
    /// Encode a JSON object by ABI field order. Integers preserve their full
    /// precision. Byte strings are arrays and maps use ordered entry pairs.
    pub fn encode_arguments(&self, method: &str, arguments: &Value) -> Result<Vec<ScVal>> {
        let method = self.function(method)?;
        let fields = arguments
            .as_object()
            .ok_or_else(|| invalid("Expected named method arguments"))?;
        method
            .inputs
            .iter()
            .map(|arg| {
                let name = arg.name.to_utf8_string_lossy();
                let field = fields
                    .get(&name)
                    .ok_or_else(|| invalid(format!("Missing argument {name}")))?;
                self.codec(&arg.type_)?.encode(field)
            })
            .collect()
    }
    /// Check positional arguments supplied by a native Rust client.
    pub fn validate_arguments(&self, method: &str, arguments: &[ScVal]) -> Result<()> {
        let f = self.function(method)?;
        if f.inputs.len() != arguments.len() {
            return Err(invalid(format!("Expected {} arguments", f.inputs.len())));
        }
        f.inputs
            .iter()
            .zip(arguments)
            .try_for_each(|(arg, value)| self.codec(&arg.type_)?.validate(value))
    }
    /// Decode a method’s declared result, requiring a void value for a method without
    /// output.
    pub fn decode_result(&self, method: &str, raw: &ScVal) -> Result<Value> {
        let function = self.function(method)?;
        match function.outputs.first() {
            Some(ty) => self.codec(ty)?.decode(raw),
            None => <()>::from_scval(raw).map(|()| Value::Null),
        }
    }
}

/// An error case from an ABI error enum.
#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ContractError {
    /// Name of the declaring error enum.
    pub enum_name: String,
    /// Symbolic case name.
    pub name: String,
    /// Contract-local error number.
    pub code: u32,
    /// Documentation embedded by the contract author.
    pub doc: String,
}

/// Borrow the UTF-8 name of a user-defined type, if present.
pub fn type_name(entry: &ScSpecEntry) -> Option<&str> {
    let name = match entry {
        ScSpecEntry::UdtStructV0(e) => e.name.as_slice(),
        ScSpecEntry::UdtUnionV0(e) => e.name.as_slice(),
        ScSpecEntry::UdtEnumV0(e) => e.name.as_slice(),
        ScSpecEntry::UdtErrorEnumV0(e) => e.name.as_slice(),
        _ => return None,
    };
    std::str::from_utf8(name).ok()
}
/// Build a named ABI type reference within the XDR length bound.
pub fn user_type(name: &str) -> Result<ScSpecTypeDef> {
    let name = name
        .try_into()
        .map_err(|_| schema_error("Custom type name too long"))?;
    Ok(ScSpecTypeDef::Udt(ScSpecTypeUdt { name }))
}
/// Wrap a type in an optional declaration.
pub fn option(ty: ScSpecTypeDef) -> ScSpecTypeDef {
    ScSpecTypeDef::Option(Box::new(ScSpecTypeOption {
        value_type: Box::new(ty),
    }))
}
/// Construct a result with separate success and failure declarations.
pub fn result(ok: ScSpecTypeDef, err: ScSpecTypeDef) -> ScSpecTypeDef {
    ScSpecTypeDef::Result(Box::new(ScSpecTypeResult {
        ok_type: Box::new(ok),
        error_type: Box::new(err),
    }))
}
/// Construct a variable-length collection of one element type.
pub fn vector(element: ScSpecTypeDef) -> ScSpecTypeDef {
    ScSpecTypeDef::Vec(Box::new(ScSpecTypeVec {
        element_type: Box::new(element),
    }))
}
/// Construct a map declaration with explicit key and value types.
pub fn map(key: ScSpecTypeDef, value: ScSpecTypeDef) -> ScSpecTypeDef {
    ScSpecTypeDef::Map(Box::new(ScSpecTypeMap {
        key_type: Box::new(key),
        value_type: Box::new(value),
    }))
}
/// Build an ordered fixed-arity tuple within the protocol bound.
pub fn tuple(types: Vec<ScSpecTypeDef>) -> Result<ScSpecTypeDef> {
    let value_types = types
        .try_into()
        .map_err(|_| schema_error("Tuples contain up to 12 elements"))?;
    Ok(ScSpecTypeDef::Tuple(Box::new(ScSpecTypeTuple {
        value_types,
    })))
}

/// Resolve a member of an enum or contract error definition.
pub fn enum_name(entry: &ScSpecEntry, code: u32) -> Option<String> {
    match entry {
        ScSpecEntry::UdtEnumV0(e) => e
            .cases
            .iter()
            .find(|c| c.value == code)
            .map(|c| c.name.to_utf8_string_lossy()),
        ScSpecEntry::UdtErrorEnumV0(e) => e
            .cases
            .iter()
            .find(|c| c.value == code)
            .map(|c| c.name.to_utf8_string_lossy()),
        _ => None,
    }
}
