use super::*;

pub(crate) type OpResult = Result<OperationResultTr, Box<OperationResult>>;
pub(crate) fn bad(tr: OperationResultTr) -> Box<OperationResult> {
    Box::new(OperationResult::OpInner(tr))
}

pub(crate) struct Execution {
    pub book: Book,
    pub sponsors: BTreeMap<AccountId, AccountId>,
    pub tx: Transaction,
    pub index: u32,
    pub network: [u8; 32],
    pub seed: [u8; 32],
    pub events: Vec<ContractEvent>,
    pub diagnostics: Vec<DiagnosticEvent>,
    pub value: Option<ScVal>,
    pub costs: SorobanTransactionMetaExtV1,
}

impl Execution {
    fn new(s: &State, c: &Candidate, index: u32) -> Self {
        let mut seed = s.cfg.seed.to_vec();
        seed.extend(s.book.seq().to_be_bytes());
        seed.extend(index.to_be_bytes());
        let mut costs = SorobanTransactionMetaExtV1::default();
        if let TransactionExt::V1(d) = &c.v1.tx.ext {
            costs.total_non_refundable_resource_fee_charged =
                soroban::fixed_fee(&s.book, d, &c.v1.tx, c.metered_size());
        }
        Self {
            book: s.book.clone(),
            sponsors: BTreeMap::new(),
            tx: c.v1.tx.clone(),
            index: 0,
            network: s.network_id(),
            seed: digest(seed),
            events: vec![],
            diagnostics: vec![],
            value: None,
            costs,
        }
    }
    fn run(&mut self, op: &Operation) -> OpResult {
        let id = source(op, &self.tx);
        if self.book.account(&id).is_none() {
            return Err(Box::new(OperationResult::OpNoAccount));
        }
        if smart(op) {
            soroban::execute(self, &id, &op.body)
        } else {
            classic::apply(self, &id, &op.body)
        }
    }
    fn operations(&mut self, meta: &mut TransactionMetaV4) -> Tr {
        let mut results = vec![];
        let mut operations = vec![];
        for (i, op) in self.tx.operations.clone().iter().enumerate() {
            self.index = i as u32;
            let previous = self.book.clone();
            match self.run(op) {
                Ok(tr) => results.push(OperationResult::OpInner(tr)),
                Err(failure) => {
                    results.push(*failure);
                    return Tr::TxFailed(list(results));
                }
            }
            operations.push(OperationMetaV2 {
                changes: self.book.changes(&previous),
                events: list(std::mem::take(&mut self.events)),
                ..Default::default()
            });
        }
        if !self.sponsors.is_empty() {
            return Tr::TxBadSponsorship;
        }
        meta.operations = list(operations);
        Tr::TxSuccess(list(results))
    }
    fn finalize(self, meta: &mut TransactionMetaV4, book: &mut Book, ok: bool) -> i64 {
        if ok {
            *book = self.book;
        }
        if let TransactionExt::V1(d) = self.tx.ext {
            let mut c = self.costs;
            if !ok {
                c.total_refundable_resource_fee_charged = 0;
                c.rent_fee_charged = 0;
            }
            let charged = c
                .total_non_refundable_resource_fee_charged
                .saturating_add(c.total_refundable_resource_fee_charged);
            meta.soroban_meta = Some(SorobanTransactionMetaV2 {
                ext: SorobanTransactionMetaExt::V1(c),
                return_value: self.value.filter(|_| ok),
            });
            meta.diagnostic_events = list(self.diagnostics);
            d.resource_fee.saturating_sub(charged).max(0)
        } else {
            0
        }
    }
}
impl Book {
    pub fn sequence(&mut self, mut a: AccountEntry, seq: SequenceNumber) {
        a.seq_num = seq;
        let mut ext = v2(&a);
        ext.ext = AccountEntryExtensionV2Ext::V3(AccountEntryExtensionV3 {
            seq_ledger: self.seq(),
            seq_time: TimePoint(self.now()),
            ..Default::default()
        });
        extension(&mut a, ext);
        self.put(LedgerEntryData::Account(a));
    }
    fn charge(&mut self, payer: &AccountId, amount: i64) -> (i64, LedgerEntryChanges) {
        let before = self.clone();
        let Some(mut a) = self.account(payer) else {
            return (0, Default::default());
        };
        let actual = amount
            .min(a.balance)
            .max(a.balance.saturating_sub(i64::MAX));
        a.balance -= actual;
        self.header.fee_pool = self.header.fee_pool.saturating_add(actual);
        self.put(LedgerEntryData::Account(a));
        (actual, self.changes(&before))
    }
}
pub(super) fn bumped(inner_id: [u8; 32], r: Tr) -> Tr {
    let ok = matches!(r, Tr::TxSuccess(_));
    // The two result unions share all inner discriminants and payload encodings.
    let result =
        InnerTransactionResultResult::from_xdr(bytes(&r), Limits::none()).expect("inner result");
    let pair = InnerTransactionResultPair {
        transaction_hash: Hash(inner_id),
        result: InnerTransactionResult {
            result,
            ..Default::default()
        },
    };
    if ok {
        Tr::TxFeeBumpInnerSuccess(pair)
    } else {
        Tr::TxFeeBumpInnerFailed(pair)
    }
}
struct Paid {
    candidate: Candidate,
    fee: i64,
    changes: LedgerEntryChanges,
}
impl Paid {
    fn process(self, s: &mut State, index: u32) -> (Receipt, AccountId, i64) {
        let c = self.candidate;
        let mut meta = TransactionMetaV4::default();
        if self.fee != 0 {
            meta.events = list(vec![classic::fee_event(
                s.network_id(),
                &c.payer,
                self.fee,
                TransactionEventStage::BeforeAllTxs,
            )]);
        }
        let code = s.consume(&c, &mut meta, self.fee);
        let mut run = Execution::new(s, &c, index);
        let mut outcome = match code {
            Ok(()) => run.operations(&mut meta),
            Err(reason) => reason,
        };
        let refund = run
            .finalize(&mut meta, &mut s.book, matches!(outcome, Tr::TxSuccess(_)))
            .min(self.fee);
        if matches!(c.envelope, TransactionEnvelope::TxFeeBump(_)) {
            outcome = bumped(c.inner_id, outcome)
        }
        let r = Receipt {
            hash: c.id,
            inclusion_rate: c.price / i64::from(c.count),
            placement: c.placement,
            envelope: c.envelope,
            ledger: s.book.seq(),
            created_at: s.book.now(),
            index,
            result: result(outcome, self.fee),
            meta: TransactionMeta::V4(meta),
            fee_changes: self.changes,
            refund_changes: Default::default(),
        };
        (r, c.payer, refund)
    }
}
impl State {
    fn outer_changes(&mut self, c: &Candidate) -> Vec<LedgerEntryChange> {
        if !matches!(c.envelope, TransactionEnvelope::TxFeeBump(_)) {
            return Vec::new();
        }
        let previous = self.book.clone();
        let Some(payer) = previous.entries.get(&ledger::account_key(&c.payer)) else {
            return Vec::new();
        };
        self.book.consume_preauth(&c.payer, c.id);
        let changes = self.book.changes(&previous);
        if !changes.0.is_empty() {
            return changes.0.to_vec();
        }
        // Core records the outer fee-source write before processing the inner
        // envelope, including when no one-time signer needed removal.
        vec![
            LedgerEntryChange::State(payer.clone()),
            LedgerEntryChange::Updated(payer.clone()),
        ]
    }

    fn consume(
        &mut self,
        c: &Candidate,
        meta: &mut TransactionMetaV4,
        charged: i64,
    ) -> Result<(), Tr> {
        let authorization = self.book.clone();
        let mut changes = self.outer_changes(c);
        let old = self.book.clone();
        let a = self.book.account(&c.from).ok_or(Tr::TxNoAccount)?;
        let check = auth::preconditions(&c.v1.tx, &a, &old);
        if a.seq_num < c.v1.tx.seq_num {
            self.book.sequence(a.clone(), c.v1.tx.seq_num.clone());
        }
        self.book.consume_preauth(&c.from, c.inner_id);
        for op in &c.v1.tx.operations {
            if let Some(src) = &op.source_account {
                self.book
                    .consume_preauth(&src.clone().account_id(), c.inner_id);
            }
        }
        changes.extend(self.book.changes(&old).0.to_vec());
        meta.tx_changes_before = LedgerEntryChanges(list(changes));
        check?;
        if c.bid.saturating_sub(c.resource) < c.price {
            return Err(Tr::TxInsufficientFee);
        }
        if charged < c.price.saturating_add(c.resource) {
            return Err(Tr::TxInsufficientBalance);
        }
        auth::authorize(&authorization, c, &a).map(|_| ())
    }
    pub(crate) fn apply_queue(&mut self) -> Vec<Receipt> {
        let queue = self.select();
        let paid: Vec<_> = queue
            .into_iter()
            .map(|candidate| {
                let (fee, changes) = self.book.charge(
                    &candidate.payer,
                    candidate
                        .price
                        .saturating_add(candidate.resource)
                        .min(candidate.bid),
                );
                Paid {
                    candidate,
                    fee,
                    changes,
                }
            })
            .collect();
        let applied: Vec<_> = paid
            .into_iter()
            .enumerate()
            .map(|(i, p)| p.process(self, i as u32 + 1))
            .collect();
        applied
            .into_iter()
            .map(|(mut r, payer, refund)| {
                if refund > 0 {
                    let (amount, changes) = self.book.charge(&payer, -refund);
                    if amount != 0 {
                        let mut events = r.meta_v4().expect("generated receipt").events.to_vec();
                        events.push(classic::fee_event(
                            self.network_id(),
                            &payer,
                            amount,
                            TransactionEventStage::AfterAllTxs,
                        ));
                        let mut meta = r.meta_v4().expect("generated receipt").clone();
                        meta.events = list(events);
                        r.meta = TransactionMeta::V4(meta);
                    }
                    r.result.fee_charged += amount;
                    r.refund_changes = changes;
                }
                r
            })
            .collect()
    }
}
