use super::*;
use TransactionResultResult as Tr;

mod apply;
mod auth;
mod surge;
pub(crate) use apply::{Execution, OpResult, bad};
pub(crate) use auth::{extension, liabilities, spendable, v2};

/// Submission result before ledger application. Use the returned hash for polling.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Admission {
    /// Accepted, possibly already closed in automatic mode.
    Pending([u8; 32]),
    /// This network already knows the hash.
    Duplicate([u8; 32]),
    /// Queue full or another envelope from this source is pending.
    TryAgainLater([u8; 32]),
    /// Rejected before inclusion. Contains the transaction hash and XDR reason.
    Error([u8; 32], TransactionResult),
}
impl Admission {
    /// Transaction hash in the configured signature domain.
    pub fn hash(&self) -> [u8; 32] {
        match self {
            Self::Pending(h) | Self::Duplicate(h) | Self::TryAgainLater(h) | Self::Error(h, _) => {
                *h
            }
        }
    }
    pub(crate) fn json(&self) -> Value {
        let mut v = json!({"hash":hex::encode(self.hash())});
        let status = match self {
            Self::Pending(_) => "PENDING",
            Self::Duplicate(_) => "DUPLICATE",
            Self::TryAgainLater(_) => "TRY_AGAIN_LATER",
            Self::Error(_, reason) => {
                v["errorResultXdr"] = b64(reason).into();
                "ERROR"
            }
        };
        v["status"] = status.into();
        v
    }
}

/// Confirmed ledger outcome, including failed applications.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    /// Network transaction hash. For a fee bump this identifies the outer envelope.
    pub hash: [u8; 32],
    /// Signed XDR envelope.
    pub envelope: TransactionEnvelope,
    /// Sequence at inclusion.
    pub ledger: u32,
    /// Close timestamp in Unix seconds.
    pub created_at: u64,
    /// One-based application order in the ledger.
    pub index: u32,
    /// Clearing price in stroops per operation, excluding resource fees.
    pub inclusion_rate: i64,
    /// Zero-based stage and dependency group for Soroban. Classic receipts use (0, 0).
    pub placement: (usize, usize),
    /// Charged fee in stroops and protocol result codes.
    pub result: TransactionResult,
    /// Protocol 30 metadata including operation changes, events and return value.
    pub meta: TransactionMeta,
    /// Initial debit from the fee source.
    pub fee_changes: LedgerEntryChanges,
    /// Unused refundable resource fee returned after application.
    pub refund_changes: LedgerEntryChanges,
}
impl Receipt {
    /// True only for a successful transaction or successful inner fee-bump transaction.
    pub fn is_success(&self) -> bool {
        matches!(
            self.result.result,
            Tr::TxSuccess(_) | Tr::TxFeeBumpInnerSuccess(_)
        )
    }
}

pub(crate) fn inner(env: &TransactionEnvelope) -> TransactionV1Envelope {
    match env {
        TransactionEnvelope::Tx(e) => e.clone(),
        TransactionEnvelope::TxV0(e) => TransactionV1Envelope {
            tx: (&e.tx).into(),
            signatures: e.signatures.clone(),
        },
        TransactionEnvelope::TxFeeBump(e) => {
            let FeeBumpTransactionInnerTx::Tx(v) = &e.tx.inner_tx;
            v.clone()
        }
    }
}
pub(crate) fn source(op: &Operation, tx: &Transaction) -> AccountId {
    op.source_account
        .as_ref()
        .unwrap_or(&tx.source_account)
        .clone()
        .account_id()
}
pub(crate) fn smart(op: &Operation) -> bool {
    matches!(
        op.body,
        OperationBody::InvokeHostFunction(_)
            | OperationBody::ExtendFootprintTtl(_)
            | OperationBody::RestoreFootprint(_)
    )
}
fn result(code: Tr, fee: i64) -> TransactionResult {
    TransactionResult {
        fee_charged: fee,
        result: code,
        ..Default::default()
    }
}
struct Candidate {
    envelope: TransactionEnvelope,
    v1: TransactionV1Envelope,
    id: [u8; 32],
    inner_id: [u8; 32],
    payer: AccountId,
    from: AccountId,
    price: i64,
    count: u32,
    placement: (usize, usize),
    order: usize,
    bid: i64,
    resource: i64,
}
impl Candidate {
    fn new(s: &State, envelope: TransactionEnvelope) -> Self {
        let v1 = inner(&envelope);
        let tx = &v1.tx;
        let from = tx.source_account.clone().account_id();
        let (payer, bid, extra) = match &envelope {
            TransactionEnvelope::TxFeeBump(b) => {
                (b.tx.fee_source.clone().account_id(), b.tx.fee, 1)
            }
            _ => (from.clone(), i64::from(tx.fee), 0),
        };
        let count = tx.operations.len() as u32 + extra;
        let price = i64::from(s.cfg.base_fee) * i64::from(count);
        let resource = match &tx.ext {
            TransactionExt::V0 => 0,
            TransactionExt::V1(d) => d.resource_fee,
        };
        let id = envelope.hash(s.network_id()).expect("envelope XDR");
        let inner_id = v1.hash(s.network_id()).expect("transaction XDR");
        Self {
            envelope,
            v1,
            id,
            inner_id,
            payer,
            from,
            price,
            count,
            placement: (0, 0),
            order: 0,
            bid,
            resource,
        }
    }
    // Resource fees and bandwidth limits both use the signed inner envelope,
    // including the four-byte TransactionEnvelope discriminant (Core v30).
    fn metered_size(&self) -> u32 {
        bytes(&self.v1).len() as u32 + 4
    }

    fn accesses_frozen(&self, book: &Book) -> bool {
        let tx = &self.v1.tx;
        if let TransactionExt::V1(d) = &tx.ext {
            let f = &d.resources.footprint;
            if f.read_only
                .iter()
                .chain(&f.read_write)
                .any(|k| book.frozen(k))
            {
                return true;
            }
        }
        book.frozen(&ledger::account_key(&self.from))
            || tx.operations.iter().any(|op| {
                let id = source(op, tx);
                book.frozen(&ledger::account_key(&id)) || book.frozen_operation(&id, &op.body)
            })
    }

    fn check_frozen(&self, book: &Book) -> Result<(), Tr> {
        if !book.has_frozen() {
            return Ok(());
        }
        let bump = matches!(self.envelope, TransactionEnvelope::TxFeeBump(_));
        if bump && book.frozen(&ledger::account_key(&self.payer)) && !book.bypasses(self.id) {
            return Err(Tr::TxFrozenKeyAccessed);
        }
        if self.accesses_frozen(book) && !book.bypasses(self.inner_id) {
            return Err(if bump {
                apply::bumped(self.inner_id, Tr::TxFrozenKeyAccessed)
            } else {
                Tr::TxFrozenKeyAccessed
            });
        }
        Ok(())
    }

    fn validate(&self, s: &State) -> Result<(), Tr> {
        let tx = &self.v1.tx;
        if tx.operations.is_empty() {
            return Err(Tr::TxMissingOperation);
        }
        if matches!(self.envelope, TransactionEnvelope::TxV0(_)) {
            return Err(Tr::TxNotSupported);
        }
        if self.resource < 0 || self.bid.saturating_sub(self.resource) < self.price {
            return Err(Tr::TxInsufficientFee);
        }
        let a = s.book.account(&self.from).ok_or(Tr::TxNoAccount)?;
        self.check_frozen(&s.book)?;
        auth::preconditions(tx, &a, &s.book)?;
        soroban::validate(&s.book, tx, self.metered_size())?;
        self.fits(&s.book, &s.cfg)?;
        let payer = auth::authorize(&s.book, self, &a)?;
        if spendable(&payer, &s.book) < self.bid {
            return Err(Tr::TxInsufficientBalance);
        }
        Ok(())
    }
}

impl State {
    fn admit(&mut self, env: TransactionEnvelope) -> Admission {
        let c = Candidate::new(self, env);
        if self.receipt(&c.id).is_some()
            || self
                .queue
                .iter()
                .any(|q| q.hash(self.network_id()) == Ok(c.id))
        {
            return Admission::Duplicate(c.id);
        }
        let same = self
            .queue
            .iter()
            .position(|q| inner(q).tx.source_account.account_id() == c.from);
        if let Some(i) = same {
            let old = Candidate::new(self, self.queue[i].clone());
            if !matches!(c.envelope, TransactionEnvelope::TxFeeBump(_))
                || c.scaled(&old) < 10 * old.scaled(&c)
            {
                return Admission::TryAgainLater(c.id);
            }
        } else if self.queue.len() >= self.cfg.capacity as usize {
            return Admission::TryAgainLater(c.id);
        }
        if let Err(code) = c.validate(self) {
            return Admission::Error(c.id, result(code, c.price));
        }
        if let Some(i) = same {
            self.queue.remove(i);
        }
        self.queue.push(c.envelope);
        Admission::Pending(c.id)
    }
    pub fn submit(&mut self, env: TransactionEnvelope) -> EnvResult<Admission> {
        self.check_advance(1)?;
        let response = self.admit(env);
        if self.cfg.mode == CloseMode::Auto && matches!(response, Admission::Pending(_)) {
            self.commit();
        }
        Ok(response)
    }
    pub fn execute(&mut self, env: TransactionEnvelope) -> EnvResult<Receipt> {
        self.check_advance(1)?;
        let admission = self.admit(env);
        let Admission::Pending(id) = admission else {
            return Err(EnvError::Rejected(Box::new(admission)));
        };
        self.commit();
        self.receipt(&id).cloned().ok_or(EnvError::Deferred(id))
    }
}
