use colibri_examples::ExampleResult;
use std::{fs, path::Path};
use stellar_colibri::{Identicon, IdenticonOptions, LocalSigner};

fn main() -> ExampleResult {
    // The same address produces the same pattern. Always verify the address itself before sending funds.
    let account = LocalSigner::generate_random().public_key();
    let icon = Identicon::new(&account.to_string())?;
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("identicon/.output");
    fs::create_dir_all(&output)?;

    // SVG keeps the geometry scalable. PNG gives applications a fixed-size image.
    let svg = output.join("account.svg");
    let png = output.join("account.png");
    let settings = IdenticonOptions {
        size: 224,
        ..Default::default()
    };
    fs::write(&svg, icon.to_svg(&IdenticonOptions::default())?)?;
    fs::write(&png, icon.to_png(&settings)?)?;

    // The files contain the public pattern only.
    println!("Account {account}");
    println!("SVG {}", svg.display());
    println!("PNG {}", png.display());
    Ok(())
}
