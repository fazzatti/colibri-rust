#[path = "../support/mod.rs"]
mod support;
use serde_json::{Value, json};
use stellar_colibri::{
    ErrorCode,
    error::codes::*,
    resources::{Adjustment::*, ResourceChange::*, TransactionResources},
    strkey::{account_id, muxed_account},
    transaction,
    transaction::*,
    values, wire,
    xdr::*,
};
use support::{Rpc, account, batch};
fn id() -> AccountId {
    account_id([1; 32])
}
fn second() -> AccountId {
    account_id([2; 32])
}
fn mux() -> MuxedAccount {
    muxed_account(&id(), 44)
}
fn classic_op() -> Operation {
    Operation {
        source_account: None,
        body: OperationBody::SetOptions(Default::default()),
    }
}
fn classic() -> TransactionBuilder {
    TransactionBuilder::new(id())
        .operation(classic_op())
        .sequence(9)
}
fn invoke_op() -> Operation {
    let args = InvokeContractArgs {
        contract_address: ScAddress::Contract(ContractId(Hash([3; 32]))),
        function_name: values::Symbol::new("read").unwrap().into_inner(),
        args: vec![ScVal::U32(37)].try_into().unwrap(),
    };
    Operation {
        source_account: Some(mux()),
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            host_function: HostFunction::InvokeContract(args),
            auth: Default::default(),
        }),
    }
}
fn call() -> TransactionBuilder {
    TransactionBuilder::new(id())
        .operation(invoke_op())
        .sequence(9007199254740995)
        .memo(Memo::Id(100))
}
fn base() -> TransactionEnvelope {
    call().build_at(0).unwrap()
}
fn data(fee: i64) -> SorobanTransactionData {
    SorobanTransactionData {
        resource_fee: fee,
        resources: SorobanResources {
            instructions: 10001,
            disk_read_bytes: 1025,
            write_bytes: 1616,
            ..Default::default()
        },
        ..Default::default()
    }
}
fn tx(env: &TransactionEnvelope) -> &Transaction {
    let TransactionEnvelope::Tx(v) = env else {
        panic!()
    };
    &v.tx
}
fn v2(env: &TransactionEnvelope) -> &PreconditionsV2 {
    let Preconditions::V2(p) = &tx(env).cond else {
        panic!()
    };
    p
}
fn read(name: &str) -> String {
    let v: Value = serde_json::from_str(include_str!("transactions.json")).unwrap();
    v[name].as_str().unwrap().into()
}
fn fixture(name: &str) -> TransactionEnvelope {
    wire::from_base64(read(name)).unwrap()
}
fn v0() -> TransactionEnvelope {
    TransactionEnvelope::TxV0(TransactionV0Envelope {
        tx: TransactionV0 {
            source_account_ed25519: Uint256([1; 32]),
            fee: 100,
            time_bounds: Some(TimeBounds::default()),
            operations: vec![classic_op()].try_into().unwrap(),
            ..Default::default()
        },
        signatures: vec![DecoratedSignature::default()].try_into().unwrap(),
    })
}
mod assembly;
mod build;
mod bumps;
mod helpers;
