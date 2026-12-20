#[path = "../support/mod.rs"]
mod support;
use serde_json::{Value, json};
use stellar_colibri::{
    Client, ColibriError, LocalSigner, NetworkConfig, Signers, async_trait,
    convee::{async_step, plugin},
    error::codes::*,
    network::{Endpoints, TESTNET},
    pipelines::{connectors::*, *},
    plugins::*,
    processes::{EnvelopeRequirement, Simulation, Submission},
    resources::{Adjustment::*, ResourceChange::*, TransactionResources},
    steps::{self, *},
    transaction::{self as tx, TransactionFee::*},
    wire,
    xdr::*,
};
use support::{Rpc, meta, pending, submitted, transaction_response};
fn signer() -> LocalSigner {
    LocalSigner::from_seed([7; 32])
}
fn cfg() -> TransactionConfig {
    TransactionConfig::signed_by(&signer()).sequence(31)
}
fn payment() -> Operation {
    Operation {
        source_account: None,
        body: OperationBody::Payment(PaymentOp {
            destination: signer().public_key().into(),
            asset: Asset::Native,
            amount: 125,
        }),
    }
}
fn invoke() -> Operation {
    Operation {
        body: OperationBody::InvokeHostFunction(Default::default()),
        source_account: None,
    }
}
fn tx() -> TransactionEnvelope {
    cfg().operation(invoke()).builder().build().unwrap()
}
fn read() -> ReadFromContractInput {
    ReadFromContractInput::from(invoke())
}
fn text<T: WriteXdr>(v: &T) -> String {
    wire::base64(v).unwrap()
}
fn simulation(fee: i64, auth: &[SorobanAuthorizationEntry]) -> Value {
    let data = SorobanTransactionData {
        resource_fee: fee,
        resources: SorobanResources {
            instructions: 1400,
            ..Default::default()
        },
        ..Default::default()
    };
    json!({"latestLedger":300,"transactionData":text(&data),"minResourceFee":fee.to_string(),"results":[{"xdr":text(&ScVal::U32(50)),"auth":auth.iter().map(text).collect::<Vec<_>>()}]})
}
fn recorded() -> Value {
    simulation(500, &[])
}
fn latest() -> Value {
    json!({"sequence":305})
}
fn invoked() -> Value {
    submitted(&tx(), ScVal::U32(51))
}
fn confirmed() -> Value {
    let tx = cfg().operation(payment()).builder().build().unwrap();
    transaction_response(
        &tx,
        TransactionResultResult::TxSuccess(
            vec![OperationResult::OpInner(OperationResultTr::Payment(
                PaymentResult::Success,
            ))]
            .try_into()
            .unwrap(),
        ),
        meta(None),
    )
}
fn sent(rpc: &Rpc, n: usize) -> TransactionEnvelope {
    wire::from_base64(rpc.params(n)["transaction"].as_str().unwrap()).unwrap()
}
fn padding(n: u64) -> TransactionResources {
    TransactionResources {
        resource_fee: Pad(Amount(n)),
        ..Default::default()
    }
}
fn network() -> NetworkConfig {
    NetworkConfig::custom("net").with_endpoints(Endpoints {
        rpc_url: Some("http://localhost:8000/rpc".into()),
        allow_http: Some(true),
        ..Default::default()
    })
}
mod account;
mod budgets;
mod classic;
#[path = "connectors.rs"]
mod connector_tests;
mod construction;
mod extensions;
mod hooks;
mod invoke;
mod observation;
mod preconditions;
mod read;
mod traces;
