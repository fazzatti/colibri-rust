use super::*;

fn parse(s: &str) -> Value {
    serde_json::from_str(s).unwrap()
}
#[test]
fn portable_snapshots_and_all_bridge_controls() {
    let e = env();
    let bridge = WebEnv::new(&serde_json::to_string(&e.config()).unwrap()).unwrap();
    let address = id(1).to_string();
    let dest = id(2).to_string();
    assert_eq!(bridge.balance(&address).unwrap(), None);
    assert_eq!(bridge.fund(&address).unwrap(), e.config().funding);
    bridge.create_account(&dest, e.config().funding).unwrap();
    let k = b64(&ledger::account_key(&id(1)));
    let a = bridge.entry(&k).unwrap().unwrap();
    assert_eq!(a, b64(&e.entry(&ledger::account_key(&id(1))).unwrap()));
    assert!(
        bridge
            .entry(&b64(&ledger::account_key(&id(7))))
            .unwrap()
            .is_none()
    );
    bridge.put_entry(&a, None).unwrap();
    let d = contract_data(ContractDataDurability::Persistent);
    bridge.put_entry(&b64(&d), Some(100)).unwrap();
    let tx = signed(&e, 1, xlm(2, 20));
    bridge.manual(true);
    let call=json!({"jsonrpc":"2.0","id":1,"method":"sendTransaction","params":{"transaction":b64(&tx)}}).to_string();
    bridge.fail_next(false);
    assert!(bridge.request(&call).is_err());
    assert_eq!(bridge.pending(), "[]");
    assert_eq!(
        parse(&bridge.request(&call).unwrap())["result"]["status"],
        "PENDING"
    );
    assert_eq!(parse(&bridge.pending()), json!([b64(&tx)]));
    let fork = bridge.fork();
    let saved = bridge.snapshot();
    let copy = WebEnv::restore(&saved).unwrap();
    let rust = Snapshot::from_json(&saved).unwrap().restore();
    let receipts = bridge.close_ledger().unwrap();
    assert_eq!(
        parse(&receipts)[0],
        rust.close_ledger().unwrap()[0].json().unwrap()
    );
    assert_eq!(fork.close_ledger().unwrap(), receipts);
    assert_eq!(copy.close_ledger().unwrap(), receipts);
    assert_eq!(
        bridge.balance(&dest).unwrap(),
        Some(e.config().funding + 20)
    );
    assert_eq!(copy.snapshot(), rust.snapshot().to_json());
    let from_rust = WebEnv::restore(&e.snapshot().to_json()).unwrap();
    assert_eq!(
        parse(&from_rust.execute(&b64(&tx)).unwrap())["status"],
        "SUCCESS"
    );
    e.execute(tx).unwrap();
    assert_eq!(from_rust.header(), b64(&e.header()));
    bridge.manual(false);
    bridge.set_base_fee(500);
    assert_eq!(parse(&bridge.config())["baseFee"], 500);
    assert_eq!(parse(&bridge.config())["mode"], "auto");
    assert_eq!(parse(&bridge.fees())["base"], 500);
    bridge
        .set_fees(&serde_json::to_string(&e.fees()).unwrap())
        .unwrap();
    assert_eq!(parse(&bridge.fees())["base"], 100);
    bridge
        .configure(&b64(&setting(&e, ConfigSettingId::ContractBandwidthV0)))
        .unwrap();
    let h: LedgerHeader = decode(&bridge.header()).unwrap();
    assert_eq!(
        bridge.advance_time(40).unwrap(),
        h.scp_value.close_time.0 + 40
    );
    assert_eq!(bridge.advance_ledgers(3).unwrap(), h.ledger_seq + 3);
    assert_ne!(bridge.snapshot(), copy.snapshot());
    bridge.fail_next(true);
    assert!(bridge.request(&call).is_err());
}

#[test]
fn web_errors_are_strings_and_mutations_do_not_leak() {
    assert!(WebEnv::new("{").is_err());
    assert!(WebEnv::new(r#"{"capacity":0}"#).is_err());
    assert!(WebEnv::restore("not a snapshot").is_err());
    let b = WebEnv::new("{}").unwrap();
    let before = b.snapshot();
    assert!(b.fund("invalid").is_err());
    assert!(b.request("{").is_err());
    assert!(b.execute("bad").is_err());
    assert!(b.execute(&b64(&signed(&env(), 1, xlm(2, 1)))).is_err());
    assert!(b.create_account("?", 10).is_err());
    assert!(b.create_account(&id(1).to_string(), 10).is_err());
    assert!(b.balance("?").is_err());
    assert!(b.entry("?").is_err());
    assert!(b.put_entry("?", None).is_err());
    assert!(
        b.put_entry(
            &b64(&contract_data(ContractDataDurability::Temporary)),
            None
        )
        .is_err()
    );
    assert!(b.configure("?").is_err());
    assert!(
        b.configure(&b64(&ConfigSettingEntry::ContractComputeV0(
            Default::default()
        )))
        .is_err()
    );
    assert!(b.set_fees("{}").is_err());
    let mut fees = parse(&b.fees());
    fees["instructions"] = json!(-1);
    assert!(b.set_fees(&fees.to_string()).is_err());
    assert!(b.advance_time(u64::MAX).is_err());
    assert!(b.advance_ledgers(u32::MAX).is_err());
    assert_eq!(before, b.snapshot());
    let end = WebEnv::new(r#"{"sequence":2147483647}"#).unwrap();
    assert!(end.close_ledger().is_err());
}

#[test]
fn native_and_wasm_snapshots_preserve_the_same_signed_queue() {
    // Generated with the JS Stellar SDK and the Wasm build by the payment lesson.
    let fixture = include_str!("../fixtures/portable-v1.json").trim();
    let copy = Snapshot::from_json(fixture).unwrap().restore();
    let native = StellarEnv::with_config(EnvConfig {
        timestamp: 1_700_000_000,
        mode: CloseMode::Manual,
        ..EnvConfig::default()
    })
    .unwrap();
    native.fund(&id(1)).unwrap();
    native.fund(&id(2)).unwrap();
    let mut tx = build(&native, 1, vec![op(xlm(2, 10_000_000))]);
    tx.cond = Preconditions::Time(TimeBounds::default());
    let signed = sign(&native, unsigned(tx), &[1]);
    assert!(matches!(native.submit(signed), Ok(Admission::Pending(_))));
    assert_eq!(native.snapshot().to_json(), fixture);
    assert_eq!(native.pending(), copy.pending());
    let receipts = copy.close_ledger().unwrap();
    assert!(receipts[0].is_success());
    assert_eq!(native.close_ledger().unwrap(), receipts);
    assert_eq!(native.snapshot().to_json(), copy.snapshot().to_json());
    assert_eq!(copy.balance(&id(2)), Some(100_010_000_000));
}

#[test]
fn http_bridge_supports_rpc_and_excludes_horizon() {
    let bridge = WebEnv::new("{}").unwrap();
    assert!(bridge.http("GET", "bad", b"").is_err());
    let status = |path: &str| {
        parse(
            &bridge
                .http(
                    "POST",
                    &format!("http://127.0.0.1/{path}"),
                    br#"{"id":1,"jsonrpc":"2.0","method":"getHealth"}"#,
                )
                .unwrap(),
        )["status"]
            .clone()
    };
    assert_eq!(status("rpc"), 200);
    assert_eq!(status("transactions"), 404);
}
