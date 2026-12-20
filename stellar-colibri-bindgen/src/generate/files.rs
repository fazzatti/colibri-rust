use super::*;
pub(super) fn constants(
    spec: &Spec,
    encoded: &[String],
    bindings: &[MethodBinding],
    provenance: Option<&BindingProvenance>,
) -> String {
    let names = bindings.iter().map(|b| b.name.as_str()).collect::<Vec<_>>();
    let errors = spec
        .errors()
        .into_values()
        .flatten()
        .map(|e| (e.code, e.enum_name, e.name, e.doc))
        .collect::<Vec<_>>();
    let mut out = format!(
        r#"
    use ::stellar_colibri as sdk;
    pub const METHODS:&[&str]=&{names:?};
    #[doc="Code, enum, case and original documentation, including duplicate codes."]
    pub const ERRORS:&[(u32,&str,&str,&str)]=&{errors:?};
    #[doc="Returns an independently editable map. Duplicate codes require explicit disambiguation."]
    pub fn error_map()->sdk::Result<sdk::plugins::ContractErrorMap>{{
        sdk::plugins::extract_contract_error_map(&spec()?)
    }}
    pub const SPEC_XDR:&[&str]=&{encoded:?};
    #[doc="The embedded ABI is parsed once and shared immutably."]
    pub fn spec()->sdk::Result<sdk::Spec>{{
        static SPEC: ::std::sync::OnceLock<sdk::Result<sdk::Spec>>=::std::sync::OnceLock::new();
        SPEC.get_or_init(||sdk::Spec::from_base64(SPEC_XDR)).clone()
    }}"#
    );
    if let Some(source) = provenance {
        let json = serde_json::to_string(source).expect("typed provenance");
        out.push_str(&format!("pub const PROVENANCE_JSON:&str={json:?};"));
    }
    out
}
fn package(plan: &mut GeneratedBindings, name: &str, package: &str) {
    let version = env!("CARGO_PKG_VERSION");
    plan.scaffold.insert(
        "Cargo.toml".into(),
        format!(
            r#"[package]
name = "{package}"
version = "0.1.0"
edition = "2024"
rust-version = "1.93"
publish = false

[dependencies]
stellar-colibri = "{version}"
"#
        ),
    );
    plan.scaffold.insert(
        "src/lib.rs".into(),
        "mod generated;\npub use generated::*;\n".into(),
    );
    let library = package.replace('-', "_");
    plan.scaffold.insert(
        "README.md".into(),
        format!(
            r#"# {name}

Typed Stellar contract client for Rust.

```rust
use {library}::{name};
use stellar_colibri::{{Client, ContractId, Result}};

fn connect(client: Client, id: ContractId) -> Result<{name}> {{
    {name}::from_id(client, id)
}}
```

Use `read().await` to simulate and `invoke(config).await` to submit a method.
`call()` exposes the native contract call and `operation()` makes an operation
for a custom pipeline. Contract error matching is opt-in with `with_errors`.
Types, named inputs, declared events and embedded ABI metadata are available in
`types`, `methods`, `events` and `constants`.

Keep handwritten code in `src/lib.rs` or separate modules. Regenerate only
`src/generated`. A custom scaffold is preserved on subsequent runs.
"#
        ),
    );
}
fn format_rust(code: &str) -> Result<String> {
    syn::parse_file(code)
        .map(|file| format!("{GENERATED_MARKER}\n{}", prettyplease::unparse(&file)))
        .map_err(|e| CBG_002.error(format!("Invalid generated syntax. {e}")))
}
pub(super) fn finish(
    plan: &mut GeneratedBindings,
    options: &GenerateBindingsOptions,
    modules: BTreeMap<&str, String>,
) -> Result<()> {
    let prefix = if let Some(package_name) = &options.package_name {
        package(plan, &options.client_name, package_name);
        "src/generated/"
    } else {
        ""
    };
    let mut index = String::new();
    for (name, code) in modules {
        plan.files
            .insert(format!("{prefix}{name}.rs"), format_rust(&code)?);
        index.push_str(&format!("pub mod {name};"));
    }
    index.push_str(&format!("pub use self::client::{};", options.client_name));
    plan.files
        .insert(format!("{prefix}mod.rs"), format_rust(&index)?);
    Ok(())
}
#[cfg(test)]
#[path = "../../tests/unit/generate/files.rs"]
mod tests;
