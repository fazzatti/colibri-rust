use colibri_examples::{ExampleResult, funded_account, network};
use colibri_examples_build_verification::{Elapsed, Progress, docker, output};
use std::sync::Arc;
use stellar_colibri::{Client, TransactionConfig, TransactionFee, http::Request};
use stellar_colibri_verify::{
    BuildVerificationLimits, ContractBuildVerificationInput, ContractBuildVerifier,
    ContractBuildVerifierOptions, VerificationSource, VerificationStatus, VerificationTarget,
    sha256_hex, write_verification_evidence,
};

#[tokio::main]
async fn main() -> ExampleResult {
    // Download the contract and matching source archive from the same immutable revision.
    let client = Client::new(network()?)?;
    let revision = "0b8225d3bcd8925f762b915fa5dc7a9d78572365";
    let base = format!(
        "https://raw.githubusercontent.com/fazzatti/colibri/{revision}/_internal/build-verification/fixtures"
    );
    let (wasm, archive) = if std::env::args().any(|arg| arg == "--prepared") {
        // The repository verification suite provisions these exact bytes too.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        println!("Reading the preverified local fixture…");
        (
            std::fs::read(root.join("verification/fixtures/build/upgradeable-v1.wasm"))?,
            std::fs::read(root.join(".local/build/upgradeable-source.tar.gz"))?,
        )
    } else {
        println!("Fetching the pinned SEP-58 fixture…");
        let wasm = client
            .http()
            .send(Request::get(format!("{base}/upgradeable-v1.wasm").parse()?))
            .await?
            .require_success()?
            .body;
        println!("Fetching the pinned 17 MiB source archive…");
        let mut request = Request::get(format!("{base}/upgradeable-source.tar.gz").parse()?);
        request.timeout = std::time::Duration::from_secs(180);
        let archive = client.http().send(request).await?.require_success()?.body;
        (wasm, archive)
    };

    // Validate both downloads before submitting transactions or running their build.
    assert_eq!(
        sha256_hex(&wasm),
        "5fdf963895895d6f9420b737172087489681eb45725a6bea32b5802a0f17907e"
    );
    assert_eq!(
        sha256_hex(&archive),
        "4ae551826ad26c15cca4d44f86f25082809c7bbc598209c921fcf18d29ea3672"
    );

    // Deploy a fresh instance. Its contract ID becomes the target for the verifier.
    let deployer = funded_account(&client).await?;
    let config = TransactionConfig::signed_by(&deployer)
        .fee(TransactionFee::Base(100))
        .timeout(120);
    let mut contract = client.wasm(&wasm);
    contract.load_spec_from_wasm()?;
    println!("Uploading and deploying the fixture…");
    contract.upload_wasm(config.clone()).await?;
    contract.deploy(config, Default::default()).await?;
    println!("Deployed {}", contract.id()?);

    // Strict mode reads the recipe from the Wasm fetched through RPC for this instance.
    let target = VerificationTarget::contract(contract.id()?.clone());
    let source = VerificationSource::archive("upgradeable-source.tar.gz", archive);
    let input = ContractBuildVerificationInput::strict(target).with_source(source);
    let verifier = ContractBuildVerifier::new(ContractBuildVerifierOptions {
        network: Some(client.network().clone().into()),
        allow_build_network: true,
        limits: BuildVerificationLimits {
            timeout_ms: 600_000,
            ..Default::default()
        },
        docker: docker(),
        logger: Some(Arc::new(Progress)),
        ..Default::default()
    })?;
    println!("Resolving the on-chain recipe and rebuilding it in Docker…");
    let _elapsed = Elapsed::start();
    let result = verifier.verify(input).await?;

    // Record the result, then require byte-for-byte reproduction.
    let file = output()?.join("sep58-evidence.json");
    write_verification_evidence(&file, &result).await?;
    println!("Strict SEP-58 comparison {:?}", result.status());
    println!("Evidence saved to {}", file.display());
    if result.status() != VerificationStatus::Verified {
        return Err("Expected an exact reproduction of the pinned fixture".into());
    }
    Ok(())
}
