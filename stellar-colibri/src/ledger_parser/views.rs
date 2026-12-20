use super::*;

/// Result, metadata and (on a network-bound ledger) matched envelope.
#[derive(Debug, Clone, Copy)]
pub struct LedgerTransaction<'a> {
    ledger: &'a Ledger,
    /// Zero-based position among applied transactions.
    pub index: usize,
    /// Result paired with its network transaction hash.
    pub result: &'a TransactionResultPair,
    /// Application metadata for this transaction.
    pub meta: &'a TransactionMeta,
    envelope: Option<&'a TransactionEnvelope>,
}
impl<'a> LedgerTransaction<'a> {
    pub(super) fn view(
        ledger: &'a Ledger,
        index: usize,
        result: &'a TransactionResultPair,
        meta: &'a TransactionMeta,
        envelope: Option<&'a TransactionEnvelope>,
    ) -> Self {
        Self {
            ledger,
            index,
            result,
            meta,
            envelope,
        }
    }
    /// Create a result-only view without an associated envelope.
    pub fn from_meta(
        ledger: &'a Ledger,
        row: &'a TransactionResultMeta,
        index: isize,
    ) -> Result<Self> {
        Self::from_parts(ledger, &row.result, &row.tx_apply_processing, None, index)
    }
    /// This constructor accepts an already matched pair. To verify the association
    /// by hash, supply the network to `Ledger::from_entry` instead.
    pub fn from_meta_with_envelope(
        ledger: &'a Ledger,
        row: &'a TransactionResultMeta,
        envelope: &'a TransactionEnvelope,
        index: isize,
    ) -> Result<Self> {
        Self::from_parts(
            ledger,
            &row.result,
            &row.tx_apply_processing,
            Some(envelope),
            index,
        )
    }
    /// Construct a borrowed view from individual protocol records and a nonnegative
    /// index.
    pub fn from_parts(
        ledger: &'a Ledger,
        result: &'a TransactionResultPair,
        meta: &'a TransactionMeta,
        envelope: Option<&'a TransactionEnvelope>,
        index: isize,
    ) -> Result<Self> {
        let index = usize::try_from(index)
            .map_err(|_| LDP_005.data(json!({"index":index,"ledgerSequence":ledger.sequence()})))?;
        Ok(Self::view(ledger, index, result, meta, envelope))
    }
    /// Borrow the ledger that owns this view.
    pub fn parent_ledger(self) -> &'a Ledger {
        self.ledger
    }
    /// Return the transaction hash as hexadecimal text.
    pub fn hash(self) -> String {
        hex::encode(self.result.transaction_hash.0)
    }
    /// Actual charged fee in stroops.
    pub fn fee(self) -> i64 {
        self.result.result.fee_charged
    }
    /// Outermost transaction result code.
    pub fn result_code(self) -> TransactionResultCode {
        self.result.result.result.discriminant()
    }
    /// Whether the transaction succeeded, including the inner result of a fee bump.
    pub fn successful(self) -> bool {
        matches!(
            self.result_code(),
            TransactionResultCode::TxSuccess | TransactionResultCode::TxFeeBumpInnerSuccess
        )
    }
    /// Whether an envelope was matched or supplied.
    pub fn has_envelope(self) -> bool {
        self.envelope.is_some()
    }
    /// Require and borrow the original signed envelope.
    pub fn to_envelope(self) -> Result<&'a TransactionEnvelope> {
        self.envelope
            .ok_or_else(|| LDP_012.data(json!({"hash":self.hash()})))
    }
    fn require(self, field: &str) -> Result<&'a TransactionEnvelope> {
        self.envelope
            .ok_or_else(|| LDP_008.data(json!({"hash":self.hash(),"field":field})))
    }
    /// The effective operation source is the inner source on fee bumps.
    pub fn source_account(self) -> Result<MuxedAccount> {
        self.require("source account").map(Self::inner_source)
    }
    fn inner_source(env: &TransactionEnvelope) -> MuxedAccount {
        match env {
            TransactionEnvelope::TxFeeBump(b) => tx::inner(b).tx.source_account.clone(),
            _ => tx::source(env),
        }
    }
    /// Return the account paying the fee, including the outer payer for a fee bump.
    pub fn fee_source(self) -> Result<MuxedAccount> {
        self.envelope
            .map(tx::source)
            .ok_or_else(|| LDP_011.data(json!({"hash":self.hash()})))
    }
    /// Return the sequence of the executable transaction.
    pub fn sequence(self) -> Result<i64> {
        self.require("sequence").map(Self::seq)
    }
    fn seq(env: &TransactionEnvelope) -> i64 {
        match env {
            TransactionEnvelope::TxV0(v) => v.tx.seq_num.0,
            TransactionEnvelope::Tx(v) => v.tx.seq_num.0,
            TransactionEnvelope::TxFeeBump(b) => tx::inner(b).tx.seq_num.0,
        }
    }
    /// Borrow operations in execution order without allocating a list.
    pub fn operations(self) -> Result<impl ExactSizeIterator<Item = LedgerOperation<'a>> + 'a> {
        self.require("operations").map(|env| {
            tx::operations(env)
                .iter()
                .enumerate()
                .map(move |(index, raw)| LedgerOperation {
                    transaction: self,
                    index,
                    raw,
                })
        })
    }
    /// Count operations in the associated envelope.
    pub fn operation_count(self) -> Result<usize> {
        self.operations().map(|ops| ops.len())
    }
    /// Select one operation by its zero-based position.
    pub fn get_operation(self, index: usize) -> Result<Option<LedgerOperation<'a>>> {
        self.operations().map(|mut ops| ops.nth(index))
    }
    /// Serialize the transaction summary with decimal string fees and sequence.
    pub fn to_json(self) -> Result<Value> {
        let env = self.require("source account")?;
        let source = Self::inner_source(env);
        Ok(
            json!({"index":self.index,"hash":self.hash(),"successful":self.successful(),"resultCode":tx::camel_case(self.result_code().name()),
   "sourceAccount":source.to_string(),"feeSource":tx::source(env).to_string(),"fee":self.fee().to_string(),
   "sequence":Self::seq(env).to_string(),"operationCount":tx::operations(env).len()}),
        )
    }
}
/// Operation borrowing its XDR and parent transaction.
#[derive(Debug, Clone, Copy)]
pub struct LedgerOperation<'a> {
    transaction: LedgerTransaction<'a>,
    /// Zero-based operation position.
    pub index: usize,
    raw: &'a xdr::Operation,
}
impl<'a> LedgerOperation<'a> {
    /// Create a view from a native operation and its parent transaction.
    pub fn from_xdr(
        transaction: LedgerTransaction<'a>,
        raw: &'a xdr::Operation,
        index: isize,
    ) -> Result<Self> {
        let index = usize::try_from(index).map_err(|_| {
            LDP_006.data(json!({"index":index,"transactionIndex":transaction.index}))
        })?;
        Ok(Self {
            transaction,
            index,
            raw,
        })
    }
    /// Return the originating transaction view.
    pub fn parent_transaction(self) -> LedgerTransaction<'a> {
        self.transaction
    }
    /// Read the exact XDR operation discriminant.
    pub fn operation_type(self) -> OperationType {
        self.raw.body.discriminant()
    }
    /// Return an explicit operation source or the underlying transaction’s source.
    pub fn source_account(self) -> Result<MuxedAccount> {
        self.raw
            .source_account
            .clone()
            .map_or_else(|| self.transaction.source_account(), Ok)
    }
    /// Original XDR with fully typed discriminated variants. No round-trip or scale conversion.
    pub fn to_operation(self) -> &'a xdr::Operation {
        self.raw
    }
    /// Human-readable body with monetary fields in integer stroops.
    pub fn body(self) -> Result<Value> {
        operation_body(&self.raw.body)
    }
    /// A presentation view with seven-place decimal amounts.
    pub fn decimal_body(self) -> Result<Value> {
        bodies::decimal_body(&self.raw.body)
    }
    /// Project the operation, effective source and decoded body to JSON.
    pub fn to_json(self) -> Result<Value> {
        let source = self.source_account()?;
        self.body().map(|body|json!({"index":self.index,"type":tx::camel_case(self.operation_type().name()),"sourceAccount":source.to_string(),"body":body}))
    }
}
