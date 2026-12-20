use std::{fs, path::Path};
use stellar_colibri::{Client, Contract, LocalSigner, TransactionConfig};
use stellar_colibri_verify::*;
pub const V1: &[u8] = include_bytes!("../../../verification/fixtures/build/upgradeable-v1.wasm");
pub const V1_HASH: &str = "5fdf963895895d6f9420b737172087489681eb45725a6bea32b5802a0f17907e";
pub type TestResult<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
pub fn source() -> TestResult<VerificationSource> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.local/build/upgradeable-source.tar.gz");
    let bytes = fs::read(path).map_err(|e| format!("Run make prepare-builds first. {e}"))?;
    assert_eq!(
        sha256_hex(&bytes),
        "4ae551826ad26c15cca4d44f86f25082809c7bbc598209c921fcf18d29ea3672"
    );
    Ok(VerificationSource::archive(
        "upgradeable-source.tar.gz",
        bytes,
    ))
}
pub async fn fund(c: &Client) -> Result<LocalSigner> {
    let signer = LocalSigner::generate_random();
    c.fund(&signer.public_key()).await?;
    Ok(signer)
}
pub fn signed(signer: &LocalSigner) -> TransactionConfig {
    TransactionConfig::signed_by(signer).timeout(120)
}
pub async fn deploy(c: &Client, account: &LocalSigner, bytes: &[u8]) -> Result<Contract> {
    let mut contract = c.wasm(bytes);
    contract.load_spec_from_wasm()?;
    contract.upload_wasm(signed(account)).await?;
    contract.deploy(signed(account), Default::default()).await?;
    Ok(contract)
}
pub fn rpc_url(c: &Client) -> VerificationNetwork {
    let endpoints = c.network().endpoints();
    VerificationNetwork::RpcUrl {
        rpc_url: endpoints.rpc_url.clone().unwrap(),
        network_passphrase: c.passphrase().into(),
        allow_http: endpoints.allow_http.unwrap_or_default(),
    }
}
pub fn verifier(network: VerificationNetwork) -> Result<ContractBuildVerifier> {
    ContractBuildVerifier::new(ContractBuildVerifierOptions {
        network: Some(network),
        allow_build_network: true,
        docker: DockerBuildRunnerConfig {
            pull: if std::env::var_os("COLIBRI_VERIFIER_CACHED").is_some() {
                PullPolicy::Cached
            } else {
                PullPolicy::Always
            },
            ..Default::default()
        },
        ..Default::default()
    })
}
