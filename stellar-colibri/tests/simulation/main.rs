#[path = "../support/mod.rs"]
mod support;
use serde_json::{Value, json};
use stellar_colibri::{
    Assembly, Spec, TransactionBuilder,
    error::codes::*,
    plugins::*,
    processes::*,
    values::{self, Parsed},
    wire,
    xdr::*,
};
use support::Rpc;
fn id(n: u8) -> ContractId {
    ContractId(Hash([n; 32]))
}
fn diagnostic(contract_id: Option<ContractId>, topics: Vec<ScVal>, data: ScVal) -> DiagnosticEvent {
    DiagnosticEvent {
        in_successful_contract_call: false,
        event: ContractEvent {
            contract_id,
            type_: ContractEventType::Diagnostic,
            body: ContractEventBody::V0(ContractEventV0 {
                topics: topics.try_into().unwrap(),
                data,
            }),
            ext: ExtensionPoint::V0,
        },
    }
}
fn sym(s: &str) -> ScVal {
    values::symbol(s).unwrap()
}
fn root() -> DiagnosticEvent {
    diagnostic(
        None,
        vec![sym("fn_call"), values::bytes([1; 32]).unwrap(), sym("run")],
        ScVal::Void,
    )
}
fn error(n: u8, code: u32) -> DiagnosticEvent {
    diagnostic(
        Some(id(n)),
        vec![sym("error"), ScVal::Error(ScError::Contract(code))],
        ScVal::U32(code),
    )
}
fn failed() -> FailedSimulation {
    FailedSimulation::from_events(
        "Error(Contract, #265)",
        &[root(), error(2, 1), error(1, 265)],
    )
}
fn text<T: WriteXdr>(v: &T) -> String {
    wire::base64(v).unwrap()
}
fn auth(delegated: bool) -> SorobanAuthorizationEntry {
    let top = SorobanAddressCredentials {
        address: ScAddress::Contract(id(1)),
        signature: ScVal::Void,
        ..Default::default()
    };
    SorobanAuthorizationEntry {
        credentials: if delegated {
            SorobanCredentials::AddressWithDelegates(SorobanAddressCredentialsWithDelegates {
                address_credentials: top,
                delegates: Default::default(),
            })
        } else {
            SorobanCredentials::AddressV2(top)
        },
        ..Default::default()
    }
}
fn op(entries: Vec<SorobanAuthorizationEntry>) -> Operation {
    Operation {
        source_account: None,
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            auth: entries.try_into().unwrap(),
            ..Default::default()
        }),
    }
}
fn tx() -> TransactionEnvelope {
    TransactionBuilder::new(AccountId::default())
        .operation(op(vec![]))
        .sequence(7)
        .build()
        .unwrap()
}
fn data() -> SorobanTransactionData {
    SorobanTransactionData {
        resource_fee: 300,
        ..Default::default()
    }
}
fn success() -> Value {
    json!({"latestLedger":55,"transactionData":text(&data()),"minResourceFee":"300","results":[{"auth":[text(&auth(false))],"xdr":text(&ScVal::U32(7))}]})
}
mod acknowledgement;
mod diagnostics;
mod failure;
mod matcher;
mod outcome;
mod send;
mod simulate;
