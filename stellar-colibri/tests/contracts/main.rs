#[path = "../support/mod.rs"]
mod support;
use serde_json::{Value, json};
use stellar_colibri::{
    Client, ColibriError, Contract, LocalSigner, NetworkConfig, Spec, Submission,
    TransactionConfig, contract::*, error::codes::*, hash, ledger::keys, plugins::*,
    transaction as tx, values, wire, xdr::*,
};
use support::{Rpc, batch, code, instance, pending, submitted};
const HARNESS: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/types_harness.wasm");
const ERRORS: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/errors_contract.wasm");
const TOKEN: &[u8] =
    include_bytes!("../../../verification/fixtures/contracts/fungible_token_contract.wasm");
fn id() -> ContractId {
    ContractId(Hash([3; 32]))
}
fn client() -> Client {
    Rpc::default().client()
}
fn signer() -> LocalSigner {
    LocalSigner::from_seed([1; 32])
}
fn config() -> TransactionConfig {
    TransactionConfig::signed_by(&signer()).sequence(7)
}
fn spec() -> Spec {
    Spec::from_wasm(HARNESS).unwrap()
}
fn bound() -> Contract {
    client().contract(id()).with_spec(spec())
}
fn reference() -> ContractExecutableExternalRef {
    keys::external_reference(&id().to_string(), b"v1").unwrap()
}
fn asset_hash() -> Hash {
    Hash(hash(HARNESS))
}
fn raw(value: ScVal) -> Value {
    submitted(&TransactionEnvelope::default(), value)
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
        raw(val),
    ])
}
fn response(val: ScVal) -> Submission {
    Submission::from_rpc("abc", raw(val)).unwrap()
}
fn envelope(rpc: &Rpc, index: usize) -> TransactionEnvelope {
    wire::from_base64(rpc.params(index)["transaction"].as_str().unwrap()).unwrap()
}
fn host(op: &Operation) -> &HostFunction {
    let OperationBody::InvokeHostFunction(call) = &op.body else {
        panic!()
    };
    &call.host_function
}
fn constructor() -> Value {
    json!({"recipient":signer().public_key().to_string(),"owner":signer().public_key().to_string()})
}
fn reference_data(hash: Hash) -> Value {
    batch([support::contract_data(
        &id(),
        ScVal::ExecutableTag(reference().tag),
        values::bytes(hash.0).unwrap(),
    )])
}
fn direct(hash: Hash) -> Value {
    batch([instance(&id(), ContractExecutable::Wasm(hash))])
}
fn stored(bytes: &[u8]) -> Value {
    batch([code(hash(bytes), bytes)])
}
mod calls;
mod deploy;
mod initialization;
mod interfaces;
mod load;
mod methods;
#[path = "../support/schemas.rs"]
mod schemas;
