use super::*;
use ledger::Block;

fn metric(d: &DiagnosticEvent) -> Option<(String, u64)> {
    let ContractEventBody::V0(body) = &d.event.body;
    let [ScVal::Symbol(prefix), ScVal::Symbol(name)] = body.topics.as_slice() else {
        return None;
    };
    if prefix.0.as_slice() != b"core_metrics" {
        return None;
    }
    match (&d.event.type_, &d.event.contract_id, &body.data) {
        (ContractEventType::Diagnostic, None, ScVal::U64(value)) => {
            Some((name.0.to_utf8_string_lossy(), *value))
        }
        _ => None,
    }
}

impl Receipt {
    /// Return deterministic Core counters for an included host invocation.
    ///
    /// For example, `cpu_insn` and `mem_byte` measure actual instructions and memory
    /// bytes. The transaction's requested resources include a safety margin and
    /// may be larger. Failed invocations can report partial usage. Classic
    /// operations, TTL maintenance and receipts without counters return an empty map.
    pub fn host_metrics(&self) -> BTreeMap<String, u64> {
        self.meta_v4()
            .into_iter()
            .flat_map(|m| m.diagnostic_events.iter())
            .filter_map(metric)
            .collect()
    }

    pub(crate) fn processing(&self) -> TransactionResultMetaV1 {
        TransactionResultMetaV1 {
            result: TransactionResultPair {
                transaction_hash: Hash(self.hash),
                result: self.result.clone(),
            },
            fee_processing: self.fee_changes.clone(),
            tx_apply_processing: self.meta.clone(),
            post_tx_apply_fee_processing: self.refund_changes.clone(),
            ..Default::default()
        }
    }
    pub(crate) fn meta_v4(&self) -> EnvResult<&TransactionMetaV4> {
        match &self.meta {
            TransactionMeta::V4(m) => Ok(m),
            _ => Err(invalid("expected protocol 30 metadata")),
        }
    }
    pub(crate) fn tag_inner(&self, v: &mut Value) {
        match &self.result.result {
            TransactionResultResult::TxFeeBumpInnerSuccess(r)
            | TransactionResultResult::TxFeeBumpInnerFailed(r) => {
                v["innerTxHash"] = hex::encode(r.transaction_hash.0).into()
            }
            _ => {}
        }
    }
    pub(crate) fn json(&self) -> EnvResult<Value> {
        let m = self.meta_v4()?;
        let events: Vec<Vec<_>> = m
            .operations
            .iter()
            .map(|o| o.events.iter().map(b64).collect())
            .collect();
        let status = if self.is_success() {
            "SUCCESS"
        } else {
            "FAILED"
        };
        let mut v = json!({"status":status,
            "txHash":hex::encode(self.hash),"ledger":self.ledger, "createdAt":self.created_at.to_string(),
            "applicationOrder":self.index,"feeBump":matches!(self.envelope,TransactionEnvelope::TxFeeBump(_)),
            "envelopeXdr":b64(&self.envelope),"resultXdr":b64(&self.result),"resultMetaXdr":b64(&self.meta),
            "diagnosticEventsXdr":m.diagnostic_events.iter().map(b64).collect::<Vec<_>>(),
            "events":{"transactionEventsXdr":m.events.iter().map(b64).collect::<Vec<_>>()}});
        if !events.is_empty() {
            v["events"]["contractEventsXdr"] = json!(events);
        }
        self.tag_inner(&mut v);
        Ok(v)
    }
}

fn txset(header: &LedgerHeader, receipts: &[Receipt]) -> GeneralizedTransactionSet {
    let mut classic = BTreeMap::<_, Vec<_>>::new();
    let mut smart = BTreeMap::<_, BTreeMap<_, Vec<_>>>::new();
    let mut base_fee = Some(i64::from(header.base_fee));
    for r in receipts {
        if matches!(tx::inner(&r.envelope).tx.ext, TransactionExt::V1(_)) {
            base_fee = Some(r.inclusion_rate);
            let (stage, bin) = r.placement;
            smart
                .entry(stage)
                .or_default()
                .entry(bin)
                .or_default()
                .push(r.envelope.clone());
        } else {
            classic
                .entry(r.inclusion_rate)
                .or_default()
                .push(r.envelope.clone());
        }
    }
    let components = classic
        .into_iter()
        .map(|(price, txs)| {
            TxSetComponent::TxsetCompTxsMaybeDiscountedFee(TxSetComponentTxsMaybeDiscountedFee {
                base_fee: Some(price),
                txs: list(txs),
            })
        })
        .collect();
    let stages = smart
        .into_values()
        .map(|stage| {
            ParallelTxExecutionStage(list(
                stage
                    .into_values()
                    .map(|txs| DependentTxCluster(list(txs)))
                    .collect(),
            ))
        })
        .collect();
    GeneralizedTransactionSet::V1(TransactionSetV1 {
        previous_ledger_hash: header.previous_ledger_hash.clone(),
        phases: list(vec![
            TransactionPhase::V0(list(components)),
            TransactionPhase::V1(ParallelTxsComponent {
                base_fee,
                execution_stages: list(stages),
            }),
        ]),
    })
}
impl Block {
    pub fn json(&self) -> Value {
        let h = &self.header;
        let meta = LedgerCloseMeta::V2(LedgerCloseMetaV2 {
            ledger_header: h.clone(),
            tx_set: txset(&h.header, &self.receipts),
            tx_processing: list(self.receipts.iter().map(Receipt::processing).collect()),
            evicted_keys: list(self.evicted.clone()),
            ..Default::default()
        });
        json!({"sequence":h.header.ledger_seq,"hash":hex::encode(h.hash.0),"ledgerCloseTime":h.header.scp_value.close_time.0.to_string(),
            "headerXdr":b64(h),"metadataXdr":b64(&meta)})
    }
}
impl State {
    pub fn finish_block(&mut self, receipts: &[Receipt], evicted: Vec<LedgerKey>) {
        let h = &mut self.book.header;
        h.scp_value.tx_set_hash = hash(&txset(h, receipts));
        h.tx_set_result_hash = hash(&TransactionResultSet {
            results: list(receipts.iter().map(|r| r.processing().result).collect()),
        });
        let block = Block {
            header: self.book.history_entry(),
            receipts: receipts.to_vec(),
            evicted,
        };
        self.chain.push_back(Arc::new(block));
        while self.chain.len() > self.cfg.history as usize {
            self.chain.pop_front();
        }
    }
}
