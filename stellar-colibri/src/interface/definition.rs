use super::*;

/// Type constraint on a method parameter or result.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Requirement {
    /// Require a particular ABI type.
    Exact {
        /// Exact protocol type declaration.
        #[serde(rename = "type")]
        ty: ScSpecTypeDef,
    },
    /// Bind a named type consistently across all appearances.
    Variable {
        /// Name shared among related parameters and return values.
        name: String,
        /// Candidate types this variable may represent.
        #[serde(rename = "allowedTypes")]
        allowed_types: Vec<ScSpecTypeDef>,
    },
}
impl Requirement {
    /// Every occurrence of the same variable must bind to the same type.
    pub fn variable(name: &str, allowed_types: impl Into<Vec<ScSpecTypeDef>>) -> Self {
        Self::Variable {
            name: name.into(),
            allowed_types: allowed_types.into(),
        }
    }
}
impl From<ScSpecTypeDef> for Requirement {
    fn from(ty: ScSpecTypeDef) -> Self {
        Self::Exact { ty }
    }
}
/// Named function parameter with a type constraint.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Parameter {
    /// Argument name from the specification.
    pub name: String,
    /// Type or shared type variable accepted here.
    #[serde(rename = "type")]
    pub requirement: Requirement,
}
/// Ordered ABI signature of a required method.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Function {
    /// Original contract function symbol.
    pub name: String,
    /// Parameter names and constraints in call order.
    pub inputs: Vec<Parameter>,
    /// Constraints on returned values in declaration order.
    pub outputs: Vec<Requirement>,
}
impl Function {
    /// Begin a signature with no parameters or return values.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            inputs: vec![],
            outputs: vec![],
        }
    }
    /// Append a named argument and its type requirement.
    #[must_use]
    pub fn input(mut self, name: &str, ty: impl Into<Requirement>) -> Self {
        self.inputs.push(Parameter {
            name: name.into(),
            requirement: ty.into(),
        });
        self
    }
    /// Append a return type requirement.
    #[must_use]
    pub fn output(mut self, ty: impl Into<Requirement>) -> Self {
        self.outputs.push(ty.into());
        self
    }
}
/// Distinct kinds of user-defined contract declarations.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TypeKind {
    /// Named or positional struct.
    Struct,
    /// Tagged union with optional per-case payloads.
    Union,
    /// Numeric enumeration.
    Enum,
    /// Contract error enumeration.
    ErrorEnum,
}
/// Normalized definition of a required contract type.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct UserType {
    /// Type symbol as declared by the ABI.
    pub name: String,
    /// Required declaration category.
    pub kind: TypeKind,
    /// Structural representation with documentation and library metadata removed.
    pub definition: Value,
}

/// Remove documentation and library aliases recursively, retaining order of
/// struct fields, enum members and union cases.
pub fn normalize(mut value: Value) -> Value {
    strip_docs(&mut value);
    value
}
fn strip_docs(value: &mut Value) {
    match value {
        Value::Object(m) => {
            m.remove("doc");
            m.remove("lib");
            m.values_mut().for_each(strip_docs)
        }
        Value::Array(a) => a.iter_mut().for_each(strip_docs),
        _ => {}
    }
}
impl UserType {
    /// Project a user-defined spec entry, ignoring unrelated entries.
    pub fn from_entry(entry: &ScSpecEntry) -> Option<Self> {
        let (kind, name, raw) = match entry {
            ScSpecEntry::UdtStructV0(v) => (TypeKind::Struct, &v.name, json!(v)),
            ScSpecEntry::UdtUnionV0(v) => (TypeKind::Union, &v.name, json!(v)),
            ScSpecEntry::UdtEnumV0(v) => (TypeKind::Enum, &v.name, json!(v)),
            ScSpecEntry::UdtErrorEnumV0(v) => (TypeKind::ErrorEnum, &v.name, json!(v)),
            _ => return None,
        };
        Some(Self {
            name: name.to_utf8_string_lossy(),
            kind,
            definition: normalize(raw),
        })
    }
    /// Return this type’s name and category for comparison reports.
    pub fn id(&self) -> TypeId {
        TypeId {
            name: self.name.clone(),
            kind: self.kind,
        }
    }
    /// Describe a structure with fields in ABI order.
    pub fn structure<'a>(
        name: &str,
        fields: impl IntoIterator<Item = (&'a str, ScSpecTypeDef)>,
    ) -> Self {
        let fields: Vec<_> = fields
            .into_iter()
            .map(|(field, ty)| json!({"name":field,"type":ty}))
            .collect();
        Self {
            kind: TypeKind::Struct,
            name: name.into(),
            definition: json!({"name":name,"fields":fields}),
        }
    }
    /// Describe a tagged union using optional tuple payloads for each case.
    pub fn union<'a>(
        name: &str,
        cases: impl IntoIterator<Item = (&'a str, Option<Vec<ScSpecTypeDef>>)>,
    ) -> Self {
        let cases: Vec<_> = cases
            .into_iter()
            .map(|(case, ty)| match ty {
                None => json!({"void_v0":{"name":case}}),
                Some(types) => json!({"tuple_v0":{"name":case,"type":types}}),
            })
            .collect();
        Self {
            kind: TypeKind::Union,
            name: name.into(),
            definition: json!({"name":name,"cases":cases}),
        }
    }
    /// Describe a numeric enumeration with named case values.
    pub fn enumeration<'a>(name: &str, cases: impl IntoIterator<Item = (&'a str, u32)>) -> Self {
        let cases: Vec<_> = cases
            .into_iter()
            .map(|(case, v)| json!({"name":case,"value":v}))
            .collect();
        Self {
            kind: TypeKind::Enum,
            name: name.into(),
            definition: json!({"name":name,"cases":cases}),
        }
    }
}
/// Set of function and type obligations for a named interface.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Interface {
    /// Stable interface identifier.
    pub id: String,
    /// Human-readable interface name.
    pub name: String,
    /// Required function signatures.
    pub functions: Vec<Function>,
    /// Required user-defined types.
    pub types: Vec<UserType>,
}
impl Interface {
    /// Declare an interface with its initial set of required functions.
    pub fn new(id: &str, name: &str, functions: impl Into<Vec<Function>>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            functions: functions.into(),
            types: vec![],
        }
    }
    /// Supply user-defined declarations required by this interface.
    #[must_use]
    pub fn with_types(mut self, types: impl Into<Vec<UserType>>) -> Self {
        self.types = types.into();
        self
    }
}
/// A standards revision paired with one of its interfaces.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct StandardProvider {
    /// SEP number.
    pub sep: u64,
    /// Revision whose ABI is being checked.
    pub version: String,
    /// Specific obligations for this interface.
    pub interface: Interface,
}
impl StandardProvider {
    /// Bind a SEP number and revision to a custom or standard interface.
    pub fn new(sep: u64, version: &str, interface: Interface) -> Self {
        Self {
            sep,
            version: version.into(),
            interface,
        }
    }
}
