use super::*;
use heck::{ToSnakeCase, ToUpperCamelCase};

const FALLBACK: &str = "ContractClient";
const BUILTIN: &[&str] = &[
    "Self",
    "Ok",
    "Err",
    "Some",
    "None",
    "Option",
    "Result",
    "Vec",
    "String",
    "Box",
    "Default",
    "Send",
    "Sync",
    "Clone",
    "Debug",
    "Eq",
    "PartialEq",
    "Ord",
    "PartialOrd",
    "Hash",
    "Sized",
    "ContractMethods",
    "MethodInput",
    "BoundMethod",
];
const RESERVED: &[&str] = &[
    "new",
    "from_contract",
    "contract",
    "contract_mut",
    "into_contract",
    "from_wasm",
    "from_id",
    "with_errors",
    "with_error_map",
    "install_error_map",
    "bind",
    "bind_method",
    "client",
    "id",
    "spec",
    "wasm",
    "wasm_hash",
    "external_ref",
    "loaded_snapshot",
    "metadata",
    "sep_claims",
    "claims_sep",
    "footprint",
    "ledger_entry",
    "instance",
    "code",
    "load_spec_from_wasm",
    "load_spec_from_network",
    "ensure_spec",
    "load_contract_errors",
    "read",
    "read_raw",
    "read_as",
    "invoke",
    "invoke_raw",
    "invoke_as",
    "call",
    "method",
    "encode_call",
    "deploy_operation",
    "deploy",
    "constructor",
    "upload_wasm",
    "decode_invocation_result",
    "read_pipe",
    "invoke_pipe",
    "events",
    "load_events",
    "set_spec",
    "with_spec",
    "clone",
    "to_owned",
    "from",
    "into",
    "as_ref",
    "as_mut",
    "deref",
    "deref_mut",
    "type_id",
    "borrow",
    "borrow_mut",
    "drop",
    "from_network",
    "from_address",
    "inspect_standards",
    "try_from",
    "try_into",
];
fn is_ident(s: &str) -> bool {
    s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        && syn::parse_str::<syn::Ident>(s).is_ok()
}
fn starts_upper(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
}
/// Require a valid unreserved ASCII Rust identifier beginning with an uppercase letter.
pub fn validate_client_name(name: &str) -> Result<()> {
    if !starts_upper(name) || !is_ident(name) || BUILTIN.contains(&name) {
        return Err(CBG_001.error(format!(
            "Choose an unreserved PascalCase Rust client name instead of {name:?}"
        )));
    }
    Ok(())
}
/// Require a Cargo package name whose normalized library identifier is usable by the
/// generated code.
pub fn validate_package_name(name: &str) -> Result<()> {
    let valid = name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name.len() <= 64
        && name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"-_".contains(&c));
    let library = name.replace('-', "_");
    if !valid
        || !is_ident(&library)
        || matches!(
            library.as_str(),
            "stellar_colibri" | "test" | "core" | "std" | "alloc"
        )
    {
        return Err(CBG_001.error(format!("Invalid Rust package name {name:?}")));
    }
    Ok(())
}
impl GenerateBindingsOptions {
    /// Check both client naming and the selected package or module layout.
    pub fn validate(&self) -> Result<()> {
        validate_client_name(&self.client_name)?;
        match (self.output, &self.package_name) {
            (Output::Files, None) => Ok(()),
            (Output::Package, Some(name)) => validate_package_name(name),
            (Output::Files, Some(_)) => {
                Err(CBG_001.error("A package name requires package output"))
            }
            (Output::Package, None) => Err(CBG_001.error("Package output requires a package name")),
        }
    }
}
/// Suggest a valid Rust client name based on a Wasm filename when possible.
pub fn default_client_name(path: Option<&str>) -> String {
    let Some(file) = path.and_then(|p| p.rsplit(['/', '\\']).next()) else {
        return FALLBACK.into();
    };
    let name = if file.to_ascii_lowercase().ends_with(".wasm") {
        &file[..file.len() - 5]
    } else {
        file
    };
    let proposed = name.to_upper_camel_case();
    if validate_client_name(&proposed).is_ok() {
        proposed
    } else {
        FALLBACK.into()
    }
}
pub(super) fn type_ident(name: &str) -> Result<String> {
    let s = name.to_upper_camel_case();
    if !starts_upper(&s) || !is_ident(&s) {
        return Err(CBG_002.error(format!("Invalid ABI type name {name:?}")));
    }
    Ok(s)
}
pub(super) fn member(name: &str) -> Result<String> {
    let mut s = name.to_snake_case();
    if s.is_empty() {
        return Err(CBG_002.error(format!("Expected an ABI identifier, found {name:?}")));
    }
    if s.as_bytes()[0].is_ascii_digit() {
        s.insert(0, '_');
    }
    if !is_ident(&s) {
        s.push('_');
    }
    Ok(s)
}
pub(super) fn unique_type(name: &str, used: &mut BTreeSet<String>) -> Result<String> {
    type_ident(name).map(|v| claim_type(v, used))
}
pub(super) fn claim_type(mut value: String, used: &mut BTreeSet<String>) -> String {
    while BUILTIN.contains(&value.as_str()) || !used.insert(value.clone()) {
        value.push_str("Value");
    }
    value
}
pub(super) fn abi_name(bytes: &[u8]) -> Result<&str> {
    let name = std::str::from_utf8(bytes).map_err(|e| CBG_002.caused_by(e))?;
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err(CBG_002.error(format!("Invalid ABI name {name:?}")));
    }
    Ok(name)
}

/// Distinct Rust names generated for an original ABI function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodBinding {
    /// Exact on-chain function symbol.
    pub name: String,
    /// Rust method on the generated client.
    pub method: String,
    /// Rust argument record type.
    pub input: String,
    /// Public constant for the ABI symbol.
    pub constant: String,
    /// Whether the generator had to disambiguate a preferred name.
    pub collision: bool,
}
fn function_names(spec: &Spec) -> Result<Vec<(String, String)>> {
    let mut names = BTreeSet::new();
    let mut result = Vec::new();
    for f in spec.functions() {
        let name = abi_name(&f.name.0)?;
        if !names.insert(name) {
            return Err(CBG_002.error(format!("Duplicate function {name}")));
        }
        if name != "__constructor" {
            result.push((name.into(), member(name)?));
        }
    }
    Ok(result)
}
/// Resolve reserved and normalized names without taking another method's
/// preferred spelling. All generated methods still dispatch the original name.
pub fn method_bindings(spec: &Spec) -> Result<Vec<MethodBinding>> {
    let functions = function_names(spec)?;
    let mut occupied: BTreeSet<_> = functions.iter().map(|(_, m)| m.clone()).collect();
    let mut assigned: BTreeSet<_> = RESERVED.iter().map(|s| s.to_string()).collect();
    occupied.extend(assigned.iter().cloned());
    let mut types = BTreeSet::from(["ConstructorArgs".into()]);
    let mut result = Vec::new();
    for (name, preferred) in functions {
        let mut method = preferred.clone();
        if assigned.contains(&method) {
            method.push_str("_method");
            while occupied.contains(&method) {
                method.push_str("_method");
            }
        }
        occupied.insert(method.clone());
        assigned.insert(method.clone());
        let base = method.trim_start_matches('_');
        let label = if base.as_bytes()[0].is_ascii_digit() {
            format!("Call_{base}_args")
        } else {
            format!("{base}_args")
        };
        let input = claim_type(label.to_upper_camel_case(), &mut types);
        let constant = method.to_ascii_uppercase();
        result.push(MethodBinding {
            name,
            collision: method != preferred,
            method,
            constant,
            input,
        });
    }
    Ok(result)
}
