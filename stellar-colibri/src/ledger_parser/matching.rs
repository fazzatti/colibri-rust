use super::*;
use crate::signer::transaction_hash_with_id;
use std::collections::BTreeMap;

/// Iterate in application order. Envelope order is deliberately independent.
fn records(
    meta: &LedgerCloseMeta,
) -> impl Iterator<Item = (&TransactionResultPair, &TransactionMeta)> {
    let (old, new): (&[TransactionResultMeta], &[TransactionResultMetaV1]) = match meta {
        LedgerCloseMeta::V0(v) => (&v.tx_processing, &[]),
        LedgerCloseMeta::V1(v) => (&v.tx_processing, &[]),
        LedgerCloseMeta::V2(v) => (&[], &v.tx_processing),
    };
    old.iter()
        .map(|v| (&v.result, &v.tx_apply_processing))
        .chain(new.iter().map(|v| (&v.result, &v.tx_apply_processing)))
}
fn phase_envelopes(phase: &TransactionPhase) -> impl Iterator<Item = &TransactionEnvelope> {
    let (components, stages): (&[TxSetComponent], &[ParallelTxExecutionStage]) = match phase {
        TransactionPhase::V0(items) => (items, &[]),
        TransactionPhase::V1(tasks) => (&[], &tasks.execution_stages),
    };
    let classic = components
        .iter()
        .flat_map(|TxSetComponent::TxsetCompTxsMaybeDiscountedFee(c)| c.txs.iter());
    let parallel = stages
        .iter()
        .flat_map(|stage| stage.0.iter().flat_map(|cluster| cluster.0.iter()));
    classic.chain(parallel)
}
/// Traverse legacy, sequential and parallel transaction sets in envelope order.
pub fn transaction_envelopes(meta: &LedgerCloseMeta) -> impl Iterator<Item = &TransactionEnvelope> {
    let (legacy, phases): (&[TransactionEnvelope], &[TransactionPhase]) = match meta {
        LedgerCloseMeta::V0(v) => (&v.tx_set.txs, &[]),
        LedgerCloseMeta::V1(v) => (&[], phases(&v.tx_set)),
        LedgerCloseMeta::V2(v) => (&[], phases(&v.tx_set)),
    };
    legacy.iter().chain(phases.iter().flat_map(phase_envelopes))
}
fn phases(GeneralizedTransactionSet::V1(set): &GeneralizedTransactionSet) -> &[TransactionPhase] {
    &set.phases
}
fn associate<'a>(
    hashes: impl Iterator<Item = &'a Hash>,
    envelopes: impl Iterator<Item = &'a TransactionEnvelope>,
    network: [u8; 32],
) -> Result<Vec<usize>> {
    let mut by_hash = BTreeMap::new();
    for (index, envelope) in envelopes.enumerate() {
        let key = transaction_hash_with_id(envelope, network).map_err(|e| LDP_015.caused_by(e))?;
        if by_hash.insert(key, index).is_some() {
            return Err(LDP_016.data(json!({"hash":hex::encode(key)})));
        }
    }
    let mut order = vec![];
    for hash in hashes {
        let i = by_hash
            .remove(&hash.0)
            .ok_or_else(|| LDP_017.data(json!({"hash":hex::encode(hash.0)})))?;
        order.push(i);
    }
    if !by_hash.is_empty() {
        return Err(LDP_018
            .data(json!({"hashes":by_hash.into_keys().map(hex::encode).collect::<Vec<_>>()})));
    }
    Ok(order)
}
/// Match envelopes to result hashes using the network passphrase, independent of set
/// order.
pub fn match_transaction_envelopes<'a>(
    hashes: &[Hash],
    envelopes: &'a [TransactionEnvelope],
    passphrase: &str,
) -> Result<Vec<&'a TransactionEnvelope>> {
    let id = network(Some(passphrase))?.expect("network provided");
    associate(hashes.iter(), envelopes.iter(), id)
        .map(|order| order.into_iter().map(|i| &envelopes[i]).collect())
}
impl Ledger {
    fn verified_order(&self, meta: &LedgerCloseMeta) -> Result<Option<&[usize]>> {
        let Some(id) = self.0.network else {
            return Ok(None);
        };
        self.0
            .order
            .get_or_init(|| {
                associate(
                    records(meta).map(|(pair, _)| &pair.transaction_hash),
                    transaction_envelopes(meta),
                    id,
                )
            })
            .as_deref()
            .map(Some)
            .map_err(Clone::clone)
    }
    /// Borrowing views share a single decoded ledger. The index stores offsets only.
    pub fn transactions(&self) -> Result<Vec<LedgerTransaction<'_>>> {
        let meta = self.meta()?;
        let matched = self
            .verified_order(meta)?
            .map(|order| (order, transaction_envelopes(meta).collect::<Vec<_>>()));
        Ok(records(meta)
            .enumerate()
            .map(|(index, (result, data))| {
                let envelope = matched.as_ref().map(|(order, env)| env[order[index]]);
                LedgerTransaction::view(self, index, result, data, envelope)
            })
            .collect())
    }
    /// Count applied transactions after any requested network association check.
    pub fn transaction_count(&self) -> Result<usize> {
        let meta = self.meta()?;
        self.verified_order(meta)?;
        Ok(records(meta).count())
    }
    /// Borrow a transaction in result order, returning `None` for an index past the end.
    pub fn get_transaction(&self, index: usize) -> Result<Option<LedgerTransaction<'_>>> {
        let meta = self.meta()?;
        let matched = self.verified_order(meta)?;
        Ok(records(meta).nth(index).map(|(result, data)| {
            let envelope = matched.and_then(|order| transaction_envelopes(meta).nth(order[index]));
            LedgerTransaction::view(self, index, result, data, envelope)
        }))
    }
}
