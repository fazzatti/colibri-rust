use super::*;

const DERIVE: &str = "#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]";
fn codec(name: &str, encode: &str, decode: &str) -> String {
    format!(
        "impl sdk::SorobanValue for {name}{{
        fn to_scval(&self)->sdk::Result<sdk::ScVal>{{{encode}}}
        fn from_scval(value:&sdk::ScVal)->sdk::Result<Self>{{{decode}}}
    }}"
    )
}

fn positional(fields: &[ScSpecUdtStructFieldV0]) -> Result<bool> {
    let numbered = fields
        .iter()
        .any(|f| !f.name.is_empty() && f.name.iter().all(u8::is_ascii_digit));
    if numbered
        && fields
            .iter()
            .enumerate()
            .any(|(i, f)| f.name.as_slice() != i.to_string().as_bytes())
    {
        return Err(CBG_002.error("Tuple struct fields must use consecutive positions from zero"));
    }
    Ok(numbered)
}
fn tuple_struct(
    model: &Types<'_>,
    name: &str,
    raw: &str,
    fields: &[ScSpecUdtStructFieldV0],
) -> Result<String> {
    let mut members = String::new();
    let mut enc = String::new();
    let mut dec = String::new();
    for (i, f) in fields.iter().enumerate() {
        members.push_str(&format!(
            "{}pub {},",
            docs(&f.doc),
            model.rust(&f.type_, Some(raw))?
        ));
        enc.push_str(&format!("sdk::SorobanValue::to_scval(&self.{i})?,"));
        dec.push_str(&format!("sdk::SorobanValue::from_scval(&items[{i}])?,"));
    }
    let methods = codec(
        name,
        &format!("sdk::values::vector(vec![{enc}])"),
        &format!(
            "let items=sdk::values::exact_vector(value,{})?; Ok(Self({dec}))",
            fields.len()
        ),
    );
    Ok(format!("{DERIVE}pub struct {name}({members});{methods}"))
}
fn structure(model: &Types<'_>, name: &str, raw: &str, s: &ScSpecUdtStructV0) -> Result<String> {
    if positional(&s.fields)? {
        return tuple_struct(model, name, raw, &s.fields);
    }
    let fields = model.fields(
        s.fields
            .iter()
            .map(|f| (f.doc.as_slice(), f.name.as_slice(), &f.type_)),
        Some(raw),
    )?;
    let members = fields.iter().map(Field::declaration).collect::<String>();
    let enc = fields
        .iter()
        .map(|f| format!("({:?},{}),", f.abi, f.encoded()))
        .collect::<String>();
    let dec = fields.iter().map(Field::decoded).collect::<String>();
    let methods = if fields.is_empty() {
        codec(
            name,
            "sdk::values::map([])",
            "sdk::values::RecordFields::parse(value)?;Ok(Self{})",
        )
    } else {
        codec(
            name,
            &format!("sdk::values::record([{enc}])"),
            &format!("let fields=sdk::values::RecordFields::parse(value)?;Ok(Self{{{dec}}})"),
        )
    };
    Ok(format!("{DERIVE}pub struct {name}{{{members}}}{methods}"))
}

#[derive(Default)]
struct Variants {
    used: BTreeSet<String>,
    declarations: String,
    encode: String,
    decode: String,
}
impl Variants {
    fn claim(&mut self, raw: &str) -> Result<String> {
        let name = type_ident(raw)?;
        if !self.used.insert(name.clone()) || matches!(name.as_str(), "ToScval" | "FromScval") {
            return Err(CBG_002.error(format!("Ambiguous or reserved enum case {raw}")));
        }
        Ok(name)
    }
    fn union_case(
        &mut self,
        model: &Types<'_>,
        owner: &str,
        case: &ScSpecUdtUnionCaseV0,
    ) -> Result<()> {
        let (doc, name, items) = match case {
            ScSpecUdtUnionCaseV0::VoidV0(v) => (docs(&v.doc), abi_name(&v.name)?, &[][..]),
            ScSpecUdtUnionCaseV0::TupleV0(v) => (docs(&v.doc), abi_name(&v.name)?, &v.type_[..]),
        };
        let label = self.claim(name)?;
        let mut pattern = String::new();
        let mut decode = String::new();
        let mut encode = String::new();
        let mut types = String::new();
        if !items.is_empty() {
            types = model.tuple(items, Some(owner))?;
            pattern.push('(');
            decode.push('(');
            for i in 0..items.len() {
                pattern.push_str(&format!("x{i},"));
                encode.push_str(&format!("sdk::SorobanValue::to_scval(x{i})?,"));
                decode.push_str(&format!("sdk::SorobanValue::from_scval(&items[{i}])?,"));
            }
            pattern.push(')');
            decode.push(')');
        }
        self.declarations.push_str(&format!("{doc}{label}{types},"));
        self.encode.push_str(&format!(
            "Self::{label}{pattern}=>sdk::values::union({name:?},vec![{encode}]),"
        ));
        self.decode.push_str(&format!(
            "({name:?},{})=>Ok(Self::{label}{decode}),",
            items.len()
        ));
        Ok(())
    }
    fn check(&self, name: &str) -> Result<()> {
        if self.used.is_empty() {
            return Err(CBG_002.error(format!("Empty enum {name}")));
        }
        Ok(())
    }
}
fn union(model: &Types<'_>, name: &str, raw: &str, u: &ScSpecUdtUnionV0) -> Result<String> {
    let mut cases = Variants::default();
    for case in &u.cases {
        cases.union_case(model, raw, case)?;
    }
    cases.check(name)?;
    let methods = codec(
        name,
        &format!("match self{{{}}}", cases.encode),
        &format!(
            r#"
        let (tag,items)=sdk::values::split_union(value)?;
        match (tag.as_str(),items.len()){{{} _=>Err(sdk::values::schema_error("Unknown {name} tag or payload length"))}}
    "#,
            cases.decode
        ),
    );
    Ok(format!(
        "{DERIVE}pub enum {name}{{{}}}{methods}",
        cases.declarations
    ))
}

type NumericCase<'a> = (&'a [u8], &'a [u8], u32);
fn numeric<'a>(name: &str, values: impl Iterator<Item = NumericCase<'a>>) -> Result<String> {
    let mut cases = Variants::default();
    let mut numbers = BTreeSet::new();
    for (doc, raw, n) in values {
        let label = cases.claim(abi_name(raw)?)?;
        if !numbers.insert(n) {
            return Err(CBG_002.error(format!("Duplicate {name} discriminant {n}")));
        }
        cases
            .declarations
            .push_str(&format!("{}{label}={n},", docs(doc)));
        cases.decode.push_str(&format!("{n}=>Ok(Self::{label}),"));
    }
    cases.check(name)?;
    let methods = codec(
        name,
        "Ok(sdk::ScVal::U32(*self as u32))",
        &format!(
            r#"
        match <u32 as sdk::SorobanValue>::from_scval(value)?{{{} _=>Err(sdk::values::schema_error("Unknown {name} value"))}}
    "#,
            cases.decode
        ),
    );
    Ok(format!(
        "{DERIVE}#[derive(Copy)]#[repr(u32)]pub enum {name}{{{}}}{methods}",
        cases.declarations
    ))
}

pub(super) fn render(model: &Types<'_>) -> Result<String> {
    let mut out = String::new();
    if !model.declarations.is_empty() {
        out.push_str("use ::stellar_colibri as sdk;");
    }
    for (raw, entry) in &model.declarations {
        let name = &model.aliases[raw];
        use model::Declaration::*;
        let (doc, body) = match entry {
            Struct(s) => (docs(&s.doc), structure(model, name, raw, s)),
            Union(u) => (docs(&u.doc), union(model, name, raw, u)),
            Enum(e) => (
                docs(&e.doc),
                numeric(
                    name,
                    e.cases
                        .iter()
                        .map(|c| (c.doc.as_slice(), c.name.as_slice(), c.value)),
                ),
            ),
            Errors(e) => (
                docs(&e.doc),
                numeric(
                    name,
                    e.cases
                        .iter()
                        .map(|c| (c.doc.as_slice(), c.name.as_slice(), c.value)),
                ),
            ),
        };
        out.push_str(&doc);
        out.push_str(&body?);
    }
    Ok(out)
}
