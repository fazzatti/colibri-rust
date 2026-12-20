use super::*;
use parser::RpcLedgerEntry;
use std::error::Error;
fn bad() -> RpcLedgerEntry {
    RpcLedgerEntry {
        sequence: 4,
        hash: "test".into(),
        ledger_close_time: "15".into(),
        header_xdr: "!".into(),
        metadata_xdr: "!".into(),
    }
}
fn damaged() -> Ledger {
    Ledger::from_entry(bad(), None).unwrap()
}
fn operations_digest(l: &Ledger) -> String {
    let rows = l
        .transactions()
        .unwrap()
        .into_iter()
        .map(|tx| {
            let report = tx.to_json().unwrap();
            let ops = tx
                .operations()
                .unwrap()
                .map(|op| {
                    let data = op.to_json().unwrap();
                    json!([data["type"], data["sourceAccount"]])
                })
                .collect::<Vec<_>>();
            json!([
                tx.index,
                tx.hash(),
                tx.successful(),
                report["resultCode"],
                tx.fee().to_string(),
                tx.sequence().unwrap().to_string(),
                tx.source_account().unwrap().to_string(),
                tx.fee_source().unwrap().to_string(),
                ops
            ])
        })
        .collect::<Vec<_>>();
    hex::encode(hash(serde_json::to_vec(&rows).unwrap()))
}

#[test]
fn exports_ledger() {
    let l: parser::Ledger = A.clone();
    assert_eq!(l.sequence(), 30_000_000)
}

#[test]
fn exports_transaction() {
    let t: parser::Transaction<'_> = first();
    assert!(t.has_envelope())
}

#[test]
fn exports_operation() {
    let op: parser::Operation<'_> = first().get_operation(0).unwrap().unwrap();
    assert_eq!(op.index, 0)
}

#[test]
fn code_names() {
    assert_eq!(LDP_001.code, "LDP_001");
    assert_eq!(LDP_018.code, "LDP_018")
}

#[test]
fn reason() {
    let e = Ledger::from_json(json!({}), None).unwrap_err();
    assert!(e.is(LDP_001));
    assert!(e.source().is_some())
}

#[test]
fn header_cause() {
    let l = damaged();
    let e = l.header().unwrap_err();
    assert!(e.is(LDP_002));
    assert!(e.source().is_some())
}

#[test]
fn metadata_cause() {
    let l = damaged();
    let e = l.meta().unwrap_err();
    assert!(e.is(LDP_003));
    assert!(e.source().is_some())
}

#[test]
fn unsupported_version() {
    assert!(
        parser::decode_metadata(&99i32.to_be_bytes())
            .unwrap_err()
            .is(LDP_004)
    )
}

#[test]
fn negative_transaction() {
    let e = LedgerTransaction::from_meta(&A, &detached(), -1).unwrap_err();
    assert!(e.is(LDP_005));
    assert_eq!(e.data().unwrap()["index"], -1)
}

#[test]
fn negative_operation() {
    let e = LedgerOperation::from_xdr(first(), &Operation::default(), -1).unwrap_err();
    assert!(e.is(LDP_006));
    assert_eq!(e.data().unwrap()["transactionIndex"], 0)
}

#[test]
fn unsupported_operation() {
    assert!(parser::operation_type(27).unwrap_err().is(LDP_007))
}

#[test]
fn registry() {
    assert_eq!(
        ALL.iter().filter(|e| e.code.starts_with("LDP_")).count(),
        18
    );
    assert_eq!(ErrorCode::lookup("LDP_017"), Some(LDP_017))
}

#[test]
fn fixtures() {
    assert_eq!(A.sequence(), 30_000_000);
    assert_eq!(B.sequence(), 55_000_000);
    assert_eq!(C.sequence(), 60_661_500);
    assert_eq!(D.sequence(), 60_661_501)
}

#[test]
fn by_sequence() {
    assert_eq!(
        EXPECTED[C.sequence().to_string()]["ledger"]["hash"],
        C.hash()
    )
}

#[test]
fn v2_pair() {
    assert_eq!(C.version().unwrap(), 2);
    assert_eq!(D.version().unwrap(), 2);
    assert_eq!(D.previous_ledger_hash().unwrap(), C.hash())
}

#[test]
fn multiple_generations() {
    assert_eq!(A.version().unwrap(), 0);
    assert_eq!(B.version().unwrap(), 1);
    assert_eq!(C.version().unwrap(), 2)
}

#[test]
fn native_response() {
    let l = Ledger::from_native(
        A.header_entry().unwrap().clone(),
        A.meta().unwrap().clone(),
        Some(MAINNET),
    )
    .unwrap();
    assert_eq!(l.to_json().unwrap(), A.to_json().unwrap());
    assert_eq!(
        l.get_transaction(0)
            .unwrap()
            .unwrap()
            .to_envelope()
            .unwrap(),
        first().to_envelope().unwrap()
    )
}

#[test]
fn bytes_response() {
    let h = wire::encode(A.header_entry().unwrap()).unwrap();
    let m = wire::encode(A.meta().unwrap()).unwrap();
    let l = Ledger::from_bytes(&h, &m, Some(MAINNET)).unwrap();
    assert_eq!(l.hash(), A.hash());
    assert_eq!(l.transaction_count().unwrap(), 51)
}

#[test]
fn valid() {
    let l = Ledger::from_json(serde_json::from_str(V0).unwrap(), None).unwrap();
    assert_eq!(l.sequence(), 30_000_000);
    assert_eq!(l.hash(), A.hash());
    assert_eq!(l.ledger_close_time(), 1_591_454_431)
}

#[test]
fn numeric_time() {
    let mut v = serde_json::to_value(bad()).unwrap();
    v["ledgerCloseTime"] = json!(31);
    assert_eq!(Ledger::from_json(v, None).unwrap().ledger_close_time(), 31)
}

#[test]
fn zero_sequence() {
    assert!(
        Ledger::from_entry(
            RpcLedgerEntry {
                sequence: 0,
                ..bad()
            },
            None
        )
        .unwrap_err()
        .is(LDP_001)
    )
}

#[test]
fn missing_hash() {
    assert!(
        Ledger::from_entry(
            RpcLedgerEntry {
                hash: "".into(),
                ..bad()
            },
            None
        )
        .unwrap_err()
        .is(LDP_001)
    )
}

#[test]
fn missing_close_time() {
    assert!(
        Ledger::from_entry(
            RpcLedgerEntry {
                ledger_close_time: "".into(),
                ..bad()
            },
            None
        )
        .unwrap_err()
        .is(LDP_001)
    )
}

#[test]
fn unparseable_time() {
    assert!(
        Ledger::from_entry(
            RpcLedgerEntry {
                ledger_close_time: "???".into(),
                ..bad()
            },
            None
        )
        .unwrap_err()
        .is(LDP_001)
    )
}

#[test]
fn time_outside_calendar() {
    assert!(
        Ledger::from_entry(
            RpcLedgerEntry {
                ledger_close_time: i64::MAX.to_string(),
                ..bad()
            },
            None
        )
        .unwrap_err()
        .is(LDP_001)
    )
}

#[test]
fn invalid_header() {
    assert!(damaged().to_json().unwrap_err().is(LDP_002))
}

#[test]
fn invalid_metadata() {
    let e = RpcLedgerEntry {
        metadata_xdr: "AA==".into(),
        ..entry(V0)
    };
    let l = Ledger::from_entry(e, None).unwrap();
    assert!(l.to_json().unwrap_err().is(LDP_003))
}

#[test]
fn cached_header() {
    let l = A.clone();
    assert!(std::ptr::eq(l.header().unwrap(), A.header().unwrap()))
}

#[test]
fn cached_meta() {
    let l = C.clone();
    assert!(std::ptr::eq(l.meta().unwrap(), C.meta().unwrap()))
}

#[test]
fn version() {
    assert_eq!(A.version().unwrap(), 0)
}

#[test]
fn fields() {
    assert_eq!(A.total_coins().unwrap(), 1_054_439_020_873_472_865);
    assert_eq!(A.fee_pool().unwrap(), 18_138_040_892_861);
    assert_eq!(A.protocol_version().unwrap(), 12);
    assert_eq!(
        A.previous_ledger_hash().unwrap(),
        EXPECTED["30000000"]["ledger"]["previousLedgerHash"]
    )
}

#[test]
fn date() {
    assert_eq!(A.closed_at().year(), 2020);
    assert_eq!(A.closed_at().unix_timestamp(), 1_591_454_431)
}

#[test]
fn transactions() {
    let list = A.transactions().unwrap();
    assert_eq!(list.len(), 51);
    assert_eq!(list[0].hash(), first().hash())
}

#[test]
fn count() {
    assert_eq!(C.transaction_count().unwrap(), 257)
}

#[test]
fn by_index() {
    let item = C.get_transaction(8).unwrap().unwrap();
    assert_eq!(item.index, 8);
    assert!(C.get_transaction(257).unwrap().is_none())
}

#[test]
fn to_json() {
    assert_eq!(A.to_json().unwrap(), EXPECTED["30000000"]["ledger"])
}

#[test]
fn generation_zero() {
    assert!(matches!(A.meta().unwrap(), LedgerCloseMeta::V0(_)));
    assert_eq!(A.transaction_count().unwrap(), 51)
}

#[test]
fn generation_one() {
    assert!(matches!(B.meta().unwrap(), LedgerCloseMeta::V1(_)));
    assert_eq!(B.transaction_count().unwrap(), 335);
    assert_eq!(B.to_json().unwrap(), EXPECTED["55000000"]["ledger"])
}

#[test]
fn generation_two() {
    assert!(matches!(C.meta().unwrap(), LedgerCloseMeta::V2(_)));
    assert_eq!(C.to_json().unwrap(), EXPECTED["60661500"]["ledger"])
}

#[test]
fn explicit_network_enables_envelopes() {
    assert!(C.transactions().unwrap().iter().all(|t| t.has_envelope()))
}

#[test]
fn v0_matches_expected_encoding() {
    assert_eq!(operations_digest(&A), EXPECTED["30000000"]["transactions"])
}

#[test]
fn v1_matches_expected_encoding() {
    assert_eq!(operations_digest(&B), EXPECTED["55000000"]["transactions"])
}

#[test]
fn v2_matches_expected_encoding() {
    assert_eq!(operations_digest(&C), EXPECTED["60661500"]["transactions"])
}

#[test]
fn adjacent_ledger_matches_expected_encoding() {
    assert_eq!(D.to_json().unwrap(), EXPECTED["60661501"]["ledger"]);
    assert_eq!(operations_digest(&D), EXPECTED["60661501"]["transactions"])
}

#[test]
fn cap67_matches_expected_encoding() {
    assert_eq!(E.to_json().unwrap(), EXPECTED["60044284"]["ledger"]);
    assert_eq!(operations_digest(&E), EXPECTED["60044284"]["transactions"])
}

#[test]
fn header_bytes_invalid() {
    assert!(Ledger::from_bytes(&[], &[], None).unwrap_err().is(LDP_002))
}

#[test]
fn metadata_bytes_invalid() {
    let h = wire::encode(A.header_entry().unwrap()).unwrap();
    assert!(Ledger::from_bytes(&h, &[0], None).unwrap_err().is(LDP_003))
}

#[test]
fn version_boundary() {
    let l = Ledger::from_entry(
        RpcLedgerEntry {
            metadata_xdr: "AAAAAw==".into(),
            ..bad()
        },
        None,
    )
    .unwrap();
    assert!(l.version().unwrap_err().is(LDP_004))
}

#[test]
fn transactions_boundary() {
    let l = Ledger::from_entry(
        RpcLedgerEntry {
            metadata_xdr: "AAAAAw==".into(),
            ..bad()
        },
        None,
    )
    .unwrap();
    assert!(l.transactions().unwrap_err().is(LDP_004))
}

#[test]
fn offline_v2() {
    let l = Ledger::from_entry(entry(V2), None).unwrap();
    assert!(!l.get_transaction(0).unwrap().unwrap().has_envelope())
}

#[test]
fn offline_v1() {
    let l = Ledger::from_entry(entry(V1), None).unwrap();
    assert!(!l.transactions().unwrap()[0].has_envelope())
}

#[test]
fn offline_v0() {
    let l = Ledger::from_entry(entry(V0), None).unwrap();
    assert!(!l.transactions().unwrap()[0].has_envelope())
}

#[test]
fn phases() {
    assert_eq!(
        parser::transaction_envelopes(C.meta().unwrap()).count(),
        257
    )
}

#[test]
fn empty_set() {
    let marker = u32::from_be_bytes(EMPTY[..4].try_into().unwrap());
    assert_eq!(marker, ((EMPTY.len() - 4) as u32) | 0x8000_0000);
    let meta = parser::decode_metadata(&EMPTY[4..]).unwrap();
    let LedgerCloseMeta::V2(v) = &meta else {
        panic!()
    };
    assert!(matches!(
        v.ledger_header.header.scp_value.ext,
        StellarValueExt::EmptyTxSet(_)
    ));
    assert_eq!(v.ledger_header.header.scp_value.tx_set_hash, Hash([0; 32]));
    let l = Ledger::from_native(v.ledger_header.clone(), meta, Some(MAINNET)).unwrap();
    assert_eq!(l.sequence(), 5);
    assert_eq!(l.protocol_version().unwrap(), 27);
    assert_eq!(l.to_json().unwrap()["closedAt"], "1970-01-01T00:00:15.000Z");
    assert!(l.transactions().unwrap().is_empty());
    assert_eq!(l.transaction_count().unwrap(), 0);
    assert!(l.get_transaction(0).unwrap().is_none());
}

#[test]
fn offline() {
    let l = Ledger::from_entry(entry(V0), None).unwrap();
    let t = l.get_transaction(0).unwrap().unwrap();
    assert!(!t.has_envelope());
    assert_eq!(t.hash().len(), 64);
    assert_eq!(t.successful(), first().successful());
    assert!(t.to_envelope().unwrap_err().is(LDP_012));
    assert!(t.source_account().unwrap_err().is(LDP_008))
}

#[test]
fn empty_passphrase() {
    assert!(Ledger::from_entry(bad(), Some("")).unwrap_err().is(LDP_014))
}

#[test]
fn wrong_passphrase() {
    let l = Ledger::from_entry(entry(V0), Some(TESTNET)).unwrap();
    assert!(l.transactions().unwrap_err().is(LDP_017));
    assert!(l.get_transaction(0).unwrap_err().is(LDP_017));
    assert!(l.to_json().unwrap_err().is(LDP_017))
}

#[test]
fn empty_associations() {
    assert!(
        parser::match_transaction_envelopes(&[], &[], MAINNET)
            .unwrap()
            .is_empty()
    )
}

#[test]
fn empty_network() {
    assert!(
        parser::match_transaction_envelopes(&[], &[], "")
            .unwrap_err()
            .is(LDP_014)
    )
}

#[test]
fn association() {
    let env = envelope();
    let key = Hash(transaction_hash(&env, MAINNET).unwrap());
    let envs = [env.clone()];
    assert_eq!(
        parser::match_transaction_envelopes(&[key], &envs, MAINNET).unwrap(),
        [&env]
    )
}

#[test]
fn missing() {
    assert!(
        parser::match_transaction_envelopes(&[Hash([3; 32])], &[], MAINNET)
            .unwrap_err()
            .is(LDP_017)
    )
}

#[test]
fn duplicate() {
    let env = envelope();
    assert!(
        parser::match_transaction_envelopes(&[], &[env.clone(), env], MAINNET)
            .unwrap_err()
            .is(LDP_016)
    )
}

#[test]
fn unmatched() {
    assert!(
        parser::match_transaction_envelopes(&[], &[envelope()], MAINNET)
            .unwrap_err()
            .is(LDP_018)
    )
}

#[test]
fn malformed() {
    let e =
        parser::match_transaction_envelopes(&[], &[support::deep_envelope()], MAINNET).unwrap_err();
    assert!(e.is(LDP_015));
    assert!(e.source().is_some())
}

#[test]
fn malformed_count() {
    assert!(damaged().transaction_count().unwrap_err().is(LDP_003))
}

#[test]
fn malformed_by_index() {
    assert!(damaged().get_transaction(0).unwrap_err().is(LDP_003))
}
#[test]
fn debug_omits_base64() {
    let l = damaged();
    let v = format!("{l:?}");
    assert!(v.contains("sequence: 4"));
    assert!(!v.contains('!'))
}

#[test]
fn pre_calendar_time() {
    let l = Ledger::from_entry(
        RpcLedgerEntry {
            ledger_close_time: "-62167219201".into(),
            ..entry(V0)
        },
        None,
    )
    .unwrap();
    assert!(l.to_json().unwrap_err().is(LDP_001))
}

#[test]
fn encoded_ledger_too_large() {
    let err = parser::decode_metadata_base64("AAAAAA==", 3).unwrap_err();
    assert!(err.is(LDP_003));
    assert!(err.message.contains("size limit"));
}

#[test]
fn decoded_length_depends_on_padding() {
    assert!(
        parser::decode_metadata_base64("AAAA", 1)
            .unwrap_err()
            .is(LDP_003)
    )
}
