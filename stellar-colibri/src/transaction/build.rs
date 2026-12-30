use super::*;

/// Sentinel for the absence of an upper time bound in Stellar XDR.
pub const NO_LIMIT: u64 = 0;

/// Validity restrictions for a transaction. Time-only inputs use the original time-bounds
/// representation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TransactionPreconditions {
    /// Relative lifetime at build time. Zero means unlimited and conflicts with explicit
    /// time bounds.
    pub timeout_seconds: Option<u64>,
    /// Absolute Unix-second bounds, mutually exclusive with `timeout_seconds`.
    pub time_bounds: Option<TimeBounds>,
    /// Ledger window for inclusion.
    pub ledger_bounds: Option<LedgerBounds>,
    /// Minimum source sequence for a transaction using relaxed sequence constraints.
    pub min_account_sequence: Option<i64>,
    /// Minimum elapsed seconds since the last sequence change.
    pub min_sequence_age: Option<u64>,
    /// Minimum ledger gap since the last sequence change.
    pub min_sequence_ledger_gap: Option<u32>,
    /// Additional signer keys required by the envelope, at most two.
    pub extra_signers: Vec<SignerKey>,
}
impl TransactionPreconditions {
    fn times(&self, now: u64) -> Result<TimeBounds> {
        if let Some(bounds) = &self.time_bounds {
            if self.timeout_seconds.is_some() {
                return Err(BTX_008.failure());
            }
            require_order(bounds.min_time.0, bounds.max_time.0)?;
            return Ok(bounds.clone());
        }
        let max_time = match self.timeout_seconds {
            None | Some(NO_LIMIT) => NO_LIMIT,
            Some(seconds) => now.checked_add(seconds).ok_or_else(|| BTX_009.failure())?,
        };
        Ok(TimeBounds {
            min_time: TimePoint(0),
            max_time: TimePoint(max_time),
        })
    }
    /// Validate all constraints and resolve a relative timeout against `now` in Unix
    /// seconds.
    pub fn build(&self, now: u64) -> Result<Preconditions> {
        let time_bounds = self.times(now)?;
        if let Some(bounds) = &self.ledger_bounds {
            require_order(bounds.min_ledger.into(), bounds.max_ledger.into())?;
        }
        let extra_signers = self
            .extra_signers
            .clone()
            .try_into()
            .map_err(|e| BTX_009.caused_by(e))?;
        let v2 = PreconditionsV2 {
            time_bounds: None,
            ledger_bounds: self.ledger_bounds.clone(),
            min_seq_num: self.min_account_sequence.map(SequenceNumber),
            min_seq_age: Duration(self.min_sequence_age.unwrap_or(0)),
            min_seq_ledger_gap: self.min_sequence_ledger_gap.unwrap_or(0),
            extra_signers,
        };
        if v2 == PreconditionsV2::default() {
            Ok(Preconditions::Time(time_bounds))
        } else {
            Ok(Preconditions::V2(PreconditionsV2 {
                time_bounds: Some(time_bounds),
                ..v2
            }))
        }
    }
}
fn require_order(min: u64, max: u64) -> Result<()> {
    if max > 0 && min > max {
        return Err(BTX_009.error("Lower bound exceeds upper bound"));
    }
    Ok(())
}

/// A reusable transaction description. No implicit RPC requests are made
/// when the caller supplies the source account's current sequence.
///
/// Use [Self::build_at] with a fixed Unix second for deterministic time bounds.
/// The source sequence you supply is the value currently stored in the account.
/// Building increments it exactly once. Reusing the builder does not reserve
/// the next sequence for a second transaction.
///
/// ```rust
/// use stellar_colibri::{
///     Client, LocalSigner, NetworkConfig, Result,
///     transaction::{self, TransactionBuilder},
/// };
///
/// fn main() -> Result<()> {
///     let client = Client::new(NetworkConfig::testnet())?;
///     let from = LocalSigner::generate_random().public_key();
///     let to = LocalSigner::generate_random().public_key();
///     let payment = client.native_xlm().transfer_operation(to, "1", None)?;
///     let draft = TransactionBuilder::new(from).sequence(40).timeout(30).operation(payment);
///     let envelope = draft.build_at(1_700_000_000)?;
///     assert_eq!(transaction::timeout_seconds(&envelope, 1_700_000_010), Some(20));
///     assert_eq!(draft.build_at(1_700_000_000)?, envelope);
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct TransactionBuilder {
    /// Transaction source, retaining a muxed ID if supplied.
    pub source: MuxedAccount,
    /// Current account sequence. The builder increments it exactly once.
    pub sequence: Option<i64>,
    /// Operations in execution order.
    pub operations: Vec<Operation>,
    /// Inclusion or total fee policy, in stroops.
    pub fee: TransactionFee,
    /// Memo included in the signed payload.
    pub memo: Memo,
    /// Sequence, time, ledger and signer constraints.
    pub preconditions: TransactionPreconditions,
    /// Optional extension containing the contract footprint and resource budget.
    pub soroban_data: Option<SorobanTransactionData>,
}
impl TransactionBuilder {
    /// Start an empty transaction for the supplied account.
    pub fn new(source: impl Into<MuxedAccount>) -> Self {
        Self {
            source: source.into(),
            sequence: None,
            operations: vec![],
            fee: TransactionFee::default(),
            memo: Memo::None,
            preconditions: Default::default(),
            soroban_data: None,
        }
    }
    /// Parse a G or M source and start an empty transaction.
    pub fn from_address(address: &str) -> Result<Self> {
        address.parse::<MuxedAccount>().map(Self::new).map_err(|e| {
            if address.starts_with('M') {
                BTX_018.caused_by(e)
            } else {
                BTX_007.caused_by(e)
            }
        })
    }
    /// Supply the account’s current sequence to skip the ledger read.
    pub fn sequence(mut self, current: i64) -> Self {
        self.sequence = Some(current);
        self
    }
    /// Parse the current sequence as a signed 64-bit integer.
    pub fn sequence_text(self, current: &str) -> Result<Self> {
        current
            .parse::<i64>()
            .map_err(|e| self.sequence_error(false).caused_by(e))
            .map(|v| self.sequence(v))
    }
    /// Select a base, inclusion or total bid.
    pub fn fee(mut self, fee: TransactionFee) -> Self {
        self.fee = fee;
        self
    }
    /// Replace the envelope memo.
    pub fn memo(mut self, memo: Memo) -> Self {
        self.memo = memo;
        self
    }
    /// Append one operation, retaining its explicit source.
    pub fn operation(mut self, op: Operation) -> Self {
        self.operations.push(op);
        self
    }
    /// Append operations in iteration order.
    pub fn operations(mut self, ops: impl IntoIterator<Item = Operation>) -> Self {
        self.operations.extend(ops);
        self
    }
    /// Set a relative validity window in seconds. Zero removes the upper time limit.
    pub fn timeout(mut self, seconds: u64) -> Self {
        self.preconditions.timeout_seconds = Some(seconds);
        self
    }
    /// Replace the entire validity policy, including any previously set timeout.
    pub fn preconditions(mut self, cond: TransactionPreconditions) -> Self {
        self.preconditions = cond;
        self
    }
    /// Attach decoded Soroban transaction data.
    pub fn soroban_data(mut self, data: SorobanTransactionData) -> Self {
        self.soroban_data = Some(data);
        self
    }
    /// Decode and attach a base64 Soroban transaction extension.
    pub fn soroban_xdr(self, data: &str) -> Result<Self> {
        wire::from_base64(data)
            .map(|data| self.soroban_data(data))
            .map_err(|e| BTX_005.caused_by(e))
    }
    fn sequence_error(&self, rpc: bool) -> ErrorCode {
        match &self.source {
            MuxedAccount::Ed25519(_) => BTX_007,
            MuxedAccount::MuxedEd25519(_) if rpc => BTX_019,
            _ => BTX_020,
        }
    }
    fn resolve_sequence(&self, seq: i64) -> Result<SequenceNumber> {
        seq.checked_add(1)
            .filter(|next| *next > 0)
            .map(SequenceNumber)
            .ok_or_else(|| self.sequence_error(self.sequence.is_none()).failure())
    }
    fn initial_fee(&self) -> Result<u32> {
        if self.operations.is_empty() {
            return Err(BTX_010.failure());
        }
        if self.operations.len() > MAX_OPS_PER_TX as usize {
            return Err(BTX_006.failure());
        }
        let resource = self.soroban_data.as_ref().map_or(0, |d| d.resource_fee);
        let resource = resource.try_into().map_err(|_| BTX_005.failure())?;
        self.fee
            .total(self.operations.len() as u32, resource, FeeStage::Build)
            .map_err(|error| self.fee_context(error))
    }
    // Fee diagnostics intentionally omit the memo, operations and signatures.
    fn fee_context(&self, error: crate::ColibriError) -> crate::ColibriError {
        use serde_json::json;
        let mut data = error.data().cloned().unwrap_or_default();
        let source = self.source.to_string();
        data["input"] = match self.fee {
            TransactionFee::Base(base) => json!({"source":source,"baseFee":base.to_string()}),
            TransactionFee::Inclusion(bid) => {
                json!({"source":source,"transactionFee":{"inclusion":bid.to_string()}})
            }
            TransactionFee::Max(max) => {
                json!({"source":source,"transactionFee":{"max":max.to_string()}})
            }
        };
        error.with_data(data)
    }
    fn finish(&self, current: i64, now: u64, fee: u32) -> Result<TransactionEnvelope> {
        let seq_num = self.resolve_sequence(current)?;
        let cond = self.preconditions.build(now)?;
        let tx = Transaction {
            source_account: self.source.clone(),
            fee,
            seq_num,
            cond,
            memo: self.memo.clone(),
            operations: self
                .operations
                .clone()
                .try_into()
                .expect("initial_fee validated operation count"),
            ext: self
                .soroban_data
                .clone()
                .map_or(TransactionExt::V0, TransactionExt::V1),
        };
        let envelope = TransactionEnvelope::Tx(TransactionV1Envelope {
            tx,
            signatures: Default::default(),
        });
        wire::encode(&envelope)
            .map(|_| envelope)
            .map_err(|e| BTX_006.caused_by(e))
    }
    /// Build without RPC. Supply a fixed timestamp for deterministic signing.
    pub fn build_at(&self, now: u64) -> Result<TransactionEnvelope> {
        let fee = self.initial_fee()?;
        self.finish(self.sequence.ok_or_else(|| BTX_011.failure())?, now, fee)
    }
    /// Build offline using the current clock. The current account sequence must be set.
    pub fn build(&self) -> Result<TransactionEnvelope> {
        self.build_at(unix_seconds())
    }
    /// Build the unsigned envelope, loading the sequence through RPC only if needed.
    pub async fn build_with(&self, rpc: &RpcClient) -> Result<TransactionEnvelope> {
        build_transaction(self, Some(rpc)).await
    }
}

/// Validate fees and operations, optionally fetch the source sequence and build the
/// envelope.
pub async fn build_transaction(
    input: &TransactionBuilder,
    rpc: Option<&RpcClient>,
) -> Result<TransactionEnvelope> {
    let fee = input.initial_fee()?;
    let sequence = match input.sequence {
        Some(seq) => seq,
        None => {
            let rpc = rpc.ok_or_else(|| BTX_011.failure())?;
            let id = input.source.clone().account_id();
            LedgerEntries::from_rpc(rpc.clone())
                .account(&id)
                .await
                .map_err(|e| BTX_003.caused_by(e))?
                .seq_num
                .0
        }
    };
    input.finish(
        sequence,
        rpc.map_or_else(unix_seconds, RpcClient::unix_seconds),
        fee,
    )
}
impl Client {
    /// Build using this client’s RPC for any required account lookup.
    pub async fn build(&self, builder: &TransactionBuilder) -> Result<TransactionEnvelope> {
        builder.build_with(self.rpc()).await
    }
}
