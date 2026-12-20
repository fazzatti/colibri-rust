use colibri_examples::ExampleResult;
use stellar_colibri::{Spec, standards::SEP41};

fn main() -> ExampleResult {
    // Extract the ABI of the very same token used by the claims lesson.
    let wasm = include_bytes!("../sep41-token/contract/token.wasm");
    let spec = Spec::from_wasm(wasm)?;

    // Check required functions, argument names, parameter types and return types against a versioned catalog.
    let standard = SEP41.latest();
    let report = spec.analyze_interface(standard);
    println!("Bundled SEP-41 version {}", standard.version);
    println!("Matches the interface {}", report.matches);
    println!("Missing functions {:?}", report.missing_functions);
    println!("Incompatible functions {:?}", report.incompatible_functions);

    // A token can expose additional functions alongside the standard methods.
    println!("Additional functions {:?}", report.additional_functions);
    Ok(())
}
