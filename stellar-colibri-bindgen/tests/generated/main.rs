//! Compile the reviewed modules as consumers of the same public API offered
//! on Cargo. Compare the files with a fresh render in the generator suite.
#[rustfmt::skip]
#[path="../../../verification/generated/demo/mod.rs"]
pub mod demo;
#[rustfmt::skip]
#[path="../../../verification/generated/protocol28/mod.rs"]
pub mod protocol28;
#[rustfmt::skip]
#[path="../../../verification/generated/types/mod.rs"]
pub mod native;
#[rustfmt::skip]
#[path="../../../verification/generated/token/mod.rs"]
pub mod token;
#[rustfmt::skip]
#[path="../../../verification/generated/errors/mod.rs"]
pub mod errors;
#[rustfmt::skip]
#[path="../../../verification/generated/sep41/mod.rs"]
pub mod sep41;
#[path = "../../../stellar-colibri/tests/support/mod.rs"]
mod support;
use serde_json::{Value, json};
use stellar_colibri::{
    Client, ContractSource, LocalSigner, MethodInput, SorobanValue, Spec, Submission, Symbol,
    TransactionConfig,
    contract::ErrorScope,
    error::codes::*,
    plugins::{CONTRACT_ERROR_MATCHER_PLUGIN_ID, ContractErrorMatcher, MatchStrategy},
    values::{self, AbiResult},
    wire,
    xdr::*,
};
use support::{Rpc, pending, submitted};

const DEMO: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/bindings_demo_contract.wasm");
const P28: &[u8] = include_bytes!(
    "../../../verification/fixtures/contracts/protocol_28_compatibility_contract.wasm"
);
fn id() -> ContractId {
    ContractId(Hash([3; 32]))
}
fn client() -> Client {
    Rpc::default().client()
}
fn config() -> TransactionConfig {
    TransactionConfig::signed_by(&LocalSigner::from_seed([1; 32])).sequence(7)
}
fn receipt(val: ScVal) -> Submission {
    Submission::from_rpc("abc", submitted(&TransactionEnvelope::default(), val)).unwrap()
}
fn simulate(val: ScVal) -> Value {
    let data = SorobanTransactionData {
        resource_fee: 500,
        ..Default::default()
    };
    json!({"latestLedger":120,"transactionData":wire::base64(&data).unwrap(),"minResourceFee":"500","results":[{"auth":[],"xdr":wire::base64(&val).unwrap()}]})
}
fn invoke_rpc(val: ScVal) -> Rpc {
    Rpc::new([
        simulate(val.clone()),
        json!({"sequence":121}),
        pending(),
        submitted(&TransactionEnvelope::default(), val),
    ])
}
mod compatibility;
mod counter;
#[rustfmt::skip]#[path="../../../verification/generated/mixed/mod.rs"] pub mod mixed;
#[rustfmt::skip]#[path="../../../verification/generated/constructor/src/lib.rs"] pub mod constructor;
mod consumer;
