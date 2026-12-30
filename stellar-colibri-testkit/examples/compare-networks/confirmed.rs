//! Replay confirmed, self-contained classic transactions using their recorded before-images.
//! Only native payments and account creation are considered. No envelope is sent to an RPC.
use super::*;
use std::collections::BTreeMap;

fn simple(env: &TransactionEnvelope) -> Option<&'static str> {
    let TransactionEnvelope::Tx(tx) = env else {
        return None;
    };
    let [op] = tx.tx.operations.as_slice() else {
        return None;
    };
    if op.source_account.is_some() || tx.signatures.len() != 1 {
        return None;
    }
    match &op.body {
        OperationBody::CreateAccount(_) => Some("create account"),
        OperationBody::Payment(PaymentOp {
            asset: Asset::Native,
            ..
        }) => Some("native payment"),
        _ => None,
    }
}

fn classic(meta: &LedgerCloseMetaV2) -> impl Iterator<Item = &TransactionEnvelope> {
    let GeneralizedTransactionSet::V1(set) = &meta.tx_set;
    set.phases
        .iter()
        .filter_map(|p| match p {
            TransactionPhase::V0(components) => Some(components),
            _ => None,
        })
        .flatten()
        .flat_map(|component| {
            let TxSetComponent::TxsetCompTxsMaybeDiscountedFee(batch) = component;
            batch.txs.iter()
        })
}

fn replay(
    network: &NetworkConfig,
    preset: NetworkPreset,
    meta: &LedgerCloseMetaV2,
) -> Result<usize> {
    let header = &meta.ledger_header.header;
    let mut matches = 0;
    for tx in classic(meta) {
        let Some(operation) = simple(tx) else {
            continue;
        };
        let id = tx.hash(network.network_id())?;
        let recorded = meta
            .tx_processing
            .iter()
            .find(|p| p.result.transaction_hash.0 == id)
            .ok_or("transaction missing from processing records")?;
        let outcome = &recorded.result.result;
        if !matches!(outcome.result, TransactionResultResult::TxSuccess(_))
            || outcome.fee_charged != i64::from(header.base_fee)
        {
            continue;
        }
        let TransactionMeta::V4(ref m) = recorded.tx_apply_processing else {
            return Err("wrong metadata version".into());
        };
        let mut before = BTreeMap::new();
        let mut after = BTreeMap::new();
        for change in recorded
            .fee_processing
            .0
            .iter()
            .chain(&m.tx_changes_before.0)
            .chain(m.operations.iter().flat_map(|op| op.changes.0.iter()))
        {
            match change {
                LedgerEntryChange::State(e) => {
                    before.entry(e.to_key()).or_insert(e);
                }
                LedgerEntryChange::Created(e) | LedgerEntryChange::Updated(e) => {
                    after.insert(e.to_key(), e);
                }
                _ => {}
            }
        }
        // Exclude transactions that would also require earlier operations in this ledger.
        if before
            .values()
            .any(|e| e.last_modified_ledger_seq >= header.ledger_seq)
        {
            continue;
        }
        let env = StellarEnv::with_config(EnvConfig {
            preset: Some(preset),
            passphrase: network.passphrase().into(),
            sequence: header.ledger_seq - 1,
            timestamp: header.scp_value.close_time.0 - 1,
            close_seconds: 1,
            ..Default::default()
        })?;
        for entry in before.values() {
            env.put_entry((*entry).clone(), None)?;
        }
        let receipt = env.execute(tx.clone())?;
        assert_eq!(receipt.hash, id);
        assert_eq!(&receipt.result, outcome);
        assert_eq!(receipt.fee_changes, recorded.fee_processing);
        let TransactionMeta::V4(ref got) = receipt.meta else {
            panic!("wrong local metadata version")
        };
        assert_eq!(got.tx_changes_before, m.tx_changes_before);
        assert_eq!(got.events, m.events);
        assert_eq!(got.operations[0].events, m.operations[0].events);
        for (k, expected) in after {
            assert_eq!(
                env.entry(&k).as_ref(),
                Some(expected),
                "{operation} final entry"
            );
        }
        println!(
            "  Confirmed {operation} at {} matched its result, fee changes, events and final entries",
            header.ledger_seq
        );
        matches += 1;
        if matches == 2 {
            break;
        }
    }
    Ok(matches)
}

pub(super) async fn check(
    client: &Client,
    preset: NetworkPreset,
    latest: &Value,
    settings: &Settings,
) -> Result<()> {
    let LedgerCloseMeta::V2(meta) = decode(&latest["metadataXdr"])? else {
        return Err("protocol 30 metadata required".into());
    };
    let mut classic = replay(client.network(), preset, &meta)? > 0;
    let mut host = host::check(client, preset, settings, &meta).await?;
    let seq = meta.ledger_header.header.ledger_seq;
    let strict = std::env::args().any(|a| a == "--require-host");
    // A new rent sample applies to the *next* closed ledger. Never reuse it
    // for earlier host calls. Classic payments do not depend on rent.
    let mut next = seq;
    let classic_start = seq.saturating_sub(16).max(1);
    let host_start = (settings.sampled_at + 1).max(if strict {
        seq.saturating_sub(settings.period - 1)
    } else {
        classic_start
    });
    loop {
        let start = match (classic, host) {
            (true, true) => break,
            (false, true) => classic_start,
            (true, false) => host_start,
            (false, false) => classic_start.min(host_start),
        };
        if next <= start {
            break;
        }
        let limit = (next - start).min(2);
        next -= limit;
        let response = client
            .rpc()
            .request(
                "getLedgers",
                json!({"startLedger":next,"pagination":{"limit":limit}}),
            )
            .await?;
        for row in response["ledgers"]
            .as_array()
            .ok_or("missing confirmed ledgers")?
        {
            let LedgerCloseMeta::V2(meta) = decode(&row["metadataXdr"])? else {
                return Err("protocol 30 metadata required".into());
            };
            if !classic && meta.ledger_header.header.ledger_seq >= classic_start {
                classic = replay(client.network(), preset, &meta)? > 0;
            }
            if !host {
                host = host::check(client, preset, settings, &meta).await?;
            }
        }
    }
    if !classic {
        return Err(format!(
            "No eligible {preset:?} payment or account creation. Retry with newer ledgers."
        )
        .into());
    }
    if !host {
        let message = format!(
            "No self-contained {preset:?} asset contract group in this rent window. Retry with newer ledgers."
        );
        if strict {
            return Err(message.into());
        }
        println!("  Skipped confirmed host replay. {message}");
    }
    Ok(())
}
