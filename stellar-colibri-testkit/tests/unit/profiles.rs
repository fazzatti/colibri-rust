use super::*;
use ConfigSettingEntry as C;
use ConfigSettingId as I;
use NetworkPreset::*;

fn archival(e: &StellarEnv) -> StateArchivalSettings {
    let Some(C::StateArchival(settings)) = e.setting(I::StateArchival) else {
        panic!()
    };
    settings
}

#[test]
fn network_limits_archival_fees_and_snapshot_roundtrip() {
    for (preset, size, temp, persistent) in [
        (Quickstart, 100, 720, 120_960),
        (Testnet, 200, 720, 120_960),
        (Mainnet, 1000, 17_280, 2_073_600),
    ] {
        let e = StellarEnv::for_network(preset);
        let settings = archival(&e);
        assert_eq!(e.config().passphrase, EnvConfig::default().passphrase);
        assert_eq!(e.header().max_tx_set_size, size);
        assert_eq!(settings.min_temporary_ttl, temp);
        assert_eq!(settings.min_persistent_ttl, persistent);
        assert_eq!(settings.max_entry_ttl, 3_110_400);
        assert_eq!(
            ConfigSettingId::VARIANTS
                .into_iter()
                .filter(|id| e.setting(*id).is_some())
                .count(),
            19
        );
        assert_eq!(e.header().base_fee, 100);
        assert_eq!(e.header().base_reserve, 5_000_000);
        assert_eq!(e.config().preset, Some(preset));
        e.fund(&id(1)).unwrap();
        let (body, d) = contracts::prepared(&e, contracts::upload(contracts::COUNTER));
        let k = d.resources.footprint.read_write[0].clone();
        let r = contracts::apply(&e, body, d);
        assert!(r.is_success());
        assert_eq!(e.state().book.ttl(&k), Some(r.ledger + persistent - 1));
        let s = Snapshot::from_json(&e.snapshot().to_json())
            .unwrap()
            .restore();
        assert_eq!(e.config(), s.config());
        assert_eq!(s.entry(&k), e.entry(&k));
        assert_eq!(s.receipt(&r.hash), Some(r.clone()));
        let usage = r.host_metrics();
        assert_eq!(usage.len(), 18);
        assert_eq!(usage["cpu_insn"], 1_660_788);
        assert_eq!(usage["mem_byte"], 1_453_065);
        assert_eq!(usage["ledger_write_byte"], 852);
        let web = WebEnv::restore(&e.snapshot().to_json()).unwrap();
        assert!(web.host_metrics("not a hash").is_err());
        assert_eq!(web.host_metrics(&hex::encode([0; 32])).unwrap(), None);
        assert_eq!(
            web.host_metrics(&hex::encode(r.hash)).unwrap(),
            Some(json!(usage).to_string())
        );
        let mut edited = r;
        let TransactionMeta::V4(ref mut m) = edited.meta else {
            panic!()
        };
        let mut forged = m.diagnostic_events[0].clone();
        forged.event.type_ = ContractEventType::Contract;
        let ContractEventBody::V0(body) = &mut forged.event.body;
        body.topics = list(vec![
            ScVal::Symbol(ScSymbol("core_metrics".try_into().unwrap())),
            ScVal::Symbol(ScSymbol("fake".try_into().unwrap())),
        ]);
        body.data = ScVal::U64(42);
        let mut unrelated = forged.clone();
        let ContractEventBody::V0(body) = &mut unrelated.event.body;
        body.topics = list(vec![
            ScVal::Symbol(ScSymbol("application".try_into().unwrap())),
            ScVal::Symbol(ScSymbol("fake".try_into().unwrap())),
        ]);
        m.diagnostic_events = list(vec![forged, unrelated, DiagnosticEvent::default()]);
        assert!(edited.host_metrics().is_empty());
    }
}

#[test]
fn surge_limits_and_network_names_are_validated() {
    for json in [
        r#"{"preset":"unknown"}"#,
        r#"{"surge":{"classicOperations":0}}"#,
        r#"{"surge":{"sorobanTransactions":0}}"#,
        r#"{"surge":{"dexOperations":0}}"#,
    ] {
        assert!(WebEnv::new(json).is_err());
    }
}

#[test]
fn import_is_complete_atomic_and_offline() {
    let remote = StellarEnv::for_network(Mainnet);
    let local = StellarEnv::for_network(Testnet);
    let req = StellarEnv::settings_request();
    assert_eq!(req["keys"].as_array().unwrap().len(), 19);
    let rows = remote.rpc("getLedgerEntries", req.clone()).unwrap();
    local.load_settings(&rows).unwrap();
    assert_eq!(local.fees(), remote.fees());
    assert_eq!(archival(&local), archival(&remote));
    assert_eq!(local.header().max_tx_set_size, 200);
    assert_eq!(local.config().preset, Some(Testnet));
    let web = WebEnv::new("{}").unwrap();
    assert_eq!(WebEnv::settings_request(), req.to_string());
    web.load_settings(&rows.to_string()).unwrap();
    assert!(web.load_settings("oops").is_err());
    assert!(web.load_settings("{}").is_err());
    let saved = local.snapshot().to_json();
    let mut bad = rows.clone();
    bad["entries"][0]["xdr"] = rows["entries"][1]["xdr"].clone();
    assert!(local.load_settings(&bad).is_err());
    bad["entries"][0] = rows["entries"][1].clone();
    assert!(local.load_settings(&bad).is_err());
    for key in ["xdr", "key"] {
        let mut bad = rows.clone();
        bad["entries"][0][key] = Value::Null;
        assert!(local.load_settings(&bad).is_err());
    }
    assert!(local.load_settings(&json!({"entries":[]})).is_err());
    assert_eq!(saved, local.snapshot().to_json());
}

// The networks received identical unsigned XDR. Only copy the state size used
// for this quote. Governance, TTLs and pricing all come from the local preset.
#[test]
fn real_rpc_upload_quotes_reproduce_offline_on_both_public_profiles() {
    let sample: Value =
        serde_json::from_str(include_str!("../fixtures/public-upload.json")).unwrap();
    let envelope: TransactionEnvelope = decode(sample["transaction"].as_str().unwrap()).unwrap();
    assert!(tx::inner(&envelope).signatures.is_empty());
    let rows = sample["samples"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (row, preset) in rows.iter().zip([Testnet, Mainnet]) {
        assert_eq!(row["name"], json!(preset));
        let env = StellarEnv::with_config(EnvConfig {
            preset: Some(preset),
            sequence: serde_json::from_value(row["latestLedger"].clone()).unwrap(),
            passphrase: row["passphrase"].as_str().unwrap().to_owned(),
            timestamp: 1_800_000_000,
            ..Default::default()
        })
        .unwrap();
        let LedgerEntryData::ConfigSetting(window) =
            decode(row["stateSizeWindow"].as_str().unwrap()).unwrap()
        else {
            panic!()
        };
        assert_eq!(window.discriminant(), I::LiveSorobanStateSizeWindow);
        env.configure(window).unwrap();
        let before = env.snapshot().to_json();
        let actual = env.simulate(&envelope).unwrap();
        for field in [
            "latestLedger",
            "minResourceFee",
            "transactionData",
            "stateChanges",
        ] {
            assert_eq!(actual[field], row[field], "{preset:?} {field}");
        }
        assert_eq!(actual["results"][0]["xdr"], row["returnValue"]);
        assert_eq!(env.snapshot().to_json(), before);
    }
    assert_ne!(rows[0]["minResourceFee"], rows[1]["minResourceFee"]);
}
