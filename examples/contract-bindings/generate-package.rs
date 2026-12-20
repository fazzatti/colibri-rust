use std::{error::Error, path::Path};
use stellar_colibri_bindgen::{
    BindingSource, GenerateBindingsOptions, Output, WriteBindingsOptions, generate_bindings,
    load_binding_source, write_bindings,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // The Wasm contains its own ABI. The generator can work before a deployment exists.
    let lesson = Path::new(env!("CARGO_MANIFEST_DIR"));
    let wasm = lesson.join("contract/counter.wasm");
    let source = load_binding_source(BindingSource::file(&wasm)?).await?;

    // A Cargo package keeps the generated client, values, methods and events together.
    let options = GenerateBindingsOptions {
        client_name: "Counter".into(),
        package_name: Some("example-counter".into()),
        output: Output::Package,
        include_colibri: true,
        ..Default::default()
    };
    let mut plan = generate_bindings(&source.spec, &options)?;
    for warning in &plan.warnings {
        eprintln!("Generator warning {warning}");
    }

    // The example itself belongs to a workspace. Keep the generated package independent.
    let manifest = plan
        .scaffold
        .get_mut("Cargo.toml")
        .ok_or("Expected a package manifest")?;
    manifest.push_str("\n[workspace]\n");

    // Replace only marked generated code on subsequent runs. Cargo.toml and README edits survive.
    let output = WriteBindingsOptions {
        directory: lesson.join("package"),
        force: true,
    };
    let written = write_bindings(&plan, &output)?;
    println!("Package directory {}", output.directory.display());
    println!("Generated files {:?}", written.written);
    println!("Preserved scaffolds {:?}", written.preserved);
    println!("Inspect package/src/lib.rs, then run the values lesson.");
    Ok(())
}
