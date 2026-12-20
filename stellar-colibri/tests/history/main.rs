#[path = "../support/mod.rs"]
mod support;
use serde_json::{Value, json};
use std::sync::LazyLock;
use stellar_colibri::{
    ErrorCode, Ledger, LedgerOperation, LedgerTransaction, LocalSigner, TransactionBuilder,
    error::codes::*,
    hash, ledger_parser as parser,
    network::{MAINNET, TESTNET},
    signer::transaction_hash,
    transaction as tx, wire,
    xdr::*,
};
const V0: &str = include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v0_30000000.json");
const V1: &str = include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v1_55000000.json");
const V2: &str = include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v2_60661500.json");
const FOLLOWING: &str =
    include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v2_60661501.json");
const MUXED: &str = include_str!("../../../verification/fixtures/ledgers/xdr_lcm-v2_60044284.json");
const EMPTY: &[u8] = include_bytes!("../../../verification/fixtures/ledgers/cap83.record");
fn entry(text: &str) -> parser::RpcLedgerEntry {
    serde_json::from_str(text).unwrap()
}
fn mainnet(text: &str) -> Ledger {
    Ledger::from_entry(entry(text), Some(MAINNET)).unwrap()
}
static A: LazyLock<Ledger> = LazyLock::new(|| mainnet(V0));
static B: LazyLock<Ledger> = LazyLock::new(|| mainnet(V1));
static C: LazyLock<Ledger> = LazyLock::new(|| mainnet(V2));
static D: LazyLock<Ledger> = LazyLock::new(|| mainnet(FOLLOWING));
static E: LazyLock<Ledger> = LazyLock::new(|| mainnet(MUXED));
static EXPECTED: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("history.json")).unwrap());
fn first() -> LedgerTransaction<'static> {
    A.get_transaction(0).unwrap().unwrap()
}
fn operation(body: OperationBody) -> Operation {
    Operation {
        body,
        source_account: None,
    }
}
fn user() -> AccountId {
    LocalSigner::from_seed([3; 32]).public_key()
}
fn payer() -> AccountId {
    LocalSigner::from_seed([4; 32]).public_key()
}
fn envelope() -> TransactionEnvelope {
    TransactionBuilder::new(user())
        .sequence(40)
        .operation(operation(OperationBody::Inflation))
        .build()
        .unwrap()
}
fn detached() -> TransactionResultMeta {
    TransactionResultMeta {
        result: TransactionResultPair {
            transaction_hash: Hash([1; 32]),
            result: TransactionResult {
                fee_charged: 333,
                result: TransactionResultResult::TxSuccess(Default::default()),
                ..Default::default()
            },
        },
        ..Default::default()
    }
}
mod codes;
mod ledger;
mod operations;
mod transactions;
