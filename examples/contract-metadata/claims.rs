use colibri_examples::ExampleResult;
use stellar_colibri::spec::ContractMetadata;

fn main() -> ExampleResult {
    // SEP-46 metadata lives in a custom section of the Wasm. It can be read before deployment.
    let wasm = include_bytes!("../sep41-token/contract/token.wasm");
    let metadata = ContractMetadata::from_wasm(wasm)?;
    println!("All metadata {metadata:#?}");

    // SEP-47 gives an author a way to declare a standard. The declaration is independent of the ABI.
    let declarations = metadata.sep_claims();
    println!("Declared SEPs {:?}", declarations.seps);
    println!("Malformed declarations {:?}", declarations.invalid_claims);
    println!("Claims SEP-41 {}", declarations.claims(41)?);
    Ok(())
}
