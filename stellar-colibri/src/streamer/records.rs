use super::*;
use crate::{LedgerOperation, LedgerTransaction, xdr::Operation};

/// Ledger outcome of the transaction containing a streamed record.
#[derive(Debug, Copy, Clone, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TransactionStatus {
    /// Transaction completed successfully.
    Success,
    /// Transaction was applied with a failure.
    Failed,
}

/// A retainable transaction record. Clones share the ledger rather than
/// cloning its XDR. The association and hash are verified before delivery.
#[derive(Clone, Debug)]
pub struct StreamedTransaction {
    ledger: Ledger,
    index: usize,
    hash: Arc<str>,
    status: TransactionStatus,
}
impl StreamedTransaction {
    fn new(row: LedgerTransaction<'_>) -> Self {
        Self {
            ledger: row.parent_ledger().clone(),
            index: row.index,
            hash: row.hash().into(),
            status: if row.successful() {
                TransactionStatus::Success
            } else {
                TransactionStatus::Failed
            },
        }
    }
    /// Borrow the shared parent ledger.
    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }
    /// Sequence of the ledger containing this transaction.
    pub fn ledger_sequence(&self) -> u32 {
        self.ledger.sequence()
    }
    /// Parent ledger hash as hexadecimal text.
    pub fn ledger_hash(&self) -> &str {
        self.ledger.hash()
    }
    /// Ledger close time in Unix seconds.
    pub fn ledger_close_time(&self) -> i64 {
        self.ledger.ledger_close_time()
    }
    /// Hash of the transaction as hexadecimal text.
    pub fn transaction_hash(&self) -> &str {
        &self.hash
    }
    /// Zero-based position among the applied transactions.
    pub fn transaction_index(&self) -> usize {
        self.index
    }
    /// Confirmation status including any fee-bump inner result.
    pub fn transaction_status(&self) -> TransactionStatus {
        self.status
    }
    /// Borrow a parsed transaction view into the retained ledger.
    pub fn transaction(&self) -> LedgerTransaction<'_> {
        self.ledger
            .get_transaction(self.index)
            .expect("already decoded")
            .expect("immutable ledger index")
    }
}
/// An operation carries all fields of its transaction via `Deref`.
#[derive(Clone, Debug)]
pub struct StreamedOperation {
    record: StreamedTransaction,
    index: usize,
}
impl std::ops::Deref for StreamedOperation {
    type Target = StreamedTransaction;
    fn deref(&self) -> &Self::Target {
        &self.record
    }
}
impl StreamedOperation {
    /// Zero-based operation index within the transaction.
    pub fn operation_index(&self) -> usize {
        self.index
    }
    /// Recreate a borrowed view retaining access to effective source and transaction
    /// metadata.
    pub fn parsed_operation(&self) -> LedgerOperation<'_> {
        self.transaction()
            .get_operation(self.index)
            .expect("already decoded")
            .expect("immutable operation index")
    }
    /// Borrow the original native XDR operation.
    pub fn operation(&self) -> &Operation {
        self.parsed_operation().to_operation()
    }
}
/// Collect transaction records sharing a single parent ledger.
pub fn transaction_records(ledger: &Ledger) -> Result<Vec<StreamedTransaction>> {
    ledger
        .transactions()
        .map(|rows| rows.into_iter().map(StreamedTransaction::new).collect())
}
/// Collect operation records sharing a single parent ledger.
pub fn operation_records(ledger: &Ledger) -> Result<Vec<StreamedOperation>> {
    let mut out = Vec::new();
    for row in ledger.transactions()? {
        let record = StreamedTransaction::new(row);
        out.extend(row.operations()?.map(|op| StreamedOperation {
            record: record.clone(),
            index: op.index,
        }));
    }
    Ok(out)
}
