use crate::{
    LedgerEntries, NetworkConfig, Result, RpcClient, TransactionPlugin, async_trait,
    error::codes::*, ledger::keys, pipelines::PipelineContext, steps::SendTransactionInput,
    transaction as tx, wire, xdr::*,
};
use serde_json::json;
use std::collections::BTreeSet;
/// Stable ID of the memo-requirement hook.
pub const SEP29_PLUGIN_ID: &str = "Sep29Plugin";
/// Stage at which destination settings are checked.
pub const SEP29_PLUGIN_TARGET: &str = crate::steps::SEND_TRANSACTION_STEP_ID;
/// SEP-29 account data field for requiring a memo.
pub const SEP29_MEMO_REQUIRED_DATA_NAME: &str = "config.memo_required";

/// Base account and the first operation that targets it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoDestination {
    /// Non-muxed payment or merge destination.
    pub destination: AccountId,
    /// Zero-based position of the qualifying operation.
    pub operation_index: usize,
}
fn destination(op: &OperationBody) -> Option<&MuxedAccount> {
    match op {
        OperationBody::Payment(v) => Some(&v.destination),
        OperationBody::PathPaymentStrictSend(v) => Some(&v.destination),
        OperationBody::PathPaymentStrictReceive(v) => Some(&v.destination),
        OperationBody::AccountMerge(v) => Some(v),
        _ => None,
    }
}
/// Preserve the first operation index per G address, skipping M destinations.
pub fn memo_destinations(transaction: &TransactionEnvelope) -> Vec<MemoDestination> {
    let mut seen = BTreeSet::new();
    tx::operations(transaction)
        .iter()
        .enumerate()
        .filter_map(|(operation_index, op)| {
            let target = destination(&op.body)?;
            if matches!(target, MuxedAccount::MuxedEd25519(_)) {
                return None;
            }
            let destination = target.clone().account_id();
            seen.insert(destination.clone()).then_some(MemoDestination {
                destination,
                operation_index,
            })
        })
        .collect()
}
/// Borrow the memo from an ordinary transaction or the inner transaction of a fee bump.
pub fn transaction_memo(transaction: &TransactionEnvelope) -> &Memo {
    match transaction {
        TransactionEnvelope::TxV0(e) => &e.tx.memo,
        TransactionEnvelope::Tx(e) => &e.tx.memo,
        TransactionEnvelope::TxFeeBump(e) => &tx::inner(e).tx.memo,
    }
}
enum Reader<'a> {
    Rpc(&'a RpcClient),
    Network(&'a NetworkConfig),
}
impl Reader<'_> {
    fn open(self) -> Result<LedgerEntries> {
        match self {
            Self::Rpc(r) => Ok(LedgerEntries::from_rpc(r.clone())),
            Self::Network(n) => LedgerEntries::new(n).map_err(|e| PLG_SEP29_002.caused_by(e)),
        }
    }
}
async fn check(transaction: &TransactionEnvelope, reader: Reader<'_>) -> Result<()> {
    if transaction_memo(transaction) != &Memo::None {
        return Ok(());
    }
    let destinations = memo_destinations(transaction);
    if destinations.is_empty() {
        return Ok(());
    }
    let ledger = reader.open()?;
    let keys = destinations
        .iter()
        .map(|d| {
            keys::data(&d.destination, SEP29_MEMO_REQUIRED_DATA_NAME)
                .expect("standard data name fits in 64 bytes")
                .into()
        })
        .collect::<Vec<_>>();
    let entries = ledger.get_many(&keys).await.map_err(|e| {
        let ids = destinations
            .iter()
            .map(|d| d.destination.to_string())
            .collect::<Vec<_>>();
        PLG_SEP29_003
            .data(json!({"destinations":ids}))
            .with_cause(e)
    })?;
    for (dest, entry) in destinations.iter().zip(entries) {
        if let Some(LedgerEntryData::Data(value)) = entry.map(|v| v.value)
            && value.data_value.0.as_slice() == b"1"
        {
            return Err(PLG_SEP29_004.data(json!({"destination":dest.destination.to_string(),"operationIndex":dest.operation_index})));
        }
    }
    Ok(())
}
/// Batch-check unmuxed recipients of a memo-less transaction using a shared RPC.
pub async fn check_memo_required(transaction: &TransactionEnvelope, rpc: &RpcClient) -> Result<()> {
    check(transaction, Reader::Rpc(rpc)).await
}
/// Check SEP-29 using the supplied network, opening RPC only when a check is needed.
pub async fn check_memo_on_network(
    transaction: &TransactionEnvelope,
    network: &NetworkConfig,
) -> Result<()> {
    check(transaction, Reader::Network(network)).await
}
/// Decode a base64 envelope and enforce recipient memo requirements.
pub async fn check_memo_xdr(base64: &str, rpc: &RpcClient) -> Result<()> {
    let transaction = wire::from_base64(base64).map_err(|e| PLG_SEP29_001.caused_by(e))?;
    check_memo_required(&transaction, rpc).await
}
/// Check destination data before sending an envelope and fail when a required memo is
/// absent.
#[derive(Clone, Copy, Default, Debug)]
pub struct Sep29Plugin;
#[async_trait]
impl TransactionPlugin for Sep29Plugin {
    fn id(&self) -> &str {
        SEP29_PLUGIN_ID
    }
    async fn before_send(
        &self,
        input: SendTransactionInput,
        _: &PipelineContext,
    ) -> Result<SendTransactionInput> {
        check_memo_required(&input.transaction, input.client.rpc()).await?;
        Ok(input)
    }
}
