use std::{fs, path::Path};
use stellar_colibri::{ContractId, Spec, hash, xdr::*};
use stellar_colibri_bindgen::*;
#[path = "../../../stellar-colibri/tests/support/mod.rs"]
mod support;
use support::{Rpc, batch, code, instance};

const DEMO: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/bindings_demo_contract.wasm");
fn demo() -> Spec {
    Spec::from_wasm(DEMO).unwrap()
}
fn id() -> ContractId {
    ContractId(Hash([7; 32]))
}
fn wasm_hash() -> Hash {
    Hash(hash(DEMO))
}
mod output;
mod source;
fn function(name: &str) -> ScSpecEntry {
    ScSpecEntry::FunctionV0(ScSpecFunctionV0 {
        name: name.try_into().unwrap(),
        ..Default::default()
    })
}
fn method(
    name: &str,
    inputs: Vec<(&str, ScSpecTypeDef)>,
    output: Option<ScSpecTypeDef>,
) -> ScSpecEntry {
    ScSpecEntry::FunctionV0(ScSpecFunctionV0 {
        name: name.try_into().unwrap(),
        inputs: inputs
            .into_iter()
            .map(|(n, type_)| ScSpecFunctionInputV0 {
                name: n.try_into().unwrap(),
                type_,
                ..Default::default()
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap(),
        outputs: output.into_iter().collect::<Vec<_>>().try_into().unwrap(),
        ..Default::default()
    })
}
fn package() -> GenerateBindingsOptions {
    GenerateBindingsOptions {
        client_name: "Counter".into(),
        output: Output::Package,
        package_name: Some("counter-client".into()),
        ..Default::default()
    }
}
mod model;
mod naming;
mod render;
