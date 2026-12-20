use super::*;
use crate::{
    rpc,
    wire::{self, XdrInput},
};
use serde_json::Value;

/// Successful RPC response with protocol values decoded and the raw result retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransactionResponse {
    /// Confirmed envelope, including signatures.
    pub envelope_xdr: TransactionEnvelope,
    /// Outer transaction result, including the actual fee.
    pub result_xdr: TransactionResult,
    /// Ledger metadata with state changes and any Soroban return value.
    pub result_meta_xdr: TransactionMeta,
    /// Host diagnostics supplied with the response.
    pub diagnostic_events: Vec<DiagnosticEvent>,
    /// Contract events grouped by operation.
    pub contract_events: Vec<Vec<ContractEvent>>,
    /// Transaction-level events outside individual operations.
    pub transaction_events: Vec<TransactionEvent>,
    /// Server response before typed decoding.
    pub raw: Value,
}

/// Confirmed successful transaction together with the evidence returned by RPC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submission {
    /// Hexadecimal transaction hash.
    pub hash: String,
    /// Ledger in which the envelope was included.
    pub ledger: u32,
    /// Reported creation time in Unix seconds.
    pub created_at: u64,
    /// Soroban return value if present in the confirmed metadata.
    pub return_value: Option<ScVal>,
    /// Original and decoded RPC result.
    pub response: TransactionResponse,
}
#[derive(serde::Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Events {
    contract_events_xdr: Option<Vec<Vec<String>>>,
    transaction_events_xdr: Option<Vec<String>>,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    ledger: u32,
    #[serde(deserialize_with = "rpc::timestamp")]
    created_at: u64,
    envelope_xdr: String,
    result_xdr: String,
    result_meta_xdr: String,
    diagnostic_events_xdr: Option<Vec<String>>,
    events: Option<Events>,
}
fn many<T: ReadXdr>(encoded: Vec<String>) -> Result<Vec<T>> {
    encoded.into_iter().map(wire::from_base64).collect()
}
fn parse_response(info: Info, raw: Value) -> Result<TransactionResponse> {
    let events = info.events.unwrap_or_default();
    Ok(TransactionResponse {
        envelope_xdr: wire::from_base64(info.envelope_xdr)?,
        result_xdr: wire::from_base64(info.result_xdr)?,
        result_meta_xdr: wire::from_base64(info.result_meta_xdr)?,
        diagnostic_events: many(info.diagnostic_events_xdr.unwrap_or_default())?,
        contract_events: events
            .contract_events_xdr
            .unwrap_or_default()
            .into_iter()
            .map(many)
            .collect::<Result<_>>()?,
        transaction_events: many(events.transaction_events_xdr.unwrap_or_default())?,
        raw,
    })
}
fn value_v4(meta: &TransactionMeta) -> Option<&ScVal> {
    if let TransactionMeta::V4(m) = meta {
        return m
            .soroban_meta
            .as_ref()
            .and_then(|s| s.return_value.as_ref());
    }
    None
}
fn wasm_hash(meta: &TransactionMeta) -> Result<String> {
    match value_v4(meta) {
        Some(ScVal::Bytes(bytes)) => Ok(hex::encode(bytes.0.as_slice())),
        _ => Err(HLP_GTR_04.failure()),
    }
}
fn contract_id(meta: &TransactionMeta) -> Result<ContractId> {
    match value_v4(meta) {
        Some(ScVal::Address(ScAddress::Contract(id))) => Ok(id.clone()),
        Some(ScVal::Address(address)) => {
            Err(HLP_GTR_03.data(json!({"contractId":address.to_string()})))
        }
        _ => Err(HLP_GTR_05.failure()),
    }
}
/// Extract the hexadecimal Wasm hash from upload transaction metadata.
pub fn get_wasm_hash_from_meta(input: XdrInput<'_, TransactionMeta>) -> Result<String> {
    input
        .resolve()
        .map_err(|e| HLP_GTR_01.caused_by(e))
        .and_then(|meta| wasm_hash(&meta))
}
/// Extract the new contract address from deployment transaction metadata.
pub fn get_contract_id_from_meta(input: XdrInput<'_, TransactionMeta>) -> Result<ContractId> {
    input
        .resolve()
        .map_err(|e| HLP_GTR_02.caused_by(e))
        .and_then(|meta| contract_id(&meta))
}
impl Submission {
    /// Decode a successful getTransaction result, retaining the raw JSON for replay.
    pub fn from_rpc(hash: &str, raw: Value) -> Result<Self> {
        let info: Info = rpc::decode(raw.clone())?;
        let (ledger, created_at) = (info.ledger, info.created_at);
        let response = parse_response(info, raw)?;
        let return_value = match &response.result_meta_xdr {
            TransactionMeta::V3(m) => m.soroban_meta.as_ref().map(|s| s.return_value.clone()),
            meta => value_v4(meta).cloned(),
        };
        Ok(Self {
            hash: hash.to_owned(),
            ledger,
            created_at,
            return_value,
            response,
        })
    }
    /// Read the returned code hash after a Wasm upload.
    pub fn wasm_hash(&self) -> Result<String> {
        wasm_hash(&self.response.result_meta_xdr)
    }
    /// Read the returned contract ID after a deployment.
    pub fn contract_id(&self) -> Result<ContractId> {
        contract_id(&self.response.result_meta_xdr)
    }
    /// Check each classic operation and keep the original receipt on success.
    pub fn classic_outcome(self) -> Result<ClassicOutcome> {
        parse_classic_transaction_outcome(self)
    }
}
/// Successful native operation and its typed result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassicOperationOutcome {
    /// Zero-based index in the transaction.
    pub index: usize,
    /// Type of operation that produced the result.
    pub operation: OperationType,
    /// Full XDR result including operation-specific fields.
    pub result: OperationResultTr,
}
/// Confirmed native transaction with each successful operation decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassicOutcome {
    /// Receipt, including the outer envelope for a fee bump.
    pub submission: Submission,
    /// Actual total fee charged to the payer in stroops.
    pub fee_charged: i64,
    /// Successful results in original operation order.
    pub operations: Vec<ClassicOperationOutcome>,
}
fn successful_operations(result: &TransactionResultResult) -> Result<&[OperationResult]> {
    match result {
        TransactionResultResult::TxSuccess(ops) => Ok(ops),
        TransactionResultResult::TxFeeBumpInnerSuccess(pair) => match &pair.result.result {
            InnerTransactionResultResult::TxSuccess(ops) => Ok(ops),
            inner => {
                Err(PCTO_002.data(json!({"innerTransactionResult":tx::camel_case(inner.name())})))
            }
        },
        _ => Err(PCTO_001.data(json!({"transactionResult":tx::camel_case(result.name())}))),
    }
}
fn parse_operation((index, op): (usize, &OperationResult)) -> Result<ClassicOperationOutcome> {
    let OperationResult::OpInner(tr) = op else {
        return Err(
            PCTO_003.data(json!({"index":index,"operationResult":tx::camel_case(op.name())}))
        );
    };
    if tx::operation_result_name(tr) != "Success" {
        return Err(PCTO_005.data(json!({"index":index,"operation":tx::camel_case(tr.name()),"result":tx::operation_code(tr)})));
    }
    Ok(ClassicOperationOutcome {
        index,
        operation: tr.discriminant(),
        result: tr.clone(),
    })
}
/// Decode classic results through either an ordinary or fee-bump envelope.
pub fn parse_classic_transaction_outcome(submission: Submission) -> Result<ClassicOutcome> {
    let result = &submission.response.result_xdr;
    let fee_charged = result.fee_charged;
    let operations = successful_operations(&result.result)?
        .iter()
        .enumerate()
        .map(parse_operation)
        .collect::<Result<_>>()?;
    Ok(ClassicOutcome {
        submission,
        fee_charged,
        operations,
    })
}
