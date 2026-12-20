use colibri_examples::ExampleResult;
use std::{env, process::ExitCode};
use stellar_colibri::{Client, ContractId, NetworkConfig, standards::SEP41};

const USAGE: &str = "Usage: cargo run --locked --bin inspect -- <mainnet|testnet> <CONTRACT_ID>";

#[tokio::main]
async fn main() -> ExitCode {
    // Validate both arguments before opening a network connection.
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args == ["--help"] {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let [name, address] = args.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let network = match name.as_str() {
        "testnet" => NetworkConfig::testnet(),
        "mainnet" => NetworkConfig::mainnet(),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let Ok(id) = address.parse::<ContractId>() else {
        eprintln!("Expected a valid C-prefixed Stellar contract ID.");
        return ExitCode::from(2);
    };

    // A successful inspection can report an interface mismatch. Failure to load code has a separate exit status.
    println!("Network {name}, contract {id}");
    match inspect(network, id).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("No verdict. Could not complete inspection. {error}");
            ExitCode::FAILURE
        }
    }
}

async fn inspect(network: NetworkConfig, id: ContractId) -> ExampleResult {
    // This is read-only. Resolve the contract instance and load the matching executable before inspecting it.
    println!(
        "Reading from {}",
        network.rpc_url().ok_or("Missing RPC URL")?
    );
    let client = Client::new(network)?;
    let mut contract = client.contract(id);
    contract.load_spec_from_network().await?;
    let snapshot = contract.loaded_snapshot().ok_or("No executable snapshot")?;
    println!("Wasm SHA-256 {}", hex::encode(snapshot.wasm_hash.0));
    println!("Wasm bytes {}", contract.wasm()?.len());
    println!("Code observed at ledger {}", snapshot.observed_at_ledger);

    // First ask what the author declared in the contract's metadata.
    let claims = contract.sep_claims()?;
    println!("Declares SEP-41 {}", contract.claims_sep(41)?);
    println!("Declared SEPs {:?}", claims.seps);
    println!("Malformed declarations {:?}", claims.invalid_claims);

    // Independently compare the loaded ABI with each bundled version.
    for standard in SEP41.versions() {
        let compatible = contract.matches_interface(standard)?;
        println!("SEP-41 {} strict match {compatible}", standard.version);
    }

    // Report precise differences for the latest version, including argument names.
    let latest = SEP41.latest();
    let report = contract.analyze_interface(latest)?;
    println!("Interface details for SEP-41 {}", latest.version);
    println!("{}", serde_json::to_string_pretty(&report)?);
    println!("Runtime authorization, accounting and event emission require separate verification.");
    Ok(())
}
