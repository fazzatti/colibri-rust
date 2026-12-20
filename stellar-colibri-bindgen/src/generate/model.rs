use super::*;
use stellar_colibri::spec::type_name;

pub(super) enum Declaration<'a> {
    Struct(&'a ScSpecUdtStructV0),
    Union(&'a ScSpecUdtUnionV0),
    Enum(&'a ScSpecUdtEnumV0),
    Errors(&'a ScSpecUdtErrorEnumV0),
}
/// Native type names are assigned before rendering so forward and recursive
/// references use the same aliases as the declarations.
pub(super) struct Types<'a> {
    pub declarations: BTreeMap<String, Declaration<'a>>,
    pub aliases: BTreeMap<String, String>,
    edges: BTreeMap<String, BTreeSet<String>>,
}
impl<'a> Types<'a> {
    pub fn new(spec: &'a Spec, warnings: &mut Vec<String>) -> Result<Self> {
        let mut used = BTreeSet::new();
        let mut entries = BTreeMap::new();
        let mut aliases = BTreeMap::new();
        let mut edges = BTreeMap::new();
        for entry in spec.entries() {
            let declaration = match entry {
                ScSpecEntry::UdtStructV0(s) => Declaration::Struct(s),
                ScSpecEntry::UdtUnionV0(s) => Declaration::Union(s),
                ScSpecEntry::UdtEnumV0(e) => Declaration::Enum(e),
                ScSpecEntry::UdtErrorEnumV0(e) => Declaration::Errors(e),
                _ => continue,
            };
            let name =
                type_name(entry).ok_or_else(|| CBG_002.error("Invalid UTF-8 in ABI type name"))?;
            if entries.contains_key(name) {
                warnings.push(format!("Repeated ABI type {name}. The first declaration is used. Ambiguous method types are rejected."));
                continue;
            }
            let alias = unique_type(name, &mut used)?;
            if alias != name {
                warnings.push(format!("ABI type {name} is available as {alias}."));
            }
            entries.insert(name.to_owned(), declaration);
            aliases.insert(name.to_owned(), alias);
            edges.insert(name.to_owned(), references(entry));
        }
        Ok(Self {
            declarations: entries,
            aliases,
            edges,
        })
    }
    /// Only recursive edges through fixed-size containers need indirection.
    fn recursive(&self, target: &str, owner: &str) -> bool {
        let mut todo = vec![target];
        let mut seen = BTreeSet::new();
        while let Some(current) = todo.pop() {
            if current == owner {
                return true;
            }
            if seen.insert(current) {
                todo.extend(
                    self.edges
                        .get(current)
                        .into_iter()
                        .flatten()
                        .map(String::as_str),
                );
            }
        }
        false
    }
    fn custom(&self, ty: &ScSpecTypeUdt, owner: Option<&str>) -> Result<String> {
        let name = ty.name.to_utf8_string_lossy();
        let alias = self
            .aliases
            .get(&name)
            .ok_or_else(|| CBG_002.error(format!("Unknown user type {name}")))?;
        let path = format!("super::types::{alias}");
        if owner.is_some_and(|source| self.recursive(&name, source)) {
            Ok(format!("Box<{path}>"))
        } else {
            Ok(path)
        }
    }
    pub fn rust(&self, ty: &T, owner: Option<&str>) -> Result<String> {
        match ty {
            T::Option(v) => self
                .rust(&v.value_type, owner)
                .map(|t| format!("Option<{t}>")),
            T::Vec(v) => self
                .rust(&v.element_type, None)
                .map(|t| format!("Vec<{t}>")),
            T::Map(m) => self.pair(
                "::std::collections::BTreeMap",
                &m.key_type,
                &m.value_type,
                None,
            ),
            T::Result(r) => self.pair("sdk::values::AbiResult", &r.ok_type, &r.error_type, owner),
            T::Tuple(t) if t.value_types.is_empty() => Ok("sdk::values::EmptyTuple".into()),
            T::Tuple(t) => self.tuple(&t.value_types, owner),
            T::BytesN(n) => Ok(format!("[u8;{}]", n.n)),
            T::Udt(u) => self.custom(u, owner),
            t => Ok(scalar(t)),
        }
    }
    fn pair(&self, name: &str, left: &T, right: &T, owner: Option<&str>) -> Result<String> {
        let a = self.rust(left, owner)?;
        self.rust(right, owner).map(|b| format!("{name}<{a},{b}>"))
    }
    pub fn tuple(&self, types: &[T], owner: Option<&str>) -> Result<String> {
        types
            .iter()
            .map(|ty| self.rust(ty, owner))
            .collect::<Result<Vec<_>>>()
            .map(|items| format!("({},)", items.join(",")))
    }
}
fn references(entry: &ScSpecEntry) -> BTreeSet<String> {
    let mut stack = Vec::new();
    match entry {
        ScSpecEntry::UdtStructV0(s) => stack.extend(s.fields.iter().map(|f| &f.type_)),
        ScSpecEntry::UdtUnionV0(u) => {
            for case in &u.cases {
                if let ScSpecUdtUnionCaseV0::TupleV0(t) = case {
                    stack.extend(t.type_.iter());
                }
            }
        }
        _ => {}
    }
    let mut names = BTreeSet::new();
    while let Some(ty) = stack.pop() {
        match ty {
            T::Udt(t) => {
                names.insert(t.name.to_utf8_string_lossy());
            }
            T::Option(opt) => stack.push(&opt.value_type),
            T::Tuple(t) => stack.extend(t.value_types.iter()),
            T::Result(r) => stack.extend([&*r.ok_type, &*r.error_type]),
            _ => {}
        }
    }
    names
}
fn scalar(t: &T) -> String {
    let prefix = match t {
        T::Val => return "sdk::ScVal".into(),
        T::Void => return "()".into(),
        T::Error => return "sdk::xdr::ScError".into(),
        T::Timepoint => return "sdk::xdr::TimePoint".into(),
        T::Address => return "sdk::xdr::ScAddress".into(),
        T::Duration => "sdk::xdr::",
        T::Bytes | T::Symbol => "sdk::",
        T::U256 | T::I256 | T::MuxedAddress => "sdk::values::",
        T::String => "",
        // Bool and the fixed-width native Rust integers.
        _ => return t.name().to_ascii_lowercase(),
    };
    format!("{prefix}{}", t.name())
}

pub(super) struct Field {
    pub doc: String,
    pub abi: String,
    pub name: String,
    pub ty: String,
}
impl Field {
    pub fn declaration(&self) -> String {
        format!("{}pub {}: {},", self.doc, self.name, self.ty)
    }
    pub fn encoded(&self) -> String {
        format!("sdk::SorobanValue::to_scval(&self.{})?", self.name)
    }
    pub fn decoded(&self) -> String {
        format!("{}:fields.get({:?})?,", self.name, self.abi)
    }
}
impl Types<'_> {
    pub fn fields<'a>(
        &self,
        values: impl Iterator<Item = (&'a [u8], &'a [u8], &'a T)>,
        owner: Option<&str>,
    ) -> Result<Vec<Field>> {
        // Normalize once and diagnose collisions instead of emitting ambiguous fields.
        let mut names = BTreeSet::new();
        let mut output = vec![];
        for (raw_doc, raw, ty) in values {
            let abi = abi_name(raw)?;
            let name = member(abi)?;
            if !names.insert(name.clone()) {
                return Err(CBG_002.error(format!("Duplicate normalized field {name}")));
            }
            output.push(Field {
                doc: docs(raw_doc),
                name,
                abi: abi.into(),
                ty: self.rust(ty, owner)?,
            });
        }
        Ok(output)
    }
}
