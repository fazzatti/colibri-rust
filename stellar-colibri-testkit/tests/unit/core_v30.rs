//! Independent XDR from the pinned standalone Core. The chain reuses its own
//! writes from one ledger to the next, including failed applications and TTLs.
use super::*;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../fixtures/core-v30.json")).unwrap()
}

fn xdr_field<T: ReadXdr>(row: &Value, field: &str) -> T {
    decode(row[field].as_str().unwrap()).unwrap()
}

fn seeded(case: &Value, mode: CloseMode, surge: SurgeLimits) -> StellarEnv {
    let env = StellarEnv::with_config(EnvConfig {
        preset: Some(NetworkPreset::Quickstart),
        sequence: serde_json::from_value(case["sequence"].clone()).unwrap(),
        timestamp: case["timestamp"].as_u64().unwrap(),
        close_seconds: 1,
        mode,
        surge,
        ..Default::default()
    })
    .unwrap();
    for row in case["before"].as_array().unwrap() {
        let entry = LedgerEntry {
            data: xdr_field(row, "xdr"),
            ext: xdr_field(row, "extXdr"),
            last_modified_ledger_seq: serde_json::from_value(row["lastModifiedLedgerSeq"].clone())
                .unwrap(),
        };
        assert_eq!(b64(&entry.to_key()), row["key"]);
        env.put_entry(
            entry,
            serde_json::from_value(row["liveUntilLedgerSeq"].clone()).unwrap(),
        )
        .unwrap();
    }
    env
}

// The order of independent changes within an operation is unspecified. Preserve
// the order of operations, fee changes, events and every other diagnostic.
fn canonical(record: &mut TransactionResultMetaV1) -> usize {
    let TransactionMeta::V4(m) = &mut record.tx_apply_processing else {
        panic!("protocol 30 required")
    };
    let mut ops = m.operations.to_vec();
    for op in &mut ops {
        let mut changes = op.changes.0.to_vec();
        changes.sort();
        op.changes.0 = list(changes);
    }
    m.operations = list(ops);
    let mut events = m.diagnostic_events.to_vec();
    let n = events.len();
    events.retain(|d| {
        let ContractEventBody::V0(body) = &d.event.body;
        !(d.event.contract_id.is_none()
            && d.event.type_ == ContractEventType::Diagnostic
            && matches!(body.topics.as_slice(), [ScVal::Symbol(prefix),ScVal::Symbol(name)]
                if prefix.0.as_slice() == b"core_metrics" && name.0.as_slice() == b"invoke_time_nsecs"))
    });
    let removed = n - events.len();
    m.diagnostic_events = list(events);
    removed
}

#[test]
fn signed_lifecycle_matches_fifteen_consecutive_core_ledgers() {
    let fixture = fixture();
    let chain = &fixture["chain"];
    let env = seeded(chain, CloseMode::Auto, SurgeLimits::default());
    let steps = chain["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 15);
    let mut previews = 0;
    for step in steps {
        let name = step["name"].as_str().unwrap();
        let LedgerCloseMeta::V2(close) = xdr_field(step, "metadata") else {
            panic!()
        };
        let h = close.ledger_header.header;
        assert_eq!(h.ledger_version, 30);
        assert_eq!(close.tx_processing.len(), 1);
        let mut expected = close.tx_processing[0].clone();
        let smart = step.get("draft").is_some();
        if smart {
            let preview = env.simulate(&xdr_field(step, "draft")).unwrap();
            for field in ["transactionData", "minResourceFee"] {
                assert_eq!(preview[field], step["simulation"][field], "{name} {field}");
            }
            previews += 1;
        }
        let receipt = env.execute(xdr_field(step, "signed")).unwrap();
        assert_eq!(receipt.ledger, h.ledger_seq, "{name}");
        assert_eq!(receipt.created_at, h.scp_value.close_time.0, "{name}");
        assert_eq!(
            receipt.host_metrics().len(),
            if smart { 18 } else { 0 },
            "{name}"
        );
        let mut local = receipt.processing();
        assert_eq!(canonical(&mut local), 0, "{name}");
        assert_eq!(canonical(&mut expected), usize::from(smart), "{name}");
        assert_eq!(local, expected, "{name}");
    }
    assert_eq!(previews, 4);
    let result = env
        .rpc("getLedgerEntries", json!({"keys": chain["keys"]}))
        .unwrap();
    let keyed = |rows: &Value| {
        rows.as_array()
            .unwrap()
            .iter()
            .map(|row| (row["key"].as_str().unwrap().to_owned(), row.clone()))
            .collect::<BTreeMap<_, _>>()
    };
    assert_eq!(keyed(&result["entries"]), keyed(&chain["after"]));
}

#[test]
fn mixed_auction_matches_actual_inclusion_ledger_and_charges() {
    let fixture = fixture();
    let auction = &fixture["auction"];
    let env = seeded(
        auction,
        CloseMode::Manual,
        SurgeLimits {
            classic_operations: Some(4),
            soroban_transactions: Some(2),
            ..Default::default()
        },
    );
    let bids = auction["bids"].as_array().unwrap();
    assert_eq!(bids.len(), 6);
    for bid in bids {
        let ack = env.submit(xdr_field(bid, "signed")).unwrap();
        assert!(matches!(ack, Admission::Pending(_)));
        assert_eq!(hex::encode(ack.hash()), bid["hash"]);
    }
    assert_eq!(env.close_ledger().unwrap().len(), 4);
    assert_eq!(env.close_ledger().unwrap().len(), 2);
    for bid in bids {
        let id: Hash = bid["hash"].as_str().unwrap().parse().unwrap();
        let receipt = env.receipt(&id.0).unwrap();
        assert_eq!(receipt.ledger, bid["ledger"]);
        assert_eq!(b64(&receipt.result), bid["result"]);
    }
}

#[test]
fn mainnet_shared_fee_payer_replays_both_transfers_and_their_ttl_changes() {
    let case: Value =
        serde_json::from_str(include_str!("../fixtures/mainnet-fee-payer.json")).unwrap();
    let sequence = serde_json::from_value::<u32>(case["ledger"].clone()).unwrap();
    let env = StellarEnv::with_config(EnvConfig {
        preset: Some(NetworkPreset::Mainnet),
        passphrase: stellar_colibri::NetworkConfig::mainnet()
            .passphrase()
            .into(),
        sequence: sequence - 1,
        timestamp: case["time"].as_u64().unwrap() - 1,
        close_seconds: 1,
        mode: CloseMode::Manual,
        ..Default::default()
    })
    .unwrap();
    // LedgerCloseMetaV2 carries the average that Core uses for rent, not the
    // history of samples. A constant window reproduces that price offline.
    let Some(ConfigSettingEntry::LiveSorobanStateSizeWindow(window)) =
        env.setting(ConfigSettingId::LiveSorobanStateSizeWindow)
    else {
        panic!()
    };
    let bytes = case["averageStateBytes"].as_u64().unwrap();
    env.configure(ConfigSettingEntry::LiveSorobanStateSizeWindow(list(
        vec![bytes; window.len()],
    )))
    .unwrap();
    for row in case["before"].as_array().unwrap() {
        let entry = xdr_field(row, "entry");
        if row.get("ttl").is_some() {
            env.put_entry_with_ttl(entry, xdr_field(row, "ttl"))
                .unwrap();
        } else {
            env.put_entry(entry, serde_json::from_value(row["until"].clone()).unwrap())
                .unwrap();
        }
    }
    let calls = case["calls"].as_array().unwrap();
    assert_eq!(calls.len(), 2);
    for call in calls {
        assert!(matches!(
            env.submit(xdr_field(call, "envelope")).unwrap(),
            Admission::Pending(_)
        ));
    }
    let receipts = env.close_ledger().unwrap();
    assert_eq!(receipts.len(), calls.len());
    for (call, receipt) in calls.iter().zip(receipts) {
        assert_eq!(receipt.ledger, sequence);
        assert_eq!(receipt.host_metrics().len(), 18);
        let mut actual = receipt.processing();
        let mut expected = xdr_field(call, "processing");
        assert_eq!(canonical(&mut actual), 0);
        assert_eq!(canonical(&mut expected), 1);
        assert_eq!(actual, expected);
    }
}
