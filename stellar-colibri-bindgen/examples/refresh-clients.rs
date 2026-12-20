//! Regenerate the reviewed client fixtures with the same public generator used
//! by the CLI. Only writes files carrying the replaceable generator marker.
mod fixtures;
use std::path::Path;
use stellar_colibri_bindgen::{
    GenerateBindingsOptions, Output, Spec, WriteBindingsOptions, generate_bindings, write_bindings,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("verification");
    let check = std::env::args().skip(1).any(|a| a == "--check");
    let mut jobs = Vec::new();
    for (wasm, name, client, include_colibri) in [
        ("bindings_demo_contract", "demo", "Counter", true),
        (
            "protocol_28_compatibility_contract",
            "protocol28",
            "Protocol28",
            true,
        ),
        ("errors_contract", "errors", "Errors", false),
        ("types_harness", "types", "Types", false),
        ("fungible_token_contract", "token", "Token", true),
        ("sep41_token_contract", "sep41", "Sep41Token", true),
    ] {
        let spec = Spec::from_wasm(&std::fs::read(
            root.join("fixtures/contracts").join(format!("{wasm}.wasm")),
        )?)?;
        jobs.push((
            name,
            spec,
            GenerateBindingsOptions {
                client_name: client.to_owned(),
                include_colibri,
                ..Default::default()
            },
        ));
    }
    jobs.push((
        "mixed",
        fixtures::mixed(),
        GenerateBindingsOptions {
            client_name: "LocalSigner".into(),
            ..Default::default()
        },
    ));
    jobs.push((
        "constructor",
        fixtures::constructor(),
        GenerateBindingsOptions {
            client_name: "ObjectClient".into(),
            include_colibri: false,
            output: Output::Package,
            package_name: Some("constructor-only".into()),
            ..Default::default()
        },
    ));
    for (name, spec, options) in jobs {
        let client = &options.client_name;
        let generated = generate_bindings(&spec, &options)?;
        for warning in &generated.warnings {
            eprintln!("{client} · {warning}");
        }
        let directory = root.join("generated").join(name);
        if check {
            for (file, code) in generated.files.iter().chain(&generated.scaffold) {
                if std::fs::read_to_string(directory.join(file))? != *code {
                    return Err(format!("Stale generated {name}/{file}").into());
                }
            }
            println!("Verified {client}");
            continue;
        }
        let output = write_bindings(
            &generated,
            &WriteBindingsOptions {
                directory,
                force: true,
            },
        )?;
        println!("Generated {client} in {} files", output.written.len());
    }
    Ok(())
}
