use super::*;
use queue::bump;

fn congested(classic: u32, smart: u32, dex: Option<u32>) -> StellarEnv {
    with(EnvConfig {
        mode: CloseMode::Manual,
        preset: Some(NetworkPreset::Quickstart),
        surge: SurgeLimits {
            classic_operations: Some(classic),
            soroban_transactions: Some(smart),
            dex_operations: dex,
        },
        ..Default::default()
    })
}
fn bid(e: &StellarEnv, n: u8, ops: usize, fee: u32) -> TransactionEnvelope {
    let mut tx = build(e, n, vec![op(xlm(4, 1)); ops]);
    tx.fee = fee;
    sign(e, unsigned(tx), &[n])
}
fn submit(e: &StellarEnv, t: TransactionEnvelope) -> [u8; 32] {
    let Admission::Pending(id) = e.submit(t).unwrap() else {
        panic!("bid rejected")
    };
    id
}
fn prices(e: &StellarEnv) -> Vec<i64> {
    e.close_ledger()
        .unwrap()
        .iter()
        .map(|r| r.result.fee_charged)
        .collect()
}
fn last(e: &StellarEnv) -> TransactionSetV1 {
    let raw = e.rpc("getLatestLedger", json!({})).unwrap();
    let LedgerCloseMeta::V2(m) = decode(raw["metadataXdr"].as_str().unwrap()).unwrap() else {
        panic!()
    };
    assert_eq!(hash(&m.tx_set), e.header().scp_value.tx_set_hash);
    let GeneralizedTransactionSet::V1(set) = m.tx_set;
    set
}
fn clone_disk(e: &StellarEnv) -> StellarEnv {
    Snapshot::from_json(&e.snapshot().to_json())
        .unwrap()
        .restore()
}

#[test]
fn exact_fit_gaps_and_bumps_match_protocol_30() {
    // The standalone reference used maxTxSetSize=4 and baseFee=100.
    let e = congested(4, 2, None);
    submit(&e, bid(&e, 1, 3, 2400));
    submit(&e, bid(&e, 2, 1, 400));
    assert_eq!(prices(&e), [300, 100]);

    let previous = account(&e, 2);
    let waiting = submit(&e, bid(&e, 2, 3, 1800));
    submit(&e, bid(&e, 1, 2, 1600));
    submit(&e, bid(&e, 3, 2, 600));
    assert_eq!(prices(&e), [600, 600]);
    assert_eq!(account(&e, 2), previous);
    assert_eq!(e.header().base_fee, 100);
    assert!(e.receipt(&waiting).is_none());
    let twin = clone_disk(&e);
    assert_eq!(last(&e), last(&twin));
    assert_eq!(prices(&e), [300]);
    assert_eq!(prices(&twin), [300]);
    assert!(e.receipt(&waiting).unwrap().is_success());

    let boosted = bump(&e, &bid(&e, 1, 1, 100), 4, 1800);
    submit(&e, boosted);
    submit(&e, bid(&e, 2, 2, 1000));
    submit(&e, bid(&e, 3, 2, 400));
    assert_eq!(prices(&e), [1000, 1000]);
    let TransactionPhase::V0(components) = &last(&e).phases[0] else {
        panic!()
    };
    let TxSetComponent::TxsetCompTxsMaybeDiscountedFee(c) = &components[0];
    assert_eq!(c.base_fee, Some(500));
    assert_eq!(c.txs.len(), 2);
    assert_eq!(
        e.rpc("getFeeStats", json!({})).unwrap()["inclusionFee"]["max"],
        "500"
    );
    assert_eq!(prices(&e), [200]);
}

#[test]
fn deferred_execution_price_rounding_ties_and_fee_replacement() {
    let e = congested(2, 2, None);
    rejected(&e, bid(&e, 1, 3, 5000), Tr::TxMalformed);
    let old = bid(&e, 1, 1, 100);
    submit(&e, old.clone());
    assert!(matches!(
        e.submit(bump(&e, &old, 4, 1999)),
        Ok(Admission::TryAgainLater(_))
    ));
    let boosted = bump(&e, &old, 4, 2001);
    let winner = submit(&e, boosted);
    let waiting = bid(&e, 2, 1, 1000);
    let Err(EnvError::Deferred(hash)) = e.execute(waiting.clone()) else {
        panic!()
    };
    assert_eq!(e.receipt(&winner).unwrap().result.fee_charged, 2000);
    assert_eq!(e.pending(), std::slice::from_ref(&waiting));
    assert_eq!(e.submit(waiting).unwrap(), Admission::Duplicate(hash));
    assert_eq!(prices(&e), [100]);
    let mut ids = vec![];
    for n in [3, 1, 2] {
        ids.push(submit(&e, bid(&e, n, 1, 1000)));
    }
    let close = e.close_ledger().unwrap();
    assert_eq!(close.iter().map(|r| r.hash).collect::<Vec<_>>(), ids[..2]);
    assert_eq!(prices(&e), [100]);
    assert_eq!(e.receipt(&ids[2]).unwrap().index, 1);
}

fn offer_bid(e: &StellarEnv, n: u8, count: usize, fee: u32) -> TransactionEnvelope {
    let sell = Op::ManageSellOffer(ManageSellOfferOp {
        selling: Asset::Native,
        buying: usd(),
        amount: 10,
        price: Price { n: 1, d: 1 },
        offer_id: 0,
    });
    let mut tx = build(e, n, vec![op(sell); count]);
    tx.fee = fee;
    sign(e, unsigned(tx), &[n])
}

#[test]
fn dex_capacity_only_prices_the_restricted_lane() {
    let e = congested(9, 2, Some(1));
    for n in [2, 3] {
        issue(&e, n, usd(), 11);
    }
    rejected(&e, offer_bid(&e, 2, 2, 900), Tr::TxMalformed);
    submit(&e, offer_bid(&e, 2, 1, 800));
    submit(&e, offer_bid(&e, 3, 1, 500));
    submit(&e, bid(&e, 1, 1, 700));
    let receipts = e.close_ledger().unwrap();
    assert!(receipts.iter().all(Receipt::is_success));
    assert_eq!(receipts[0].result.fee_charged, 800);
    assert_eq!(receipts[1].result.fee_charged, 100);
    let TransactionPhase::V0(c) = &last(&e).phases[0] else {
        panic!()
    };
    assert_eq!(c.len(), 2);
    assert_eq!(prices(&e), [100]);
}

fn upload_bid(e: &StellarEnv, n: u8, tag: u8, fee: u32, cpu: u32) -> TransactionEnvelope {
    let mut wasm = contracts::COUNTER.to_vec();
    wasm.extend_from_slice(&[0, 3, 1, b'x', tag]);
    let (body, mut data) = contracts::prepared(e, contracts::upload(&wasm));
    if cpu != 0 {
        data.resources.instructions = cpu;
    }
    // Vary the resource allowance independently from the inclusion bid.
    data.resource_fee += i64::from(n) * 100_000;
    let mut tx = build(e, n, vec![op(body)]);
    tx.fee = data.resource_fee as u32 + fee;
    tx.ext = TransactionExt::V1(data);
    sign(e, unsigned(tx), &[n])
}

#[test]
fn shared_fee_payer_is_charged_for_both_host_calls_before_either_refund() {
    // Core counts the outer fee bump as an extra operation in each bid.
    let e = congested(1, 4, None);
    let start = account(&e, 4).balance;
    let mut charges = vec![];
    for n in [1, 2] {
        let inner = upload_bid(&e, n, n, 500, 0);
        let TransactionExt::V1(data) = tx::inner(&inner).tx.ext else {
            panic!()
        };
        charges.push(data.resource_fee + 2 * i64::from(e.header().base_fee));
        submit(&e, bump(&e, &inner, 4, 100_000_000));
    }
    let receipts = e.close_ledger().unwrap();
    assert_eq!(receipts.len(), 2);
    assert!(receipts.iter().all(Receipt::is_success));
    let balances = |changes: &LedgerEntryChanges| {
        let [
            LedgerEntryChange::State(before),
            LedgerEntryChange::Updated(after),
        ] = changes.0.as_slice()
        else {
            panic!()
        };
        let balance = |row: &LedgerEntry| {
            let LedgerEntryData::Account(a) = &row.data else {
                panic!()
            };
            assert_eq!(a.account_id, id(4));
            a.balance
        };
        (balance(before), balance(after))
    };
    let paid = start - charges[0] - charges[1];
    assert_eq!(
        balances(&receipts[0].fee_changes),
        (start, start - charges[0])
    );
    assert_eq!(
        balances(&receipts[1].fee_changes),
        (start - charges[0], paid)
    );
    let mut balance = paid;
    for (receipt, charge) in receipts.iter().zip(charges) {
        let refund = charge - receipt.result.fee_charged;
        assert!(refund > 0);
        assert_eq!(
            balances(&receipt.refund_changes),
            (balance, balance + refund)
        );
        balance += refund;
    }
    assert_eq!(account(&e, 4).balance, balance);
}

#[test]
fn rpc_soroban_bids_exclude_resource_fees_and_do_not_price_classic() {
    let e = congested(1, 2, None);
    let mut ids = vec![];
    for (n, bid) in [(1, 900), (2, 500), (3, 200)] {
        let t = upload_bid(&e, n, n, bid, 0);
        let ack = e
            .rpc("sendTransaction", json!({"transaction":b64(&t)}))
            .unwrap();
        assert_eq!(ack["status"], "PENDING");
        ids.push(ack["hash"].clone());
    }
    submit(&e, bid(&e, 4, 1, 800));
    let results = e.close_ledger().unwrap();
    assert!(results.iter().all(Receipt::is_success));
    assert_eq!(
        results
            .iter()
            .map(Receipt::inclusion_fee)
            .collect::<Vec<_>>(),
        [100, 500, 500]
    );
    assert!(results[1].result.fee_charged > 500);
    assert_eq!(
        e.rpc("getFeeStats", json!({})).unwrap()["sorobanInclusionFee"]["min"],
        "500"
    );
    assert_eq!(
        e.rpc("getTransaction", json!({"hash":ids[2]})).unwrap()["status"],
        "NOT_FOUND"
    );
    let TransactionPhase::V1(p) = &last(&clone_disk(&e)).phases[1] else {
        panic!()
    };
    assert_eq!(p.base_fee, Some(500));
    assert_eq!(e.close_ledger().unwrap()[0].inclusion_fee(), 100);
    assert_eq!(
        e.rpc("getTransaction", json!({"hash":ids[2]})).unwrap()["status"],
        "SUCCESS"
    );
}

fn limits(e: &StellarEnv, cpu: i64, groups: u32) {
    use ConfigSettingEntry as C;
    use ConfigSettingId as I;
    let Some(C::ContractComputeV0(mut v)) = e.setting(I::ContractComputeV0) else {
        panic!()
    };
    v.ledger_max_instructions = cpu;
    e.configure(C::ContractComputeV0(v)).unwrap();
    let Some(C::ContractParallelComputeV0(mut v)) = e.setting(I::ContractParallelComputeV0) else {
        panic!()
    };
    v.ledger_max_dependent_tx_clusters = groups;
    e.configure(C::ContractParallelComputeV0(v)).unwrap();
}

#[test]
fn soroban_individual_ledger_ceiling_and_in_flight_limits() {
    use ConfigSettingEntry as C;
    use ConfigSettingId as I;
    let e = congested(3, 3, None);
    let t = upload_bid(&e, 1, 1, 900, 2_000_000);
    let Some(C::ContractLedgerCostV0(mut cost)) = e.setting(I::ContractLedgerCostV0) else {
        panic!()
    };
    let old = cost.clone();
    cost.ledger_max_write_bytes = 1;
    e.configure(C::ContractLedgerCostV0(cost.clone())).unwrap();
    rejected(&e, t.clone(), Tr::TxSorobanInvalid);
    e.configure(C::ContractLedgerCostV0(old.clone())).unwrap();
    limits(&e, 1_999_999, 2);
    rejected(&e, t.clone(), Tr::TxSorobanInvalid);
    limits(&e, 2_100_000, 0);
    rejected(&e, t.clone(), Tr::TxSorobanInvalid);
    limits(&e, 2_100_000, 2);
    submit(&e, t);
    assert!(e.configure(C::ContractLedgerCostV0(cost)).is_err());
    assert_eq!(
        e.setting(I::ContractLedgerCostV0),
        Some(C::ContractLedgerCostV0(old.clone()))
    );
    e.configure(C::ContractLedgerCostV0(ConfigSettingContractLedgerCostV0 {
        ledger_max_write_ledger_entries: 1,
        ..old
    }))
    .unwrap();
    submit(&e, upload_bid(&e, 2, 2, 600, 2_000_000));
    assert_eq!(e.close_ledger().unwrap()[0].inclusion_rate, 900);
    assert_eq!(e.close_ledger().unwrap()[0].inclusion_rate, 100);
}

#[test]
fn dependent_writes_share_the_instruction_budget() {
    let e = congested(5, 8, None);
    limits(&e, 10_000_000, 2);
    for (n, tag) in [(1, 1), (2, 1), (3, 2)] {
        submit(
            &e,
            upload_bid(&e, n, tag, 1000 - 100 * u32::from(n), 6_000_000),
        );
    }
    let results = e.close_ledger().unwrap();
    assert_eq!(results.len(), 2);
    assert!(
        results
            .iter()
            .all(|r| r.is_success() && r.inclusion_rate == 700)
    );
    assert_eq!(results[0].placement, (0, 0));
    assert_eq!(results[1].placement, (0, 1));
    assert_eq!(last(&e), last(&clone_disk(&e)));
    let TransactionPhase::V1(p) = &last(&e).phases[1] else {
        panic!()
    };
    assert_eq!(p.execution_stages[0].0.len(), 2);
    assert_eq!(e.close_ledger().unwrap()[0].inclusion_rate, 100);
}

#[test]
fn independent_writes_can_repack_fragmented_clusters() {
    let e = congested(2, 8, None);
    limits(&e, 10_000_000, 2);
    for (n, weight) in [(1, 4), (2, 4), (3, 6), (4, 6)] {
        submit(
            &e,
            upload_bid(&e, n, n, 1000 - 100 * u32::from(n), weight * 1_000_000),
        );
    }
    let results = e.close_ledger().unwrap();
    assert_eq!(results.len(), 4);
    assert!(
        results
            .iter()
            .all(|r| r.is_success() && r.inclusion_rate == 100)
    );
    for n in 1..=4 {
        submit(
            &e,
            upload_bid(&e, n, n + 4, 1000 - 100 * u32::from(n), 7_000_000),
        );
    }
    let results = e.close_ledger().unwrap();
    assert_eq!(results.len(), 2);
    assert!(
        results
            .iter()
            .all(|r| r.is_success() && r.inclusion_rate == 800)
    );
    assert_eq!(e.close_ledger().unwrap().len(), 2);
}

#[test]
fn fee_bump_uses_inner_size_for_soroban_fees() {
    let e = with(EnvConfig {
        preset: Some(NetworkPreset::Mainnet),
        ..Default::default()
    });
    let t = upload_bid(&e, 1, 9, 500, 0);
    let plain = e.fork().execute(t.clone()).unwrap();
    let wrapped = e.execute(bump(&e, &t, 4, 100_000_000)).unwrap();
    assert!(wrapped.is_success());
    assert_eq!(plain.host_metrics(), wrapped.host_metrics());
    assert_eq!(
        plain.meta_v4().unwrap().soroban_meta,
        wrapped.meta_v4().unwrap().soroban_meta
    );
    assert_eq!(wrapped.result.fee_charged, plain.result.fee_charged + 100);
}

fn dependent(e: &StellarEnv, writer: u8, reader: u8) -> TransactionEnvelope {
    let first = upload_bid(e, writer, writer, 900, 0);
    let TransactionExt::V1(data) = tx::inner(&first).tx.ext else {
        panic!()
    };
    let mut second = tx::inner(&upload_bid(e, reader, reader, 500, 3_000_000)).tx;
    let TransactionExt::V1(ref mut next) = second.ext else {
        panic!()
    };
    next.resources.footprint.read_only = data.resources.footprint.read_write;
    sign(e, unsigned(second), &[reader])
}

#[test]
fn earlier_write_and_later_read_share_a_cluster_even_after_repacking() {
    let e = congested(3, 8, None);
    limits(&e, 10_000_000, 2);
    // The first bin holds 4+5 million instructions. The reader's 3 million
    // must move with the writer to fit alongside the independent 5 and 4.
    let mut ids = Vec::new();
    for (n, cpu) in [(1, 4), (2, 5), (3, 4)] {
        ids.push(submit(
            &e,
            upload_bid(&e, n, n, 1000 - 100 * u32::from(n), cpu * 1_000_000),
        ));
    }
    let reader = submit(&e, dependent(&e, 1, 4));
    let receipts = e.close_ledger().unwrap();
    assert_eq!(receipts.len(), 4);
    let placement = |id| e.receipt(&id).unwrap().placement;
    assert_eq!(placement(ids[0]), placement(reader));
    assert_ne!(placement(ids[1]), placement(reader));
    assert_eq!(placement(ids[1]), placement(ids[2]));
    assert!(receipts.iter().all(Receipt::is_success));

    let e = congested(3, 8, None);
    limits(&e, 10_000_000, 2);
    submit(&e, upload_bid(&e, 1, 1, 900, 3_000_000));
    submit(&e, dependent(&e, 1, 2));
    let receipts = e.close_ledger().unwrap();
    assert_eq!(receipts.len(), 2);
    assert_eq!(receipts[0].placement, receipts[1].placement);
    assert!(receipts.iter().all(Receipt::is_success));
}
