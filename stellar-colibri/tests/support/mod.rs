//! Deterministic RPC transcripts and fixture constructors shared by integration suites.
#![allow(dead_code)]
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};
use stellar_colibri::{
    Client, NetworkConfig, Result, RpcClient, async_trait,
    http::{HttpClient, Request, Response, Transport},
    rpc::RpcTransport,
    wire,
    xdr::*,
};
#[derive(Clone, Default)]
pub struct Rpc {
    pub calls: Arc<Mutex<Vec<(String, Value)>>>,
    replies: Arc<Mutex<VecDeque<Result<Value>>>>,
}
impl Rpc {
    pub fn new(replies: impl IntoIterator<Item = Value>) -> Self {
        Self {
            replies: Arc::new(Mutex::new(replies.into_iter().map(Ok).collect())),
            ..Default::default()
        }
    }
    pub fn push(&self, reply: Result<Value>) {
        self.replies.lock().unwrap().push_back(reply);
    }
    pub fn rpc(&self) -> RpcClient {
        RpcClient::with_transport(self.clone())
    }
    pub fn client(&self) -> Client {
        Client::with_clients(
            NetworkConfig::testnet(),
            self.rpc(),
            HttpClient::new().unwrap(),
        )
    }
    pub fn called(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .map(|pair| pair.0.clone())
            .collect()
    }
    pub fn params(&self, index: usize) -> Value {
        self.calls.lock().unwrap()[index].1.clone()
    }
    pub fn remaining(&self) -> usize {
        self.replies.lock().unwrap().len()
    }
}
#[async_trait]
impl RpcTransport for Rpc {
    async fn request(&self, method: &str, params: Value) -> Result<Value> {
        self.calls
            .lock()
            .unwrap()
            .push((method.to_string(), params));
        self.replies
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| panic!("unexpected {method}"))
    }
}

#[derive(Clone, Default)]
pub struct Http {
    pub calls: Arc<Mutex<Vec<Request>>>,
    replies: Arc<Mutex<VecDeque<Result<Response>>>>,
}
impl Http {
    pub fn new(replies: impl IntoIterator<Item = Response>) -> Self {
        Self {
            replies: Arc::new(Mutex::new(replies.into_iter().map(Ok).collect())),
            ..Default::default()
        }
    }
    pub fn push(&self, reply: Result<Response>) {
        self.replies.lock().unwrap().push_back(reply);
    }
    pub fn request(&self, n: usize) -> Request {
        self.calls.lock().unwrap()[n].clone()
    }
    pub fn http(&self) -> HttpClient {
        HttpClient::with_transport(self.clone())
    }
}
#[async_trait]
impl Transport for Http {
    async fn send(&self, req: Request) -> Result<Response> {
        self.calls.lock().unwrap().push(req);
        self.replies
            .lock()
            .unwrap()
            .pop_front()
            .expect("unexpected HTTP request")
    }
}

pub fn raw(data: LedgerEntryData) -> Value {
    json!({"key":wire::base64(&data.to_key()).unwrap(),"xdr":wire::base64(&data).unwrap(),"lastModifiedLedgerSeq":11,"liveUntilLedgerSeq":211})
}
pub fn batch(data: impl IntoIterator<Item = LedgerEntryData>) -> Value {
    json!({"entries":data.into_iter().map(raw).collect::<Vec<Value>>(),"latestLedger":23})
}
pub fn account(id: AccountId, seq: i64) -> LedgerEntryData {
    LedgerEntryData::Account(AccountEntry {
        account_id: id,
        seq_num: SequenceNumber(seq),
        balance: 100_000_000_000,
        thresholds: Thresholds([1, 1, 1, 1]),
        ..Default::default()
    })
}
pub fn contract_data(contract: &ContractId, key: ScVal, val: ScVal) -> LedgerEntryData {
    LedgerEntryData::ContractData(ContractDataEntry {
        contract: ScAddress::Contract(contract.clone()),
        key,
        val,
        durability: ContractDataDurability::Persistent,
        ext: ExtensionPoint::V0,
    })
}
pub fn instance(id: &ContractId, executable: ContractExecutable) -> LedgerEntryData {
    contract_data(
        id,
        ScVal::LedgerKeyContractInstance,
        ScVal::ContractInstance(ScContractInstance {
            executable,
            storage: None,
        }),
    )
}
pub fn code(hash: [u8; 32], bytes: &[u8]) -> LedgerEntryData {
    LedgerEntryData::ContractCode(ContractCodeEntry {
        hash: Hash(hash),
        code: bytes.try_into().unwrap(),
        ..Default::default()
    })
}
pub fn transaction_response(
    envelope: &TransactionEnvelope,
    result: TransactionResultResult,
    meta: TransactionMeta,
) -> Value {
    let result = TransactionResult {
        fee_charged: 125,
        result,
        ext: TransactionResultExt::V0,
    };
    json!({"status":"SUCCESS","ledger":411,"createdAt":1700000000,"applicationOrder":1,
        "envelopeXdr":wire::base64(envelope).unwrap(),"resultXdr":wire::base64(&result).unwrap(),
        "resultMetaXdr":wire::base64(&meta).unwrap()})
}
pub fn meta(value: Option<ScVal>) -> TransactionMeta {
    TransactionMeta::V4(TransactionMetaV4 {
        soroban_meta: Some(SorobanTransactionMetaV2 {
            return_value: value,
            ..Default::default()
        }),
        ..Default::default()
    })
}
pub fn submitted(envelope: &TransactionEnvelope, value: ScVal) -> Value {
    transaction_response(
        envelope,
        TransactionResultResult::TxSuccess(
            vec![OperationResult::OpInner(
                OperationResultTr::InvokeHostFunction(InvokeHostFunctionResult::Success(Hash(
                    [2; 32],
                ))),
            )]
            .try_into()
            .unwrap(),
        ),
        meta(Some(value)),
    )
}
pub fn pending() -> Value {
    json!({"status":"PENDING"})
}
pub fn deep_envelope() -> TransactionEnvelope {
    let mut entry = SorobanAuthorizationEntry::default();
    for _ in 0..50 {
        entry.root_invocation = SorobanAuthorizedInvocation {
            sub_invocations: vec![entry.root_invocation].try_into().unwrap(),
            ..Default::default()
        };
    }
    let mut envelope = TransactionV1Envelope::default();
    envelope.tx.operations = vec![Operation {
        source_account: None,
        body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            auth: vec![entry].try_into().unwrap(),
            ..Default::default()
        }),
    }]
    .try_into()
    .unwrap();
    TransactionEnvelope::Tx(envelope)
}
