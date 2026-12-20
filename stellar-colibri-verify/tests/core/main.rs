use ContractMetadataEntry as Meta;
use async_trait::async_trait;
use serde_json::{Value, json};
use std::sync::Arc;
use stellar_colibri::{
    ledger::keys,
    wire,
    xdr::{ContractId, Hash, ScMetaEntry, ScMetaV0},
};
use stellar_colibri_verify::{codes::*, *};
const WASM: &[u8] = include_bytes!("../../../verification/fixtures/build/upgradeable-v1.wasm");
const V2: &[u8] = include_bytes!("../../../verification/fixtures/build/upgradeable-v2.wasm");
const HELLO: &[u8] =
    include_bytes!("../../../verification/fixtures/build/public-source-hello-world.wasm");
fn reference() -> Value {
    serde_json::from_str(include_str!("build.json")).unwrap()
}
fn image() -> String {
    format!("docker.io/stellar/stellar-cli@sha256:{}", "a".repeat(64))
}
fn recipe() -> Vec<Meta> {
    vec![
        Meta::new("bldimg", image()),
        Meta::new("source_sha256", "0".repeat(64)),
    ]
}
fn oob() -> OutOfBandBuildRecipe {
    OutOfBandBuildRecipe {
        image: image(),
        ..Default::default()
    }
}
fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| v.to_string()).collect()
}
fn command() -> Vec<String> {
    args(&["contract", "build"])
}
fn input() -> ContractBuildVerificationInput {
    ContractBuildVerificationInput::strict(VerificationTarget::wasm(WASM))
}
fn evidence() -> ContractBuildVerificationEvidence {
    create_verification_evidence(
        ContractBuildVerificationMode::StrictSep58,
        "2031-01-01T00:00:00Z",
    )
}
fn official() -> ContainerImageDetails {
    let parsed = parse_container_image_reference(&image()).unwrap();
    ContainerImageDetails {
        reference: image(),
        registry: parsed.registry,
        repository: parsed.repository,
        requested_digest: parsed.digest.clone(),
        manifest_digest: parsed.digest,
        architecture: Some("amd64".into()),
        os: Some("linux".into()),
        entrypoint: Some(args(&["stellar"])),
        working_directory: Some("/source".into()),
        ..Default::default()
    }
}
mod evidence;
mod input;
mod metadata;
mod policy;
mod recipe;
mod transport_policy;
