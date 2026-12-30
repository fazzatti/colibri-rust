use super::*;
use ContractDataDurability::{Persistent, Temporary};
use InvokeHostFunctionResult as Host;
pub(super) const COUNTER: &[u8] =
    include_bytes!("../../../examples/contract/contract/counter.wasm");
const TOKEN: &[u8] = include_bytes!("../../../examples/sep41-token/contract/token.wasm");

pub(super) fn upload(code: &[u8]) -> HostFunction {
    HostFunction::UploadContractWasm(code.to_vec().try_into().unwrap())
}
fn invoke(f: HostFunction) -> Op {
    Op::InvokeHostFunction(InvokeHostFunctionOp {
        host_function: f,
        auth: Default::default(),
    })
}
fn call(c: &ScAddress, name: &str, args: Vec<ScVal>) -> HostFunction {
    HostFunction::InvokeContract(InvokeContractArgs {
        contract_address: c.clone(),
        function_name: ScSymbol(name.try_into().unwrap()),
        args: list(args),
    })
}
fn increment(c: &ScAddress) -> HostFunction {
    call(c, "increment", vec![ScVal::U32(3)])
}
fn simulation(e: &StellarEnv, f: HostFunction) -> Value {
    e.simulate(&unsigned(build(e, 1, vec![op(invoke(f))])))
        .unwrap()
}
fn data_from(v: &Value) -> SorobanTransactionData {
    assert!(v.get("error").is_none(), "{}", v["error"]);
    let d: SorobanTransactionData = decode(v["transactionData"].as_str().unwrap()).unwrap();
    assert_eq!(v["minResourceFee"], d.resource_fee.to_string());
    d
}
pub(super) fn prepared(e: &StellarEnv, f: HostFunction) -> (Op, SorobanTransactionData) {
    let v = simulation(e, f.clone());
    let d = data_from(&v);
    let auth = v["results"][0]["auth"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| decode(s.as_str().unwrap()).unwrap())
        .collect();
    (
        Op::InvokeHostFunction(InvokeHostFunctionOp {
            host_function: f,
            auth: list(auth),
        }),
        d,
    )
}
fn smart(e: &StellarEnv, b: Op, d: SorobanTransactionData) -> TransactionEnvelope {
    let mut t = build(e, 1, vec![op(b)]);
    t.fee += d.resource_fee.max(0) as u32;
    t.ext = TransactionExt::V1(d);
    sign(e, unsigned(t), &[1])
}
pub(super) fn apply(e: &StellarEnv, b: Op, d: SorobanTransactionData) -> Receipt {
    let t = smart(e, b, d);
    e.execute(t).unwrap()
}
fn execute(e: &StellarEnv, f: HostFunction) -> Receipt {
    let (o, d) = prepared(e, f);
    let r = apply(e, o, d);
    assert!(
        r.is_success(),
        "host result {:?} {:?}",
        r.result,
        r.meta_v4().unwrap().diagnostic_events
    );
    r
}
fn value(r: &Receipt) -> ScVal {
    r.meta_v4()
        .unwrap()
        .soroban_meta
        .as_ref()
        .unwrap()
        .return_value
        .clone()
        .unwrap()
}
fn deploy(e: &StellarEnv, code: &[u8], args: Vec<ScVal>) -> ScAddress {
    let hash = digest(code);
    let uploaded = execute(e, upload(code));
    let ScVal::Bytes(ScBytes(wasm)) = value(&uploaded) else {
        panic!()
    };
    assert_eq!(wasm.as_slice(), hash);
    let r = execute(
        e,
        HostFunction::CreateContractV2(CreateContractArgsV2 {
            contract_id_preimage: ContractIdPreimage::Address(ContractIdPreimageFromAddress {
                address: ScAddress::Account(id(1)),
                salt: Uint256([8; 32]),
            }),
            executable: ContractExecutable::Wasm(Hash(hash)),
            constructor_args: list(args),
        }),
    );
    let ScVal::Address(c) = value(&r) else {
        panic!()
    };
    c
}
fn failed_smart(e: &StellarEnv, body: Op, d: SorobanTransactionData) -> R {
    let r = apply(e, body, d);
    let Tr::TxFailed(results) = &r.result.result else {
        panic!("expected failure, got {:?}", r.result)
    };
    assert!(r.meta_v4().unwrap().operations.is_empty());
    assert!(
        r.meta_v4()
            .unwrap()
            .soroban_meta
            .as_ref()
            .unwrap()
            .return_value
            .is_none()
    );
    let OperationResult::OpInner(code) = &results[0] else {
        panic!()
    };
    code.clone()
}
fn minimum(e: &StellarEnv, body: &Op, d: &SorobanTransactionData) -> i64 {
    let envelope = smart(e, body.clone(), d.clone());
    soroban::fixed_fee(
        &e.state().book,
        d,
        &tx::inner(&envelope).tx,
        bytes(&envelope).len() as u32,
    )
}
fn resources(read: Vec<LedgerKey>, write: Vec<LedgerKey>) -> SorobanTransactionData {
    SorobanTransactionData {
        resources: SorobanResources {
            footprint: LedgerFootprint {
                read_only: list(read),
                read_write: list(write),
            },
            disk_read_bytes: 50_000,
            write_bytes: 30_000,
            instructions: 20_000_000,
        },
        resource_fee: 10_000_000,
        ..Default::default()
    }
}
fn restore() -> Op {
    Op::RestoreFootprint(RestoreFootprintOp::default())
}
fn extend(n: u32) -> Op {
    Op::ExtendFootprintTtl(ExtendFootprintTtlOp {
        extend_to: n,
        ..Default::default()
    })
}
fn auto(d: &mut SorobanTransactionData, indices: Vec<u32>) {
    d.ext = SorobanTransactionDataExt::V1(SorobanResourcesExtV0 {
        archived_soroban_entries: list(indices),
    })
}

#[test]
fn execution_matches_read_only_preflight_and_accounts_for_refunds() {
    let e = env();
    let c = deploy(&e, COUNTER, vec![]);
    let old = e.snapshot().to_json();
    let sim = simulation(&e, increment(&c));
    assert_eq!(
        decode::<ScVal>(sim["results"][0]["xdr"].as_str().unwrap()).unwrap(),
        ScVal::U32(3)
    );
    assert!(
        sim["cost"]["cpuInsns"]
            .as_str()
            .unwrap()
            .parse::<u64>()
            .unwrap()
            > 0
    );
    assert!(
        sim["stateChanges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["type"] == "updated")
    );
    assert_eq!(e.snapshot().to_json(), old);
    let before = account(&e, 1).balance;
    let mut d = data_from(&sim);
    d.resource_fee += 1_000_000;
    let r = apply(&e, invoke(increment(&c)), d.clone());
    assert_eq!(value(&r), ScVal::U32(3));
    let m = r.meta_v4().unwrap();
    assert_eq!(m.events.len(), 2);
    assert_eq!(m.events[1].stage, TransactionEventStage::AfterAllTxs);
    let SorobanTransactionMetaExt::V1(f) = &m.soroban_meta.as_ref().unwrap().ext else {
        panic!()
    };
    assert_eq!(
        r.result.fee_charged,
        100 + f.total_non_refundable_resource_fee_charged + f.total_refundable_resource_fee_charged
    );
    assert!(!r.refund_changes.0.is_empty());
    assert_eq!(before - account(&e, 1).balance, r.result.fee_charged);
    assert_eq!(
        e.rpc("getFeeStats", json!({})).unwrap()["sorobanInclusionFee"]["min"],
        "100"
    );
    let ev = e.rpc("getEvents", json!({"startLedger":r.ledger})).unwrap();
    assert_eq!(ev["events"][1]["transactionIndex"], 1_048_575);
    let old = Snapshot::from_json(&old).unwrap().restore();
    assert_eq!(r, apply(&old, invoke(increment(&c)), d));
    let base = data_from(&simulation(&e, increment(&c)));
    let mut new = e.fees();
    new.instructions += 1000;
    new.write_entry += 50_000;
    e.set_fees(&new).unwrap();
    let higher = data_from(&simulation(&e, increment(&c)));
    assert!(higher.resource_fee > base.resource_fee);
    assert_eq!(value(&execute(&e, increment(&c))), ScVal::U32(6));
}

#[test]
fn host_failures_never_commit_storage_and_still_pay_non_refundable_costs() {
    let e = env();
    let c = deploy(&e, COUNTER, vec![]);
    let reject = call(&c, "reject", vec![]);
    let err = simulation(&e, reject.clone());
    assert!(err["error"].is_string());
    assert!(err.get("transactionData").is_none());
    let (body, d) = prepared(&e, increment(&c));
    assert_eq!(
        failed_smart(&e, invoke(reject), d.clone()),
        R::InvokeHostFunction(Host::Trapped)
    );
    let mut small = d.clone();
    small.resources.instructions = 50;
    assert_eq!(
        failed_smart(&e, body.clone(), small),
        R::InvokeHostFunction(Host::ResourceLimitExceeded)
    );
    let mut small = d.clone();
    small.resources.write_bytes = 1;
    assert_eq!(
        failed_smart(&e, body.clone(), small),
        R::InvokeHostFunction(Host::ResourceLimitExceeded)
    );
    let mut small = d.clone();
    small.resource_fee = minimum(&e, &body, &small);
    assert_eq!(
        failed_smart(&e, body.clone(), small),
        R::InvokeHostFunction(Host::InsufficientRefundableFee)
    );
    let counter = call(&c, "count", vec![]);
    assert_eq!(value(&execute(&e, counter)), ScVal::U32(0));
    let ConfigSettingEntry::ContractEventsV0(mut limit) =
        setting(&e, ConfigSettingId::ContractEventsV0)
    else {
        panic!()
    };
    limit.tx_max_contract_events_size_bytes = 1;
    e.configure(ConfigSettingEntry::ContractEventsV0(limit))
        .unwrap();
    assert_eq!(
        failed_smart(&e, body, d),
        R::InvokeHostFunction(Host::ResourceLimitExceeded)
    );
}

#[test]
fn token_constructor_event_soroban_authentication_and_invocation() {
    let e = env();
    let addr = |n| ScVal::Address(ScAddress::Account(id(n)));
    let c = deploy(&e, TOKEN, vec![addr(1)]);
    let n = ScVal::I128(Int128Parts { hi: 0, lo: 200 });
    let f = call(&c, "transfer", vec![addr(1), addr(2), n.clone()]);
    let (body, d) = prepared(&e, f);
    let Op::InvokeHostFunction(o) = &body else {
        panic!()
    };
    assert!(matches!(
        o.auth[0].credentials,
        SorobanCredentials::SourceAccount
    ));
    let preview = e.simulate(&smart(&e, body.clone(), d.clone())).unwrap();
    assert!(preview.get("error").is_none(), "{preview}");
    let r = apply(&e, body, d);
    assert!(r.is_success(), "{:?}", r.result);
    assert!(!r.meta_v4().unwrap().operations[0].events.is_empty());
    let balance = call(&c, "balance", vec![addr(2)]);
    assert_eq!(value(&execute(&e, balance.clone())), n);
    let external = call(&c, "transfer", vec![addr(2), addr(3), n.clone()]);
    let (body, mut d) = prepared(&e, external.clone());
    assert_eq!(body, prepared(&e.fork(), external.clone()).0);
    let Op::InvokeHostFunction(mut o) = body else {
        panic!()
    };
    assert!(matches!(
        o.auth[0].credentials,
        SorobanCredentials::AddressV2(_) | SorobanCredentials::Address(_)
    ));
    let first_credential = o.auth[0].credentials.clone();
    let auth = key(2)
        .authorize_entry(
            &o.auth[0],
            e.header().ledger_seq + 100,
            &e.config().passphrase,
            None,
        )
        .unwrap();
    o.auth = list(vec![auth]);
    d.resource_fee += 1_000_000;
    d.resources.instructions += 1_000_000;
    let op = Op::InvokeHostFunction(o);
    let r = apply(&e, op.clone(), d.clone());
    assert!(
        r.is_success(),
        "{:?} {:?}",
        r.result,
        r.meta_v4().unwrap().diagnostic_events
    );
    assert_eq!(value(&execute(&e, call(&c, "balance", vec![addr(3)]))), n);
    let r = apply(&e, op, d);
    assert!(!r.is_success());

    // The same address can authorize another transfer after the old nonce was consumed.
    execute(&e, call(&c, "transfer", vec![addr(1), addr(2), n]));
    let Op::InvokeHostFunction(next) = prepared(&e, external).0 else {
        panic!()
    };
    assert_ne!(next.auth[0].credentials, first_credential);
}

#[test]
fn native_asset_contract_binds_to_the_same_classic_account_entries() {
    let e = env();
    let init = HostFunction::CreateContract(CreateContractArgs {
        contract_id_preimage: ContractIdPreimage::Asset(Asset::Native),
        executable: ContractExecutable::StellarAsset,
    });
    let ScVal::Address(c) = value(&execute(&e, init)) else {
        panic!()
    };
    let args = vec![
        ScVal::Address(ScAddress::Account(id(1))),
        ScVal::Address(ScAddress::Account(id(2))),
        ScVal::I128(Int128Parts { hi: 0, lo: 400 }),
    ];
    let (op, d) = prepared(&e, call(&c, "transfer", args));
    let mut small = d.clone();
    small.resources.disk_read_bytes = 0;
    assert_eq!(
        failed_smart(&e, op.clone(), small),
        R::InvokeHostFunction(Host::ResourceLimitExceeded)
    );
    let r = apply(&e, op, d);
    assert!(r.is_success(), "{:?}", r.result);
    assert_eq!(e.balance(&id(2)).unwrap(), e.config().funding + 400);
}

#[test]
fn auth_modes_leeway_and_invalid_simulation_inputs() {
    let e = env();
    let packet = |ops: Vec<Operation>| unsigned(build(&e, 1, ops));
    let base = packet(vec![op(invoke(upload(COUNTER)))]);
    let rpc = |mode: &str, extra: u64| {
        e.rpc("simulateTransaction",json!({"transaction":b64(&base),"authMode":mode,"resourceConfig":{"instructionLeeway":extra}}))
    };
    assert!(rpc("none", 1).is_err());
    assert!(rpc("record", u64::MAX).is_err());
    for mode in ["record_allow_nonroot", "enforce", "record"] {
        let r = rpc(mode, 800_000).unwrap();
        let d = data_from(&r);
        assert!(d.resources.instructions >= 800_000);
        assert_eq!(r["stateChanges"][0]["type"], "created");
    }
    assert!(e.simulate(&packet(vec![])).is_err());
    assert!(e.simulate(&packet(vec![op(xlm(1, 1))])).is_err());
    let t = unsigned(Transaction {
        memo: Memo::Id(1),
        ..tx::inner(&base).tx
    });
    assert!(e.simulate(&t).is_err());
    let t = smart(&e, xlm(1, 1), resources(vec![], vec![]));
    assert!(e.simulate(&t).is_err());
    assert!(simulation(&e, upload(b"invalid module"))["error"].is_string());
}

#[test]
fn classic_phase_runs_before_host_and_a_merged_fee_source_cannot_be_refunded() {
    let e = env();
    e.set_mode(CloseMode::Manual);
    let (f, d) = prepared(&e, upload(COUNTER));
    let tx = smart(&e, f, d);
    let outer = TransactionEnvelope::TxFeeBump(FeeBumpTransactionEnvelope {
        tx: FeeBumpTransaction {
            fee_source: id(3).into(),
            fee: 20_000_000,
            inner_tx: FeeBumpTransactionInnerTx::Tx(tx::inner(&tx)),
            ..Default::default()
        },
        ..Default::default()
    });
    assert!(matches!(
        e.submit(sign(&e, outer, &[3])).unwrap(),
        Admission::Pending(_)
    ));
    e.submit(signed(&e, 3, Op::AccountMerge(id(4).into())))
        .unwrap();
    let r = e.close_ledger().unwrap();
    assert_eq!(r.len(), 2);
    assert!(matches!(r[0].result.result, Tr::TxSuccess(_)));
    assert!(r[1].refund_changes.0.is_empty());
    assert_eq!(e.balance(&id(3)), None)
}

#[test]
fn extend_and_restore_persistent_data_through_expiry() {
    let e = env();
    let data = contract_data(Persistent);
    let key = data.to_key();
    e.put_entry(data.clone(), Some(1)).unwrap();
    e.close_ledger().unwrap();
    assert!(e.entry(&key).is_none());
    let t = smart(&e, restore(), resources(vec![], vec![key.clone()]));
    let r = e.simulate(&t).unwrap();
    let d = data_from(&r);
    let mut short = d.clone();
    short.resources.disk_read_bytes = 0;
    assert_eq!(
        failed_smart(&e, restore(), short),
        R::RestoreFootprint(RestoreFootprintResult::ResourceLimitExceeded)
    );
    let unrelated = account(&e, 4);
    let r = apply(&e, restore(), d);
    assert!(r.is_success(), "{:?}", r.result);
    assert_eq!(e.entry(&key).unwrap().data, data.data);
    assert_eq!(account(&e, 4), unrelated);
    let ttl = e.state().book.settings().min_persistent_entry_ttl;
    assert_eq!(e.state().book.ttl(&key), Some(r.ledger + ttl - 1));
    let until = ttl + 500;
    let d = resources(vec![key.clone()], vec![]);
    let t = smart(&e, extend(until), d.clone());
    let adjusted = data_from(&e.simulate(&t).unwrap());
    let r = apply(&e, extend(until), adjusted);
    assert!(r.is_success(), "{:?}", r.result);
    assert_eq!(e.state().book.ttl(&key), Some(r.ledger + until));
    let no_op = apply(&e, extend(1), d);
    assert!(no_op.is_success());
    assert_eq!(e.state().book.ttl(&key), Some(r.ledger + until));
    assert!(apply(&e, restore(), resources(vec![], vec![key])).is_success());
}

#[test]
fn ttl_footprints_and_fees_fail_safely() {
    use ExtendFootprintTtlResult as E;
    use RestoreFootprintResult as T;
    let e = env();
    let d = contract_data(Temporary);
    let key = d.to_key();
    e.put_entry(d, Some(100)).unwrap();
    let temp = resources(vec![key.clone()], vec![]);
    let write = resources(vec![], vec![key.clone()]);
    let max = e.state().book.settings().max_entry_ttl;
    assert!(e.simulate(&smart(&e, extend(max), temp.clone())).is_err());
    assert!(e.simulate(&smart(&e, restore(), write.clone())).unwrap()["error"].is_string());
    assert_eq!(
        failed_smart(&e, extend(max), temp.clone()),
        R::ExtendFootprintTtl(E::Malformed)
    );
    assert_eq!(
        failed_smart(&e, extend(7), write.clone()),
        R::ExtendFootprintTtl(E::Malformed)
    );
    assert_eq!(
        failed_smart(&e, restore(), temp.clone()),
        R::RestoreFootprint(T::Malformed)
    );
    assert_eq!(
        failed_smart(&e, restore(), write),
        R::RestoreFootprint(T::Malformed)
    );
    assert_eq!(
        failed_smart(
            &e,
            extend(100),
            resources(vec![ledger::account_key(&id(2))], vec![])
        ),
        R::ExtendFootprintTtl(E::Malformed)
    );
    let mut short = temp.clone();
    short.resource_fee = minimum(&e, &extend(max - 1), &short);
    assert_eq!(
        failed_smart(&e, extend(max - 1), short),
        R::ExtendFootprintTtl(E::InsufficientRefundableFee)
    );
    assert_eq!(e.state().book.ttl(&key), Some(100));
    let mut missing = temp.clone();
    missing.resources.footprint.read_only = list(vec![contract_data(Persistent).to_key()]);
    assert!(apply(&e, extend(80), missing).is_success());
    assert!(apply(&e, extend(400), temp).is_success());
}

#[test]
fn expiry_and_automatic_restoration_of_real_contract_and_code() {
    let e = env();
    let ConfigSettingEntry::StateArchival(mut a) = setting(&e, ConfigSettingId::StateArchival)
    else {
        panic!()
    };
    a.min_persistent_ttl = 6;
    e.configure(ConfigSettingEntry::StateArchival(a)).unwrap();
    let c = deploy(&e, COUNTER, vec![]);
    assert_eq!(value(&execute(&e, increment(&c))), ScVal::U32(3));
    let (op, d) = prepared(&e, increment(&c));
    e.advance_ledgers(7).unwrap();
    let f = &d.resources.footprint;
    assert!(
        f.read_only
            .iter()
            .chain(f.read_write.iter())
            .all(|k| e.entry(k).is_none())
    );
    assert_eq!(
        failed_smart(&e, op.clone(), d.clone()),
        R::InvokeHostFunction(Host::EntryArchived)
    );
    let mut unmarked = d.clone();
    unmarked.resources.footprint.read_only = Default::default();
    assert_eq!(
        failed_smart(&e, op, unmarked),
        R::InvokeHostFunction(Host::EntryArchived)
    );
    let (op, d) = prepared(&e, increment(&c));
    assert!(matches!(d.ext, SorobanTransactionDataExt::V1(_)));
    let r = apply(&e, op, d);
    assert!(r.is_success(), "{:?}", r.result);
    assert_eq!(value(&r), ScVal::U32(6));
    assert!(
        f.read_only
            .iter()
            .chain(f.read_write.iter())
            .all(|k| e.entry(k).is_some())
    );
}

#[test]
fn soroban_transaction_validation_rejects_mixed_and_oversized_bids() {
    use ConfigSettingEntry as C;
    use ConfigSettingId as I;
    let e = env();
    let invalid = |d| rejected(&e, smart(&e, restore(), d), Tr::TxSorobanInvalid);
    let original = resources(vec![], vec![]);
    rejected(
        &e,
        smart(&e, xlm(2, 1), original.clone()),
        Tr::TxSorobanInvalid,
    );
    rejected(&e, signed(&e, 1, restore()), Tr::TxSorobanInvalid);
    let mut mixed = build(&e, 1, vec![op(restore()), op(xlm(2, 2))]);
    mixed.ext = TransactionExt::V1(SorobanTransactionData::default());
    rejected(&e, unsigned(mixed), Tr::TxSorobanInvalid);
    let mut d = original.clone();
    d.resource_fee = -1;
    rejected(&e, smart(&e, extend(10), d), Tr::TxInsufficientFee);
    let mut d = original.clone();
    d.resource_fee = 0;
    invalid(d);
    let mut d = original.clone();
    d.resources.instructions = u32::MAX;
    invalid(d);
    let mut d = original.clone();
    d.resources.disk_read_bytes = u32::MAX;
    invalid(d);
    let mut d = original.clone();
    d.resources.write_bytes = u32::MAX;
    invalid(d);
    let k = contract_data(Persistent).to_key();
    let acc = ledger::account_key(&id(1));
    invalid(resources(vec![acc.clone()], vec![acc.clone()]));
    invalid(resources(vec![data_key(1)], vec![]));
    for (write, indices) in [
        (vec![], vec![0]),
        (vec![acc.clone()], vec![0]),
        (vec![contract_data(Temporary).to_key()], vec![0]),
        (vec![k.clone()], vec![0, 0]),
    ] {
        let mut bad = resources(vec![], write);
        auto(&mut bad, indices);
        invalid(bad);
    }
    let C::ContractLedgerCostV0(mut v) = setting(&e, I::ContractLedgerCostV0) else {
        panic!()
    };
    v.tx_max_write_ledger_entries = 0;
    e.configure(C::ContractLedgerCostV0(v.clone())).unwrap();
    invalid(resources(vec![], vec![k.clone()]));
    v.tx_max_disk_read_entries = 0;
    e.configure(C::ContractLedgerCostV0(v)).unwrap();
    rejected(
        &e,
        smart(&e, extend(10), resources(vec![acc], vec![])),
        Tr::TxSorobanInvalid,
    );
    let C::ContractLedgerCostExtV0(mut ext) = setting(&e, I::ContractLedgerCostExtV0) else {
        panic!()
    };
    ext.tx_max_footprint_entries = 0;
    e.configure(C::ContractLedgerCostExtV0(ext)).unwrap();
    invalid(resources(vec![k], vec![]));
    let C::ContractBandwidthV0(mut bandwidth) = setting(&e, I::ContractBandwidthV0) else {
        panic!()
    };
    bandwidth.tx_max_size_bytes = 1;
    e.configure(C::ContractBandwidthV0(bandwidth)).unwrap();
    invalid(original)
}

#[test]
fn corrupt_wasm_never_exposes_a_partially_installed_contract() {
    let e = env();
    let bytes = b"not a valid Soroban contract";
    let malformed = fixture(LedgerEntryData::ContractCode(ContractCodeEntry {
        hash: Hash(digest(bytes)),
        code: bytes.to_vec().try_into().unwrap(),
        ..Default::default()
    }));
    e.put_entry(malformed.clone(), Some(100)).unwrap();
    let d = resources(vec![malformed.to_key()], vec![]);
    let code = failed_smart(&e, invoke(upload(COUNTER)), d);
    assert_eq!(code, R::InvokeHostFunction(Host::Trapped));
    assert_eq!(e.entry(&malformed.to_key()), Some(malformed));
}

#[test]
fn guest_deletes_live_and_auto_restored_keys_including_ttl() {
    let e = env();
    let code = include_bytes!("../fixtures/storage.wasm");
    let c = deploy(&e, code, vec![]);
    let key = LedgerKey::ContractData(LedgerKeyContractData {
        contract: c.clone(),
        key: ScVal::U32(9),
        durability: Persistent,
    });
    execute(&e, call(&c, "put", vec![ScVal::U32(9), ScVal::I32(42)]));
    let row = e.entry(&key).unwrap();
    let f = call(&c, "del", vec![ScVal::U32(9)]);
    let v = simulation(&e, f.clone());
    assert!(
        v["stateChanges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["type"] == "deleted")
    );
    let branch = e.fork();
    branch.put_entry(row, Some(e.header().ledger_seq)).unwrap();
    branch.close_ledger().unwrap();
    for env in [e, branch] {
        let r = execute(&env, f.clone());
        assert!(env.entry(&key).is_none());
        assert!(
            !env.state()
                .book
                .entries
                .contains_key(&ledger::ttl_key(&key))
        );
        assert!(
            r.meta_v4().unwrap().operations[0]
                .changes
                .0
                .iter()
                .any(|v| matches!(v,LedgerEntryChange::Removed(k) if k==&key))
        );
    }
}
#[test]
fn network_code_storage_and_key_limits_apply_to_writes_and_reads() {
    use ConfigSettingEntry as C;
    let e = env();
    let (body, d) = prepared(&e, upload(COUNTER));
    let rejected_upload = e.fork();
    rejected_upload
        .configure(C::ContractMaxSizeBytes(64))
        .unwrap();
    assert_eq!(
        failed_smart(&rejected_upload, body, d),
        R::InvokeHostFunction(Host::ResourceLimitExceeded)
    );
    let c = deploy(&e, COUNTER, vec![]);
    let (body, d) = prepared(&e, increment(&c));
    for limits in [C::ContractMaxSizeBytes(1), C::ContractDataEntrySizeBytes(1)] {
        let branch = e.fork();
        branch.configure(limits).unwrap();
        assert_eq!(
            failed_smart(&branch, body.clone(), d.clone()),
            R::InvokeHostFunction(Host::ResourceLimitExceeded)
        );
    }
    e.configure(C::ContractDataKeySizeBytes(2)).unwrap();
    rejected(&e, smart(&e, body, d), Tr::TxSorobanInvalid);
    let e = env();
    let row = contract_data(Persistent);
    let k = row.to_key();
    e.put_entry(row, Some(1)).unwrap();
    e.close_ledger().unwrap();
    let ignore = apply(&e, extend(50), resources(vec![k.clone()], vec![]));
    assert!(ignore.is_success());
    assert!(e.entry(&k).is_none());
    e.configure(C::ContractDataEntrySizeBytes(5)).unwrap();
    assert_eq!(
        failed_smart(&e, restore(), resources(vec![], vec![k])),
        R::RestoreFootprint(RestoreFootprintResult::ResourceLimitExceeded)
    );
}
#[test]
fn host_protocol_mismatch_is_not_a_successful_invocation() {
    let e = env();
    let (body, d) = prepared(&e, upload(COUNTER));
    e.state().book.header.ledger_version = 50;
    let tx = smart(&e, body, d);
    let sim = e.simulate(&tx);
    assert!(sim.is_err() || sim.unwrap()["error"].is_string());
    assert!(!e.execute(tx).unwrap().is_success());
}

#[test]
fn unusable_host_cost_table_propagates_simulation_setup_error() {
    let e = env();
    // A raw in-process fixture models a broken snapshot provider. The public
    // configuration API rejects this table before it can reach the host.
    let costs = ContractCostParams(
        vec![ContractCostParamEntry {
            linear_term: -1,
            ..Default::default()
        }]
        .try_into()
        .unwrap(),
    );
    e.state().book.put(LedgerEntryData::ConfigSetting(
        ConfigSettingEntry::ContractCostParamsMemoryBytes(costs),
    ));
    let t = unsigned(build(&e, 1, vec![op(invoke(upload(COUNTER)))]));
    assert!(e.simulate(&t).is_err());
}

#[test]
fn host_invocations_reject_memos_and_muxed_sources_at_admission() {
    let e = env();
    let (body, d) = prepared(&e, upload(COUNTER));
    let base = tx::inner(&smart(&e, body, d)).tx;
    let muxed = stellar_colibri::strkey::muxed_account(&id(1), 9);
    let mut memo = base.clone();
    memo.memo = Memo::Id(7);
    let mut source = base.clone();
    source.source_account = muxed.clone();
    let mut op_source = base;
    let mut op = op_source.operations[0].clone();
    op.source_account = Some(muxed);
    op_source.operations = vec![op].try_into().unwrap();
    for tx in [memo, source, op_source] {
        let envelope = sign(&e, unsigned(tx), &[1]);
        rejected(&e, envelope, Tr::TxSorobanInvalid);
    }
    assert_eq!(e.header().ledger_seq, 1);
}

#[test]
fn archived_fixtures_restore_at_each_networks_persistent_lifetime() {
    for preset in [NetworkPreset::Testnet, NetworkPreset::Mainnet] {
        let e = with(EnvConfig {
            sequence: 45,
            preset: Some(preset),
            ..Default::default()
        });
        let mut data = contract_data(Persistent);
        data.last_modified_ledger_seq = 46;
        assert!(e.put_archived_entry(data.clone(), 44).is_err());
        data.last_modified_ledger_seq = 42;
        let key = data.to_key();
        assert!(e.put_archived_entry(data.clone(), 45).is_err());
        assert!(e.put_archived_entry(data.clone(), 41).is_err());
        assert!(e.put_archived_entry(contract_data(Temporary), 44).is_err());
        assert!(
            e.put_archived_entry(e.entry(&ledger::account_key(&id(1))).unwrap(), 44)
                .is_err()
        );
        e.put_archived_entry(data.clone(), 44).unwrap();
        assert!(e.put_archived_entry(data.clone(), 44).is_err());
        assert_eq!(e.entry(&key), None);
        assert_eq!(e.archived_entry(&key), Some(data.clone()));
        let copy = Snapshot::from_json(&e.snapshot().to_json())
            .unwrap()
            .restore();
        let tx = smart(&copy, restore(), resources(vec![], vec![key.clone()]));
        let cost = data_from(&copy.simulate(&tx).unwrap());
        let receipt = apply(&copy, restore(), cost);
        assert!(receipt.is_success());
        assert_eq!(copy.archived_entry(&key), None);
        let Some(ConfigSettingEntry::StateArchival(policy)) =
            copy.setting(ConfigSettingId::StateArchival)
        else {
            panic!()
        };
        assert_eq!(
            copy.state().book.ttl(&key),
            Some(receipt.ledger + policy.min_persistent_ttl - 1)
        );
        assert_eq!(copy.entry(&key).unwrap().data, data.data);
        assert_eq!(e.archived_entry(&key), Some(data.clone()));
        let web = WebEnv::new(r#"{"sequence":45}"#).unwrap();
        web.put_archived_entry(&b64(&data), 44).unwrap();
        assert_eq!(web.archived_entry(&b64(&key)).unwrap(), Some(b64(&data)));
        assert!(web.put_archived_entry("!", 44).is_err());
        assert!(web.archived_entry("!").is_err());
        assert!(web.put_archived_entry(&b64(&data), 44).is_err());
    }
}
