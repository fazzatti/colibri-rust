use serde_json::{Value, json};
use std::{fs, sync::Arc};
use stellar_colibri::{ColibriError, Result, error::codes::*};
use stellar_colibri_testkit::recorder::*;
fn oracle() -> Value {
    serde_json::from_str(include_str!("recorder.json")).unwrap()
}
fn read_report() -> RecorderReport {
    serde_json::from_value(oracle()["report"].take()).unwrap()
}
fn row(name: &str) -> EvidenceRecord {
    EvidenceRecord::new(
        RecordKind::Test,
        name,
        Attribution {
            file: "tests.rs".into(),
            ..Default::default()
        },
    )
}
fn configured() -> RecorderOptions {
    RecorderOptions {
        capture: CaptureLevel::Trace,
        profiling: ProfilingOptions {
            timings: true,
            resources: true,
            fees: true,
        },
        events: Detail::Full,
        authorization: AuthorizationOptions {
            level: Detail::Full,
            signatures: false,
        },
        ..Default::default()
    }
}
fn plugin_failure() -> ColibriError {
    GEN_000.error("observer unavailable")
}
mod evidence;
mod report;
mod runtime;
#[path = "../../../stellar-colibri/tests/support/mod.rs"]
mod support;
fn detailed() -> TestRecorder {
    TestRecorder::new(configured()).unwrap()
}
fn encoded<T: stellar_colibri::xdr::WriteXdr>(value: &T) -> String {
    stellar_colibri::wire::base64(value).unwrap()
}
fn simulation() -> Value {
    use stellar_colibri::xdr::{ScVal, SorobanResources, SorobanTransactionData};
    let data = SorobanTransactionData {
        resource_fee: 150,
        resources: SorobanResources {
            instructions: 1300,
            disk_read_bytes: 25,
            write_bytes: 83,
            ..Default::default()
        },
        ..Default::default()
    };
    json!({"latestLedger":123,"transactionData":encoded(&data),"minResourceFee":"150","results":[{"xdr":encoded(&ScVal::U32(9)),"auth":[]}]})
}
fn call() -> stellar_colibri::xdr::Operation {
    use stellar_colibri::xdr::*;
    let invoke = InvokeContractArgs {
        contract_address: ScAddress::Contract(ContractId(Hash([5; 32]))),
        function_name: "balance".try_into().unwrap(),
        ..Default::default()
    };
    Operation {
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            host_function: HostFunction::InvokeContract(invoke),
            ..Default::default()
        }),
        source_account: None,
    }
}
mod artifacts;
mod cli;
mod listener;
mod metadata;
mod profiling;
mod runner;
