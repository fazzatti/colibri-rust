use super::*;
use ScSpecTypeDef as T;
use model::{Field, Types};
use names::{abi_name, claim_type, member, type_ident, unique_type};
mod custom;
mod events;
mod files;
mod methods;
mod model;
fn docs(bytes: &[u8]) -> String {
    // Untrusted ABI documentation is plain text. Keep paragraph breaks but
    // prevent injected doc tests, HTML elements, intra-doc links and attributes.
    let text = String::from_utf8_lossy(bytes);
    text.trim()
        .lines()
        .map(|line| {
            let escaped = line
                .trim()
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('[', "&#91;")
                .replace(']', "&#93;")
                .replace('`', "&#96;")
                .replace('~', "&#126;")
                .replace('\r', " ")
                .replace('\0', "");
            format!("#[doc={escaped:?}]")
        })
        .collect()
}
fn validate_dispatch(spec: &Spec) -> Result<()> {
    for f in spec.functions() {
        for ty in f.inputs.iter().map(|p| &p.type_).chain(&f.outputs) {
            spec.codec(ty).map_err(|e| CBG_002.caused_by(e))?;
        }
    }
    stellar_colibri::contract::ContractEventRegistry::new(spec, Default::default())
        .map(drop)
        .map_err(|e| CBG_002.caused_by(e))
}
/// Render a client as an embeddable Rust module or as a standalone Cargo crate.
/// Calling this function never writes files or performs network requests.
pub fn generate_bindings(
    spec: &Spec,
    options: &GenerateBindingsOptions,
) -> Result<GeneratedBindings> {
    options.validate()?;
    let entries = spec.to_base64().map_err(|e| CBG_002.caused_by(e))?;
    let methods = method_bindings(spec)?;
    let mut plan = GeneratedBindings::default();
    let model = Types::new(spec, &mut plan.warnings)?;
    for binding in methods.iter().filter(|m| m.collision) {
        plan.warnings.push(format!(
            "Method {} uses {} to avoid a naming collision.",
            binding.name, binding.method
        ));
    }
    let declarations = custom::render(&model)?;
    let method_code = methods::render(spec, &model, &methods)?;
    let events = events::render(spec, &model, &mut plan.warnings)?;
    validate_dispatch(spec)?;
    let client = &options.client_name;
    let mut modules = BTreeMap::from([
        ("types", declarations),
        ("methods", method_code.args),
        ("events", events),
        ("client", methods::client(client, &method_code.client)),
        (
            "constants",
            files::constants(spec, &entries, &methods, options.provenance.as_ref()),
        ),
    ]);
    if options.include_colibri {
        modules.insert("colibri", "pub use ::stellar_colibri::*;".into());
    }
    files::finish(&mut plan, options, modules).map(|()| plan)
}
