//! Demand-driven codecs for dynamic ABIs. Typed callers can bypass JSON.
use super::Spec;
use crate::{
    Result,
    values::{self as val, invalid, schema_error},
    wire,
    xdr::*,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
mod custom;
mod decode;
mod encode;

/// Evolution tolerates additional fields and absent optional fields on reads.
/// Both policies reject unrecognized names when writing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum StructFields {
    /// Tolerate additional fields and absent optional fields on reads.
    #[default]
    Evolution,
    /// Require the exact declared field set on reads.
    Strict,
}

/// An encoded value carrying the identity of the schema that produced it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundValue {
    raw: ScVal,
    identity: [u8; 32],
}
impl BoundValue {
    /// Encode the validated value without converting through JSON.
    pub fn to_xdr(&self) -> Result<Vec<u8>> {
        wire::encode(&self.raw)
    }
    /// Return the validated XDR as standard base64.
    pub fn to_base64(&self) -> Result<String> {
        wire::base64(&self.raw)
    }
    /// Return the validated XDR as hexadecimal.
    pub fn to_hex(&self) -> Result<String> {
        wire::to_hex(&self.raw)
    }
    /// Borrow the validated Soroban value, preserving the binding.
    pub fn raw(&self) -> &ScVal {
        &self.raw
    }
    /// Consume the binding and return the untagged protocol value.
    pub fn into_raw(self) -> ScVal {
        self.raw
    }
    /// Identity of the ABI type and its reachable declarations.
    pub fn identity(&self) -> [u8; 32] {
        self.identity
    }
}

/// Reusable encoder and decoder bound to a resolved ABI type.
#[derive(Debug, Clone)]
pub struct Codec {
    types: Arc<BTreeMap<String, ScSpecEntry>>,
    ty: ScSpecTypeDef,
    fields: StructFields,
    identity: [u8; 32],
}
impl Codec {
    pub(super) fn new(spec: Spec, ty: ScSpecTypeDef) -> Result<Self> {
        let mut types = BTreeMap::new();
        identity(&spec, &ty, &mut types).map(|identity| Self {
            types: Arc::new(types),
            ty,
            fields: StructFields::Evolution,
            identity,
        })
    }
    /// Borrow the root protocol declaration.
    pub fn ty(&self) -> &ScSpecTypeDef {
        &self.ty
    }
    /// Choose a read policy for named structs, including nested values.
    #[must_use]
    pub fn with_struct_fields(mut self, policy: StructFields) -> Self {
        self.fields = policy;
        self
    }
    /// Return the identity of the complete reachable schema.
    pub fn identity(&self) -> [u8; 32] {
        self.identity
    }
    /// Encode a dynamic JSON input using the ABI’s exact numeric widths and
    /// discriminants.
    pub fn encode(&self, data: &Value) -> Result<ScVal> {
        self.encode_at(&self.ty, data, 0)
    }
    /// Validate the Soroban value and project it to the ABI’s JSON representation.
    pub fn decode(&self, data: &ScVal) -> Result<Value> {
        self.decode_at(&self.ty, data, 0)
    }
    /// Check the entire value without exposing a converted result.
    pub fn validate(&self, data: &ScVal) -> Result<()> {
        self.decode(data).map(drop)
    }
    /// Encode a dynamic value and retain this codec’s identity.
    pub fn bind(&self, data: &Value) -> Result<BoundValue> {
        self.encode(data).map(|raw| BoundValue {
            raw,
            identity: self.identity,
        })
    }
    /// Encode and validate a native value before attaching the schema identity.
    pub fn bind_native(&self, data: &impl val::SorobanValue) -> Result<BoundValue> {
        data.to_scval().and_then(|raw| self.from_scval(raw))
    }
    /// Decode wire data, then check it against this codec's exact schema.
    pub fn from_xdr(&self, input: wire::XdrInput<'_, ScVal>) -> Result<BoundValue> {
        input.resolve().and_then(|raw| self.from_scval(raw))
    }
    /// Check and retain an owned value without re-encoding it.
    pub fn from_scval(&self, raw: ScVal) -> Result<BoundValue> {
        self.validate(&raw).map(|()| BoundValue {
            raw,
            identity: self.identity,
        })
    }
    /// Require both an identical schema and a valid value under the current field policy.
    pub fn accept<'a>(&self, value: &'a BoundValue) -> Result<&'a ScVal> {
        if self.identity != value.identity {
            return Err(crate::error::codes::SV_002.error("Incompatible Soroban codec identity"));
        }
        self.validate(&value.raw).map(|()| &value.raw)
    }
}
fn depth(level: usize) -> Result<()> {
    if level > 64 {
        Err(invalid("Contract value nesting exceeds 64"))
    } else {
        Ok(())
    }
}
fn arity(expected: usize, actual: usize) -> Result<()> {
    if expected == actual {
        Ok(())
    } else {
        Err(invalid(format!(
            "Expected {expected} fields, received {actual}"
        )))
    }
}

/// Traverse dependencies independently of the value, including omitted optionals
/// and empty collections. The sorted set gives stable results across entry orders.
fn identity(
    spec: &Spec,
    ty: &ScSpecTypeDef,
    references: &mut BTreeMap<String, ScSpecEntry>,
) -> Result<[u8; 32]> {
    let mut stack = vec![ty];
    while let Some(item) = stack.pop() {
        use ScSpecTypeDef::*;
        match item {
            Udt(d) => {
                let name = d.name.to_utf8_string_lossy();
                if let std::collections::btree_map::Entry::Vacant(slot) =
                    references.entry(name.clone())
                {
                    let entry = spec.find_type(&name)?;
                    slot.insert(normalized_entry(entry));
                    push_fields(entry, &mut stack);
                }
            }
            Option(d) => stack.push(&d.value_type),
            Vec(d) => stack.push(&d.element_type),
            Map(d) => stack.extend([&*d.key_type, &*d.value_type]),
            Result(d) => stack.extend([&*d.ok_type, &*d.error_type]),
            Tuple(d) => stack.extend(d.value_types.iter()),
            _ => {}
        }
    }
    let mut digest = Sha256::new();
    digest.update(wire::encode(ty)?);
    for entry in references.values() {
        digest.update(wire::encode(entry)?);
    }
    Ok(digest.finalize().into())
}
fn push_fields<'a>(entry: &'a ScSpecEntry, stack: &mut Vec<&'a ScSpecTypeDef>) {
    match entry {
        ScSpecEntry::UdtStructV0(s) => stack.extend(s.fields.iter().map(|field| &field.type_)),
        ScSpecEntry::UdtUnionV0(u) => {
            for case in u.cases.iter() {
                if let ScSpecUdtUnionCaseV0::TupleV0(t) = case {
                    stack.extend(t.type_.iter());
                }
            }
        }
        _ => {}
    }
}
/// A structural copy suitable for ABI comparison. Comments and library labels
/// may change independently of contract-call semantics.
pub fn normalized_entry(entry: &ScSpecEntry) -> ScSpecEntry {
    let mut entry = entry.clone();
    match &mut entry {
        ScSpecEntry::UdtStructV0(s) => {
            s.doc = Default::default();
            s.lib = Default::default();
            for f in s.fields.iter_mut() {
                f.doc = Default::default();
            }
        }
        ScSpecEntry::UdtUnionV0(u) => {
            u.doc = Default::default();
            u.lib = Default::default();
            for case in u.cases.iter_mut() {
                match case {
                    ScSpecUdtUnionCaseV0::VoidV0(v) => v.doc = Default::default(),
                    ScSpecUdtUnionCaseV0::TupleV0(t) => t.doc = Default::default(),
                }
            }
        }
        ScSpecEntry::UdtEnumV0(e) => {
            e.doc = Default::default();
            e.lib = Default::default();
            for c in e.cases.iter_mut() {
                c.doc = Default::default();
            }
        }
        ScSpecEntry::UdtErrorEnumV0(e) => {
            e.doc = Default::default();
            e.lib = Default::default();
            for c in e.cases.iter_mut() {
                c.doc = Default::default();
            }
        }
        ScSpecEntry::FunctionV0(e) => {
            e.doc = Default::default();
            for arg in e.inputs.iter_mut() {
                arg.doc = Default::default();
            }
        }
        ScSpecEntry::EventV0(e) => {
            e.doc = Default::default();
            e.lib = Default::default();
            for arg in e.params.iter_mut() {
                arg.doc = Default::default();
            }
        }
    }
    entry
}
