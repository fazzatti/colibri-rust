use super::*;

fn request(method: &str, p: Value) -> Value {
    json!({"id":"t1","jsonrpc":"2.0","method":method,"params":p})
}
fn send(e: &StellarEnv, t: &TransactionEnvelope) -> Value {
    e.rpc("sendTransaction", json!({"transaction":b64(t)}))
        .unwrap()
}
fn get(e: &StellarEnv, h: &Value) -> Value {
    e.rpc("getTransaction", json!({"hash":h})).unwrap()
}
fn check(expected: &Value, actual: &Value) {
    for (k, v) in expected.as_object().unwrap() {
        assert_eq!(&actual[k], v, "{k}")
    }
}

#[test]
fn payment_matches_quickstart_result_event_xdr_and_cursors() {
    let reference: Value = serde_json::from_str(include_str!("../fixtures/payment.json")).unwrap();
    let e = with(EnvConfig {
        sequence: 141,
        ..Default::default()
    });
    e.fund(&id(11)).unwrap();
    e.fund(&id(12)).unwrap();
    let r = ok(&e, 11, xlm(12, 10_000_000));
    check(
        &reference["transaction"],
        &get(&e, &json!(hex::encode(r.hash))),
    );
    let page = e.rpc("getEvents", json!({"startLedger":142})).unwrap();
    assert_eq!(page["events"].as_array().unwrap().len(), 2);
    for i in 0..2 {
        check(&reference["events"][i], &page["events"][i]);
        let ev = stellar_colibri::Event::from_json(page["events"][i].clone()).unwrap();
        assert_eq!(ev.ledger, 142);
    }
}

#[test]
fn health_fee_modes_history_windows_and_live_entry_ext() {
    let e = with(EnvConfig {
        history: 5,
        ..Default::default()
    });
    assert_eq!(
        e.rpc("getHealth", Value::Null).unwrap()["status"],
        "healthy"
    );
    assert_eq!(
        e.rpc("getVersionInfo", json!({})).unwrap()["protocolVersion"],
        30
    );
    assert_eq!(
        e.rpc("getNetwork", json!({})).unwrap()["passphrase"],
        e.config().passphrase
    );
    assert_eq!(
        e.rpc("getFeeStats", json!({})).unwrap()["inclusionFee"]["ledgerCount"],
        0
    );
    for fee in [100, 100, 200, 300, 400] {
        e.set_base_fee(fee);
        ok(&e, 1, xlm(2, 1));
    }
    let s = e.rpc("getFeeStats", json!({})).unwrap();
    check(
        &json!({"transactionCount":"5","ledgerCount":5,"min":"100","max":"400","mode":"100","p50":"200"}),
        &s["inclusionFee"],
    );
    let latest = e.rpc("getLatestLedger", json!({})).unwrap();
    assert_eq!(latest["headerXdr"], b64(&e.header()));
    assert_eq!(latest["id"], hex::encode(hash(&e.header()).0));
    let health = e.rpc("getHealth", json!({})).unwrap();
    check(
        &json!({"oldestLedger":2,"latestLedger":6,"ledgerRetentionWindow":5}),
        &health,
    );
    let k = contract_data(ContractDataDurability::Temporary);
    e.put_entry(k.clone(), Some(8)).unwrap();
    let keys = [
        b64(&ledger::account_key(&id(50))),
        b64(&k.to_key()),
        b64(&ledger::account_key(&id(1))),
    ];
    let rows = e.rpc("getLedgerEntries", json!({"keys":keys})).unwrap();
    assert_eq!(rows["entries"].as_array().unwrap().len(), 2);
    check(
        &json!({"key":keys[1],"xdr":b64(&k.data),"extXdr":b64(&k.ext),"liveUntilLedgerSeq":8}),
        &rows["entries"][0],
    );
    assert_eq!(rows["entries"][1]["lastModifiedLedgerSeq"], 6);
    assert!(rows["entries"][1].get("liveUntilLedgerSeq").is_none());
    for params in [
        json!({"keys":[]}),
        json!({}),
        json!({"keys":[3]}),
        json!({"keys":["bad"]}),
        json!({"keys":vec!["x";201]}),
    ] {
        assert!(e.rpc("getLedgerEntries", params).is_err());
    }
}

#[test]
fn pending_queries_malformed_calls_and_lost_response_recovery() {
    let e = env();
    e.set_mode(CloseMode::Manual);
    let t = signed(&e, 1, xlm(2, 5));
    let p = json!({"transaction":b64(&t)});
    let r = request("sendTransaction", p);
    e.fail_next(RpcFault::Unavailable);
    assert!(matches!(e.json_rpc(r.clone()), Err(EnvError::Io(_))));
    assert!(e.pending().is_empty());
    e.fail_next(RpcFault::LostResponse);
    assert!(matches!(e.json_rpc(r), Err(EnvError::Io(_))));
    assert_eq!(e.pending().len(), 1);
    let ack = send(&e, &t);
    assert_eq!(ack["status"], "DUPLICATE");
    let hash = &ack["hash"];
    assert_eq!(get(&e, hash)["status"], "NOT_FOUND");
    e.close_ledger().unwrap();
    check(
        &json!({"ledger":2,"status":"SUCCESS","applicationOrder":1}),
        &get(&e, hash),
    );
    let bad = unsigned(build(&e, 1, vec![op(xlm(2, 1))]));
    let ack = send(&e, &bad);
    assert_eq!(ack["status"], "ERROR");
    assert_eq!(
        decode::<TransactionResult>(ack["errorResultXdr"].as_str().unwrap())
            .unwrap()
            .result,
        Tr::TxBadAuth
    );
    let ack = send(&e, &signed(&e, 2, xlm(72, 5)));
    e.close_ledger().unwrap();
    assert_eq!(get(&e, &ack["hash"])["status"], "FAILED");
    for (r, code) in [
        (json!({}), -32600),
        (json!({"jsonrpc":"2.0","id":1}), -32600),
        (request("notAMethod", Value::Null), -32601),
        (request("getHealth", json!([])), -32602),
        (request("getTransaction", json!({})), -32602),
        (request("getTransaction", json!({"hash":"?"})), -32602),
        (
            request("sendTransaction", json!({"transaction":"?"})),
            -32602,
        ),
        (
            request("simulateTransaction", json!({"transaction":"?"})),
            -32602,
        ),
    ] {
        assert_eq!(e.json_rpc(r).unwrap()["error"]["code"], code)
    }
}

#[test]
fn pagination_reuses_opaque_cursors_and_never_skips_events() {
    let e = env();
    e.set_mode(CloseMode::Manual);
    for i in [1, 2] {
        e.submit(signed(&e, i, xlm(3, 1))).unwrap();
    }
    e.close_ledger().unwrap();
    ok(&e, 3, xlm(1, 2));
    e.advance_ledgers(1).unwrap();
    for (method, field, expected) in [
        ("getLedgers", "ledgers", 4),
        ("getEvents", "events", 6),
        ("getTransactions", "transactions", 3),
    ] {
        let full = e.rpc(method, json!({"startLedger":1})).unwrap();
        assert_eq!(full[field].as_array().unwrap().len(), expected);
        let mut next = json!({"startLedger":1,"pagination":{"limit":1}});
        let mut rows = vec![];
        for _ in 0..=expected {
            let v = e.rpc(method, next).unwrap();
            rows.extend(v[field].as_array().unwrap().clone());
            next = json!({"pagination":{"limit":1,"cursor":v["cursor"]}})
        }
        assert_eq!(json!(rows), full[field]);
        let again = e.rpc(method, next).unwrap();
        assert_eq!(again[field], json!([]));
        assert_eq!(again["cursor"], full["cursor"]);
    }
    let first = e
        .rpc(
            "getTransactions",
            json!({"startLedger":2,"pagination":{"limit":1}}),
        )
        .unwrap();
    assert_eq!(first["cursor"], "8589938689");
    let ledger = e
        .rpc("getLedgers", json!({"startLedger":2,"endLedger":3}))
        .unwrap();
    assert_eq!(ledger["cursor"], "2");
    let ids = e
        .rpc("getEvents", json!({"startLedger":2,"endLedger":3}))
        .unwrap();
    assert_eq!(ids["events"].as_array().unwrap().len(), 4);
    for (i, (tx, op)) in [(0, 0), (0, 1), (1, 0), (2, 0)].into_iter().enumerate() {
        check(
            &json!({"transactionIndex":tx,"operationIndex":op}),
            &ids["events"][i],
        )
    }
}

#[test]
fn invalid_cursors_ranges_and_filters() {
    let e = env();
    for p in [
        json!({}),
        json!({"startLedger":0}),
        json!({"startLedger":2}),
        json!({"startLedger":u64::MAX}),
        json!({"startLedger":1,"endLedger":1}),
        json!({"pagination":{"cursor":5}}),
        json!({"pagination":{"cursor":"junk"}}),
        json!({"pagination":{"cursor":"9999999999"}}),
        json!({"startLedger":1,"pagination":{"cursor":"1"}}),
        json!({"startLedger":1,"pagination":{"limit":201}}),
    ] {
        assert!(e.rpc("getLedgers", p.clone()).is_err(), "{p}");
    }
    for cursor in ["no", "x-1", "123-x", "1-0"] {
        assert!(
            e.rpc("getEvents", json!({"pagination":{"cursor":cursor}}))
                .is_err()
        );
    }
    for filters in [
        json!(false),
        json!(vec![json!({}); 6]),
        json!([{"type":"foo"}]),
        json!([{"contractIds":["bad"]}]),
        json!([{"topics":vec![vec!["*"];6]}]),
        json!([{"topics":[[]]}]),
        json!([{"topics":[["a"]]}]),
        json!([{"topics":[["**","*"]]}]),
        json!([{"topics":[["*","*","*","*","*"]]}]),
    ] {
        assert!(
            e.rpc("getEvents", json!({"startLedger":1,"filters":filters}))
                .is_err(),
            "{filters}"
        )
    }
}
#[test]
fn event_filters_match_xdr_topics_types_and_contracts() {
    let e = env();
    ok(&e, 1, xlm(2, 1));
    let read = |filters: Value| {
        e.rpc("getEvents", json!({"startLedger":2,"filters":filters}))
            .unwrap()["events"]
            .as_array()
            .unwrap()
            .clone()
    };
    let rows = read(json!([{}]));
    let transfer = &rows[1];
    let contract = &transfer["contractId"];
    let s = &transfer["topic"][0];
    assert_eq!(
        read(json!([{"type":"system,contract","contractIds":[contract],"topics":[[s,"**"]]}])),
        vec![transfer.clone()]
    );
    assert_eq!(
        read(json!([{"topics":[[s,"*","*","*"]]}])),
        vec![transfer.clone()]
    );
    assert!(read(json!([{"type":"system"}])).is_empty());
    assert!(read(json!([{"topics":[[s]]}])).is_empty());
    assert!(read(json!([{"topics":[["*","*","*"]]}])).is_empty());
    assert!(read(json!([{"contractIds":[ContractId::default().to_string()]}])).is_empty());
}

#[test]
fn historical_event_versions_and_faulty_receipt_metadata() {
    let e = env();
    let mut r = ok(&e, 1, xlm(2, 1));
    let mut meta = r.meta_v4().unwrap().clone();
    meta.events = list(vec![TransactionEvent {
        stage: TransactionEventStage::AfterTx,
        event: ContractEvent {
            type_: ContractEventType::System,
            ..Default::default()
        },
    }]);
    meta.operations = list(vec![OperationMetaV2 {
        events: list(vec![ContractEvent {
            type_: ContractEventType::Diagnostic,
            ..Default::default()
        }]),
        ..Default::default()
    }]);
    r.meta = TransactionMeta::V4(meta);
    let change = |r: Receipt| {
        let mut s = e.state();
        Arc::make_mut(s.chain.back_mut().unwrap()).receipts[0] = r
    };
    change(r.clone());
    let p = json!({"startLedger":2});
    let v = e.rpc("getEvents", p.clone()).unwrap();
    assert_eq!(v["events"][0]["type"], "diagnostic");
    assert_eq!(v["events"][1]["type"], "system");
    for time in [u64::MAX, i64::MAX as u64, 254_000_000_000] {
        r.created_at = time;
        change(r.clone());
        assert!(e.rpc("getEvents", p.clone()).is_err());
    }
    r.meta = TransactionMeta::default();
    let hash = hex::encode(r.hash);
    change(r);
    assert!(e.rpc("getTransaction", json!({"hash":hash})).is_err());
    for method in ["getTransactions", "getEvents"] {
        assert!(e.rpc(method, p.clone()).is_err())
    }
}

#[test]
fn no_room_for_another_ledger() {
    let e = with(EnvConfig {
        sequence: i32::MAX as u32,
        ..Default::default()
    });
    assert!(
        e.rpc(
            "sendTransaction",
            json!({"transaction":b64(&signed(&e,1,xlm(2,1)))})
        )
        .is_err()
    );
}
