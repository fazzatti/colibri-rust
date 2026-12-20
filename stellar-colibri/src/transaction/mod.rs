//! Transaction construction, resource assembly and fee policies.
//!
//! `sequence` is the source account's current sequence, before incrementing.
//! An explicit sequence enables fully offline construction.
use crate::{
    Client, ErrorCode, LedgerEntries, Result, RpcClient, error::codes::*, kernel,
    resources::TransactionResources, wire, xdr::*,
};

mod assemble;
mod build;
mod fee;
pub use crate::kernel::TransactionFee;
pub use crate::xdr::{
    LedgerBounds, Memo, Operation, OperationBody, Preconditions, TimeBounds, TransactionEnvelope,
};
pub use assemble::*;
pub use build::*;
pub use fee::*;
use std::time::{SystemTime, UNIX_EPOCH};

/// Whole seconds since the Unix epoch, clamped to zero for an earlier clock.
pub fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
/// Whether the envelope has an outer fee payer.
pub fn is_fee_bump(tx: &TransactionEnvelope) -> bool {
    matches!(tx, TransactionEnvelope::TxFeeBump(_))
}
/// Whether the envelope is an ordinary V0 or V1 transaction.
pub fn is_transaction(tx: &TransactionEnvelope) -> bool {
    !is_fee_bump(tx)
}
/// Borrow the signed V1 envelope wrapped by a fee bump.
pub fn inner(bump: &FeeBumpTransactionEnvelope) -> &TransactionV1Envelope {
    let FeeBumpTransactionInnerTx::Tx(inner) = &bump.tx.inner_tx;
    inner
}
/// Borrow the executable operations, looking through a fee bump when necessary.
pub fn operations(tx: &TransactionEnvelope) -> &[Operation] {
    match tx {
        TransactionEnvelope::Tx(e) => &e.tx.operations,
        TransactionEnvelope::TxV0(e) => &e.tx.operations,
        TransactionEnvelope::TxFeeBump(e) => &inner(e).tx.operations,
    }
}
/// Collect operation discriminants in their original order.
pub fn operation_types(tx: &TransactionEnvelope) -> Vec<OperationType> {
    operations(tx)
        .iter()
        .map(|op| op.body.discriminant())
        .collect()
}
/// Operations that can occupy the single Soroban transaction slot.
pub const SMART_CONTRACT_OPERATIONS: [OperationType; 3] = [
    OperationType::InvokeHostFunction,
    OperationType::ExtendFootprintTtl,
    OperationType::RestoreFootprint,
];

/// Identify a single Soroban operation, optionally inside a fee bump.
pub fn is_smart_contract(tx: &TransactionEnvelope, include_inner: bool) -> bool {
    if !include_inner && is_fee_bump(tx) {
        return false;
    }
    matches!(operations(tx), [op] if SMART_CONTRACT_OPERATIONS.contains(&op.body.discriminant()))
}
/// Transaction source, including the fee payer on a fee bump.
pub fn source(tx: &TransactionEnvelope) -> MuxedAccount {
    match tx {
        TransactionEnvelope::Tx(e) => e.tx.source_account.clone(),
        TransactionEnvelope::TxV0(e) => MuxedAccount::Ed25519(e.tx.source_account_ed25519.clone()),
        TransactionEnvelope::TxFeeBump(e) => e.tx.fee_source.clone(),
    }
}
/// Borrow effective time bounds from any precondition or envelope version.
pub fn time_bounds(tx: &TransactionEnvelope) -> Option<&TimeBounds> {
    let condition = match tx {
        TransactionEnvelope::Tx(e) => &e.tx.cond,
        TransactionEnvelope::TxV0(e) => return e.tx.time_bounds.as_ref(),
        TransactionEnvelope::TxFeeBump(e) => &inner(e).tx.cond,
    };
    match condition {
        Preconditions::None => None,
        Preconditions::Time(t) => Some(t),
        Preconditions::V2(p) => p.time_bounds.as_ref(),
    }
}
/// Signed remaining lifetime. Negative values are expired and zero maxTime means unlimited.
pub fn timeout_seconds(tx: &TransactionEnvelope, now: u64) -> Option<i128> {
    time_bounds(tx)
        .filter(|b| b.max_time.0 > 0)
        .map(|b| i128::from(b.max_time.0) - i128::from(now))
}
/// Signed remaining milliseconds given `now` in Unix seconds, or `None` for no upper
/// bound.
pub fn timeout_millis(tx: &TransactionEnvelope, now: u64) -> Option<i128> {
    timeout_seconds(tx, now).map(|s| s * 1000)
}
/// Resource fee from the inner or ordinary transaction, zero for a classic envelope.
pub fn resource_fee(tx: &TransactionEnvelope) -> i64 {
    let ext = match tx {
        TransactionEnvelope::Tx(e) => &e.tx.ext,
        TransactionEnvelope::TxV0(_) => return 0,
        TransactionEnvelope::TxFeeBump(e) => &inner(e).tx.ext,
    };
    match ext {
        TransactionExt::V0 => 0,
        TransactionExt::V1(d) => d.resource_fee,
    }
}
/// Total bid in stroops, taken from the outer fee payer on a fee bump.
pub fn total_fee(tx: &TransactionEnvelope) -> i64 {
    match tx {
        TransactionEnvelope::Tx(e) => e.tx.fee.into(),
        TransactionEnvelope::TxV0(e) => e.tx.fee.into(),
        TransactionEnvelope::TxFeeBump(e) => e.tx.fee,
    }
}
/// Subtract the resource component from the total bid using widened arithmetic.
pub fn inclusion_fee(tx: &TransactionEnvelope) -> i128 {
    i128::from(total_fee(tx)) - i128::from(resource_fee(tx))
}
/// Replace the exact bid, preserving XDR signatures. Re-sign after changing
/// a previously signed payload.
pub fn with_fee(tx: &TransactionEnvelope, fee: u32) -> TransactionEnvelope {
    let mut result = tx.clone();
    match &mut result {
        TransactionEnvelope::Tx(e) => e.tx.fee = fee,
        TransactionEnvelope::TxV0(e) => e.tx.fee = fee,
        TransactionEnvelope::TxFeeBump(e) => e.tx.fee = fee.into(),
    }
    result
}
/// Encode a UTF-8 text memo, rejecting more than 28 bytes.
pub fn text_memo(text: &str) -> Result<Memo> {
    text.as_bytes()
        .try_into()
        .map(Memo::Text)
        .map_err(Into::into)
}
mod failure;
pub use failure::*;
