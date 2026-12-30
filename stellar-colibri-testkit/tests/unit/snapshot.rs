use super::*;
use crate::env::tests::{contract_data, env, ok, xlm};

fn image() -> Image {
    let e = env();
    e.put_entry(contract_data(ContractDataDurability::Temporary), Some(1))
        .unwrap();
    e.put_entry(contract_data(ContractDataDurability::Persistent), Some(7))
        .unwrap();
    let r = ok(&e, 1, xlm(2, 10));
    let mut file: File = serde_json::from_str(&e.snapshot().to_json()).unwrap();
    file.state.pending.push(b64(&r.envelope));
    file.state
}

// Recompute the checksum like a different producer of the same schema. The decoder
// must validate the actual XDR and relationships even when the checksum is good.
fn reject(mutator: impl FnOnce(&mut Image)) {
    let mut state = image();
    mutator(&mut state);
    let file = File {
        version: VERSION,
        checksum: state.checksum(),
        state,
    };
    let body = serde_json::to_string(&file).unwrap();
    assert!(Snapshot::from_json(&body).is_err())
}
fn header(f: impl FnOnce(&mut LedgerHeader)) {
    reject(|s| {
        let mut h: LedgerHeader = decode(&s.header).unwrap();
        f(&mut h);
        s.header = b64(&h);
    })
}
fn receipt(f: impl FnOnce(&mut TransactionResultMetaV1)) {
    reject(|s| {
        let field = &mut s.history[1].transactions[0].1;
        let mut r = decode(field).unwrap();
        f(&mut r);
        *field = b64(&r);
    })
}
#[test]
fn snapshot_settings_bounds_and_entry_shapes() {
    reject(|s| s.config.close_seconds = 0);
    reject(|s| s.config.base_fee += 1);
    reject(|s| s.config.base_reserve += 1);
    reject(|s| s.config.surge.classic_operations = Some(42));
    reject(|s| s.config.history = 1);
    reject(|s| s.header.clear());
    header(|h| h.ledger_version = 29);
    header(|h| h.ledger_seq = 0);
    header(|h| h.ledger_seq = u32::MAX);
    reject(|s| s.entries[0].clear());
    reject(|s| s.entries.push(s.entries[0].clone()));
    reject(|s| s.entries.clear());
    reject(|s| {
        s.entries.retain(|x| {
            !matches!(
                decode::<LedgerEntry>(x).unwrap().data,
                LedgerEntryData::Ttl(_)
            )
        })
    });
    reject(|s| {
        let mut e = decode::<LedgerEntry>(&s.entries[0]).unwrap();
        e.last_modified_ledger_seq = 10;
        s.entries[0] = b64(&e)
    });
    reject(|s| s.pending[0].clear());
    reject(|s| s.pending.resize(101, s.pending[0].clone()));
    reject(|s| s.pending[0] = b64(&TransactionEnvelope::default()));
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("missing.json");
    assert!(Snapshot::load(&missing).is_err());
}

#[test]
fn snapshot_history_chain_and_receipts() {
    reject(|s| s.history.clear());
    reject(|s| s.history[0].header.clear());
    reject(|s| s.history[1].evicted[0].clear());
    reject(|s| s.history[1].transactions[0].0.clear());
    reject(|s| s.history[1].transactions[0].1.clear());
    reject(|s| s.history[0].header = b64(&LedgerHeaderHistoryEntry::default()));
    reject(|s| {
        let mut h: LedgerHeaderHistoryEntry = decode(&s.history[1].header).unwrap();
        h.header.previous_ledger_hash = Hash([45; 32]);
        h.hash = hash(&h.header);
        s.history[1].header = b64(&h);
    });
    receipt(|m| m.result.transaction_hash = Hash([3; 32]));
    receipt(|m| m.tx_apply_processing = TransactionMeta::V0(Default::default()));
}

#[test]
fn early_snapshots_retain_their_classic_operation_limit() {
    let mut s = image();
    s.config.capacity = 25;
    let mut header: LedgerHeader = decode(&s.header).unwrap();
    header.max_tx_set_size = 25;
    s.header = b64(&header);
    let file = File {
        version: VERSION,
        checksum: s.checksum(),
        state: s,
    };
    let snapshot = Snapshot::from_json(&serde_json::to_string(&file).unwrap()).unwrap();
    let env = snapshot.restore();
    assert_eq!(env.config().surge.classic_operations, Some(25));
    assert_eq!(env.config().capacity, 25);
    let check = Snapshot::from_json(&snapshot.to_json()).unwrap().restore();
    assert_eq!(env.config(), check.config());
    reject(|s| s.config.capacity = 25 + 20000);
}

#[test]
fn invalid_price_and_impossible_queued_bids_do_not_restore() {
    reject(|s| {
        s.history[1].pricing.insert(0, (1, (0, 0)));
    });
    reject(|s| {
        s.history[1].pricing.insert(1, (200, (0, 0)));
    });
    reject(|s| {
        let mut tx: TransactionEnvelope = decode(&s.pending[0]).unwrap();
        let TransactionEnvelope::Tx(ref mut env) = tx else {
            panic!()
        };
        let mut header: LedgerHeader = decode(&s.header).unwrap();
        header.max_tx_set_size = 1;
        s.config.surge.classic_operations = Some(1);
        s.header = b64(&header);
        env.tx.operations = vec![env.tx.operations[0].clone(); 2].try_into().unwrap();
        s.pending[0] = b64(&tx);
    });
}
